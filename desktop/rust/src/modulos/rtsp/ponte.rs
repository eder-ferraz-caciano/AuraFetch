//! Ponte para câmeras que recusam o DESCRIBE com senha (Yoosee firmware 38.x: 400 em
//! qualquer cliente). A câmera entrega o vídeo pulando o DESCRIBE: OPTIONS → SETUP
//! `<url>/track1` com RTP/AVP/TCP interleaved → PLAY. O player (GStreamer) sempre faz
//! DESCRIBE, então ele conecta numa ponte local em 127.0.0.1: a ponte responde o DESCRIBE
//! com um SDP próprio (H.265, payload 96), abre a câmera pelo caminho curto e repassa os
//! quadros interleaved (o GStreamer depacketiza e decodifica o H.265).
//!
//! O vídeo passa pela emenda (`emenda_rtp.rs`): quadro perdido no caminho não deixa a tela
//! cinza. Por isso a câmera H.265 que aceita o DESCRIBE também vem por aqui (`padrao.rs`).

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::emenda_rtp::FluxoH265;
use super::endereco::Endereco;
use super::padrao;
use super::sonda::{Resposta, autorizar_pedido, ler_resposta};

// #region Tipos
/// A ponte em funcionamento: o player abre `url`; parar (ou soltar) fecha tudo.
pub struct Ponte {
    pub url: String,
    /// A câmera recusa o DESCRIBE, e o vídeo veio sem ele.
    pub sem_describe: bool,
    parar: Arc<AtomicBool>,
    falha: Arc<Mutex<Option<String>>>,
}

/// Como a ponte chega ao vídeo da câmera.
enum Origem {
    /// Pulando o DESCRIBE (Yoosee 38.x): o vídeo é sempre a track1, H.265.
    SemDescribe,
    /// Pelo caminho padrão: a sessão já reservada, à espera do PLAY do player.
    Padrao(Box<padrao::Sessao>),
}

/// A sessão aberta na câmera, enquanto o player assiste.
enum Aberta {
    SemDescribe(#[allow(dead_code)] SessaoNaCamera),
    Padrao(Box<padrao::Sessao>),
}

const SEM_SENHA: &str =
    "A câmera pede usuário e senha (401): ponha os dois no endereço (rtsp://usuário:senha@…).";
const SENHA_RECUSADA: &str = "A câmera recusou o usuário ou a senha (401).";

const PRAZO: Duration = Duration::from_secs(5);

/// Sessões que as pontes têm abertas em cada câmera (host:porta) agora: a Yoosee aceita uma
/// por vez, então a próxima ponte da mesma câmera espera o TEARDOWN da anterior.
static SESSOES_NA_CAMERA: Mutex<Vec<(String, usize)>> = Mutex::new(Vec::new());

/// Quantas vezes a ponte tenta abrir a câmera (ela segura a sessão anterior por uns segundos).
pub const TENTATIVAS: u32 = 6;
/// A tentativa em andamento (1 a TENTATIVAS), para a tela mostrar; 0 fora da abertura.
pub static TENTATIVA: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

// Chave da câmera no contador
fn chave(endereco: &Endereco) -> String {
    format!("{}:{}", endereco.host, endereco.porta)
}

// Soma (ou desconta) uma sessão aberta nesta câmera
pub(super) fn contar(endereco: &Endereco, mais: bool) {
    let Ok(mut lista) = SESSOES_NA_CAMERA.lock() else {
        return;
    };
    let k = chave(endereco);
    match lista.iter_mut().find(|(c, _)| *c == k) {
        Some((_, n)) if mais => *n += 1,
        Some((_, n)) => *n = n.saturating_sub(1),
        None if mais => lista.push((k, 1)),
        None => {}
    }
    lista.retain(|(_, n)| *n > 0);
}

// Quantas sessões as pontes têm abertas nesta câmera
pub(crate) fn sessoes_abertas(endereco: &Endereco) -> usize {
    let k = chave(endereco);
    SESSOES_NA_CAMERA
        .lock()
        .map(|l| l.iter().find(|(c, _)| *c == k).map_or(0, |(_, n)| *n))
        .unwrap_or(0)
}

/// Uma sessão aberta na câmera pela ponte: em qualquer saída (fim normal, erro, player
/// que sumiu) manda o TEARDOWN e desconta do contador.
struct SessaoNaCamera {
    conexao: Option<TcpStream>,
    sessao: String,
    endereco: Endereco,
}

impl SessaoNaCamera {
    // Registra a sessão recém-aberta no contador
    fn nova(conexao: TcpStream, sessao: String, endereco: &Endereco) -> SessaoNaCamera {
        contar(endereco, true);
        SessaoNaCamera {
            conexao: Some(conexao),
            sessao,
            endereco: endereco.clone(),
        }
    }
}

impl Drop for SessaoNaCamera {
    // Fecha a sessão na câmera e libera a vez da próxima ponte
    fn drop(&mut self) {
        if let Some(c) = self.conexao.take() {
            encerrar(c, &self.endereco, &self.sessao);
        }
        contar(&self.endereco, false);
    }
}
const AGENTE: &str = "AuraFetch";
// #endregion

// #region Caminho sem DESCRIBE
// Abre o vídeo na câmera sem DESCRIBE: devolve a conexão já em PLAY (os quadros RTP
// interleaved chegam por ela) e o Session da câmera
pub fn abrir_sem_describe(
    endereco: &Endereco,
    canais: (u8, u8),
) -> Result<(TcpStream, String, Vec<u8>), String> {
    let base = endereco.sem_credenciais();
    let mut conexao = conectar(&endereco.host, endereco.porta)?;
    let mut cseq = 1;
    let opcoes = trocar(&mut conexao, &pedido("OPTIONS", &base, cseq, "", ""))?;
    if opcoes.codigo / 100 != 2 {
        return Err(format!("A câmera respondeu {} ao OPTIONS.", opcoes.codigo));
    }
    cseq += 1;
    let trilha = format!("{}/track1", base.trim_end_matches('/'));
    let transporte = format!(
        "Transport: RTP/AVP/TCP;unicast;interleaved={}-{}\r\n",
        canais.0, canais.1
    );
    let mut setup = trocar(
        &mut conexao,
        &pedido("SETUP", &trilha, cseq, "", &transporte),
    )?;
    // A câmera da RE não pede senha aqui; se pedir, responde o desafio (Digest ou Basic)
    if setup.codigo == 401 && !endereco.usuario.is_empty() {
        let desafio = setup
            .cabecalho("WWW-Authenticate")
            .unwrap_or_default()
            .to_string();
        let autorizacao = autorizar_pedido(&desafio, endereco, "SETUP", &trilha)?;
        cseq += 1;
        setup = trocar(
            &mut conexao,
            &pedido("SETUP", &trilha, cseq, &autorizacao, &transporte),
        )?;
    }
    if setup.codigo == 401 {
        return Err(if endereco.usuario.is_empty() {
            SEM_SENHA.into()
        } else {
            SENHA_RECUSADA.into()
        });
    }
    if setup.codigo / 100 != 2 {
        return Err(format!(
            "A câmera respondeu {} ao SETUP da track1.",
            setup.codigo
        ));
    }
    let sessao = setup
        .cabecalho("Session")
        .unwrap_or_default()
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_string();
    cseq += 1;
    let extras = format!("Session: {sessao}\r\nRange: npt=0.000-\r\n");
    let (mut play, mut sobra) =
        trocar_com_sobra(&mut conexao, &pedido("PLAY", &base, cseq, "", &extras))?;
    // Como no SETUP: se pedir a senha, responde o desafio
    if play.codigo == 401 && !endereco.usuario.is_empty() {
        let desafio = play
            .cabecalho("WWW-Authenticate")
            .unwrap_or_default()
            .to_string();
        let autorizacao = autorizar_pedido(&desafio, endereco, "PLAY", &base)?;
        (play, sobra) = trocar_com_sobra(
            &mut conexao,
            &pedido("PLAY", &base, cseq + 1, &autorizacao, &extras),
        )?;
    }
    if play.codigo / 100 != 2 {
        return Err(format!("A câmera respondeu {} ao PLAY.", play.codigo));
    }
    Ok((conexao, sessao, sobra))
}

// Fecha a sessão na câmera com TEARDOWN (sem ele a câmera segura a sessão por até 60 s
// e recusa a próxima) e derruba a conexão
fn encerrar(mut conexao: TcpStream, endereco: &Endereco, sessao: &str) {
    let uri = endereco.sem_credenciais();
    let extras = format!("Session: {sessao}\r\n");
    let mut cseq = 98;
    despedir(&mut conexao, |desafio| {
        cseq += 1;
        let autorizacao = match desafio {
            Some(d) => autorizar_pedido(d, endereco, "TEARDOWN", &uri).ok()?,
            None => String::new(),
        };
        Some((pedido("TEARDOWN", &uri, cseq, &autorizacao, &extras), cseq))
    });
}

// Manda o TEARDOWN, espera a câmera responder a ele (até 300 ms, jogando fora o vídeo que ainda
// chega) e fecha; se ela pedir a senha, responde uma vez. Fechar na hora, com vídeo por ler,
// derruba a conexão com RST: no Windows o pedido se perdia e a câmera segurava a sessão
pub(super) fn despedir(
    conexao: &mut TcpStream,
    mut montar: impl FnMut(Option<&str>) -> Option<(String, u32)>,
) {
    let _ = conexao.set_read_timeout(Some(Duration::from_millis(50)));
    let _ = conexao.set_write_timeout(Some(Duration::from_millis(300)));
    let mut desafio: Option<String> = None;
    for _ in 0..2 {
        let Some((texto, cseq)) = montar(desafio.as_deref()) else {
            break;
        };
        if conexao.write_all(texto.as_bytes()).is_err() {
            break;
        }
        let resposta = esperar_resposta(conexao, cseq).unwrap_or_default();
        desafio = desafio_de(&resposta);
        if desafio.is_none() {
            break;
        }
    }
    let _ = conexao.shutdown(Shutdown::Both);
}

// A resposta ao pedido `cseq`, achada no meio do vídeo (até 300 ms); a de outro pedido não conta
fn esperar_resposta(conexao: &mut TcpStream, cseq: u32) -> Option<String> {
    const MAXIMO: usize = 4096;
    let limite = Instant::now() + Duration::from_millis(300);
    let mut b = [0u8; 16 * 1024];
    let mut fim: Vec<u8> = Vec::new();
    while Instant::now() < limite {
        match conexao.read(&mut b) {
            Ok(0) => return None,
            Ok(n) => fim.extend_from_slice(&b[..n]),
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => continue,
            Err(_) => return None,
        }
        while let Some(i) = fim.windows(9).position(|j| j == b"RTSP/1.0 ") {
            let Some(t) = fim[i..].windows(4).position(|j| j == b"\r\n\r\n") else {
                fim.drain(..i);
                break;
            };
            let texto = String::from_utf8_lossy(&fim[i..i + t]).into_owned();
            fim.drain(..i + t + 4);
            let minha = texto.lines().any(|l| {
                l.split_once(':').is_some_and(|(k, v)| {
                    k.trim().eq_ignore_ascii_case("cseq") && v.trim().parse() == Ok(cseq)
                })
            });
            if minha {
                return Some(texto);
            }
        }
        // Guarda só o que ainda pode ser o começo de uma resposta
        let comeca = fim.starts_with(b"RTSP/1.0 ") && fim.len() < MAXIMO;
        if !comeca {
            fim.drain(..fim.len().saturating_sub(8));
        }
    }
    None
}

// O desafio de um 401 (o Digest, se houver dois)
fn desafio_de(resposta: &str) -> Option<String> {
    if !resposta.starts_with("RTSP/1.0 401") {
        return None;
    }
    let ofertas: Vec<&str> = resposta
        .lines()
        .filter_map(|l| l.split_once(':'))
        .filter(|(k, _)| k.trim().eq_ignore_ascii_case("www-authenticate"))
        .map(|(_, v)| v.trim())
        .collect();
    ofertas
        .iter()
        .find(|o| o.to_ascii_lowercase().starts_with("digest"))
        .or(ofertas.first())
        .map(|o| o.to_string())
}

// Abre o caminho sem DESCRIBE com até TENTATIVAS tentativas, a cada 1 s (a câmera pode estar liberando uma
// sessão anterior)
fn abrir_com_tentativas(
    endereco: &Endereco,
    canais: (u8, u8),
) -> Result<(TcpStream, String, Vec<u8>), String> {
    use std::sync::atomic::Ordering;
    let mut ultimo = String::new();
    // A cada 1 s (antes 2 s): a câmera que solta a sessão cedo abre antes, na mesma janela
    for tentativa in 0..TENTATIVAS {
        if tentativa > 0 {
            thread::sleep(Duration::from_secs(1));
        }
        TENTATIVA.store(tentativa + 1, Ordering::SeqCst);
        match abrir_sem_describe(endereco, canais) {
            Ok(aberto) => {
                TENTATIVA.store(0, Ordering::SeqCst);
                return Ok(aberto);
            }
            // Senha errada não muda com a insistência (e várias tentativas podem bloquear)
            Err(erro) if erro == SEM_SENHA || erro == SENHA_RECUSADA => {
                TENTATIVA.store(0, Ordering::SeqCst);
                return Err(erro);
            }
            Err(erro) => ultimo = erro,
        }
    }
    TENTATIVA.store(0, Ordering::SeqCst);
    Err(ultimo)
}

// Testa o caminho sem DESCRIBE: abre e espera o primeiro quadro RTP de vídeo
pub fn testar_sem_describe(endereco: &Endereco) -> Result<String, String> {
    let (mut conexao, sessao, sobra) = abrir_com_tentativas(endereco, (0, 1))?;
    let limite = Instant::now() + PRAZO;
    let mut leitor = Leitor::default();
    let mut buffer = [0u8; 16384];
    let mut primeiro = leitor.alimentar(&sobra);
    while Instant::now() < limite {
        if let Some(Item::Quadro { dados, .. }) = primeiro
            .drain(..)
            .find(|i| matches!(i, Item::Quadro { canal: 0, .. }))
        {
            encerrar(conexao, endereco, &sessao);
            return Ok(format!(
                "vídeo chegando (RTP payload {}, {} bytes no primeiro quadro)",
                dados.get(1).map_or(0, |b| b & 0x7f),
                dados.len()
            ));
        }
        let lidos = match conexao.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                continue;
            }
            Err(e) => return Err(format!("A conexão caiu depois do PLAY: {e}.")),
        };
        primeiro = leitor.alimentar(&buffer[..lidos]);
    }
    encerrar(conexao, endereco, &sessao);
    Err("o PLAY foi aceito, mas nenhum quadro de vídeo chegou em 5 s.".into())
}
// #endregion

// #region Ponte local
impl Ponte {
    // Abre a ponte para a câmera que recusa o DESCRIBE
    pub fn iniciar(endereco: Endereco) -> Result<Ponte, String> {
        esperar_a_vez(&endereco);
        Ponte::abrir(endereco, Origem::SemDescribe)
    }

    // Abre a ponte pelo caminho padrão; Err se a câmera não der H.265 por TCP (aí o player
    // vai direto nela)
    pub fn iniciar_padrao(endereco: Endereco) -> Result<Ponte, String> {
        esperar_a_vez(&endereco);
        let sessao = padrao::Sessao::preparar(&endereco)?;
        Ponte::abrir(endereco, Origem::Padrao(Box::new(sessao)))
    }

    // Por que a câmera não abriu, se já se sabe (a tela não precisa esperar o prazo)
    pub fn falha(&self) -> Option<String> {
        self.falha.lock().ok().and_then(|f| f.clone())
    }

    // Abre o ouvinte numa porta livre de 127.0.0.1
    fn abrir(endereco: Endereco, origem: Origem) -> Result<Ponte, String> {
        let ouvinte = TcpListener::bind("127.0.0.1:0").map_err(|e| format!("Ponte local: {e}."))?;
        ouvinte
            .set_nonblocking(true)
            .map_err(|e| format!("Ponte local: {e}."))?;
        let porta = ouvinte
            .local_addr()
            .map_err(|e| format!("Ponte local: {e}."))?
            .port();
        let caminho = if endereco.caminho.is_empty() {
            "/".into()
        } else {
            endereco.caminho.clone()
        };
        // Caminho aleatório: outro programa da máquina não adivinha a URL da ponte
        let segredo = format!("/af-{}", uuid::Uuid::new_v4().simple());
        let url = format!("rtsp://127.0.0.1:{porta}{segredo}{caminho}");
        let parar = Arc::new(AtomicBool::new(false));
        let sinal = parar.clone();
        let falha = Arc::new(Mutex::new(None));
        let aviso = falha.clone();
        let sem_describe = matches!(origem, Origem::SemDescribe);
        thread::spawn(move || {
            // Um cliente por ponte: depois do player, as outras conexões são recusadas
            let mut origem = Some(origem);
            while !sinal.load(Ordering::SeqCst) {
                match ouvinte.accept() {
                    Ok((cliente, _)) => {
                        // No Windows, o socket aceito herda o "não bloqueante" do ouvinte: o
                        // laço giraria sem pausa e um player atrasado derrubaria o vídeo
                        if cliente.set_nonblocking(false).is_err() {
                            continue;
                        }
                        let Some(origem) = origem.take() else {
                            let _ = cliente.shutdown(Shutdown::Both);
                            continue;
                        };
                        let (endereco, sinal, segredo) =
                            (endereco.clone(), sinal.clone(), segredo.clone());
                        let aviso = aviso.clone();
                        thread::spawn(move || {
                            atender(cliente, &endereco, &sinal, &segredo, origem, &aviso)
                        });
                    }
                    Err(_) => thread::sleep(Duration::from_millis(50)),
                }
            }
        });
        Ok(Ponte {
            url,
            sem_describe,
            parar,
            falha,
        })
    }
}

// Ao sair do app: espera as pontes já paradas encerrarem as sessões nas câmeras, até o prazo
pub fn esperar_sessoes(prazo: Duration) {
    let limite = Instant::now() + prazo;
    while SESSOES_NA_CAMERA.lock().is_ok_and(|l| !l.is_empty()) && Instant::now() < limite {
        thread::sleep(Duration::from_millis(20));
    }
}

// Parar e Ver ao vivo em seguida: espera a ponte anterior fechar a sessão dela
fn esperar_a_vez(endereco: &Endereco) {
    let limite = Instant::now() + Duration::from_secs(3);
    while sessoes_abertas(endereco) > 0 && Instant::now() < limite {
        thread::sleep(Duration::from_millis(50));
    }
}

impl Drop for Ponte {
    // Soltar a ponte fecha o ouvinte e as conexões
    fn drop(&mut self) {
        self.parar.store(true, Ordering::SeqCst);
    }
}

// Conversa com o player: OPTIONS, DESCRIBE (SDP próprio), SETUP (só TCP), PLAY (abre a
// câmera e repassa os quadros), GET_PARAMETER/TEARDOWN
fn atender(
    cliente: TcpStream,
    endereco: &Endereco,
    parar: &AtomicBool,
    segredo: &str,
    origem: Origem,
    falha: &Mutex<Option<String>>,
) {
    let _ = cliente.set_read_timeout(Some(Duration::from_millis(200)));
    let Ok(escrita) = cliente.try_clone() else {
        return;
    };
    let escrita = Arc::new(Mutex::new(escrita));
    let mut leitura = cliente;
    let mut leitor = Leitor::default();
    let mut canais = (0u8, 1u8);
    let sdp = match &origem {
        Origem::SemDescribe => sdp_h265(96, ""),
        Origem::Padrao(s) => sdp_h265(s.video.payload, &s.video.fmtp),
    };
    let mut origem = Some(origem);
    let mut camera: Option<Aberta> = None;
    let mut buffer = [0u8; 8192];
    while !parar.load(Ordering::SeqCst) {
        if let Some(Aberta::Padrao(s)) = &mut camera {
            s.manter_viva();
        }
        let lidos = match leitura.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                continue;
            }
            Err(_) => break,
        };
        for item in leitor.alimentar(&buffer[..lidos]) {
            let Item::Mensagem(texto) = item else {
                continue;
            };
            let (metodo, uri, cseq, transporte) = ler_pedido(&texto);
            // Pedido sem o caminho secreto da ponte: recusado
            if !uri.contains(segredo) && uri != "*" {
                let _ = escrever(
                    &escrita,
                    format!("RTSP/1.0 404 Not Found\r\nCSeq: {cseq}\r\n\r\n").as_bytes(),
                );
                return;
            }
            let resposta = match metodo.as_str() {
                "OPTIONS" => resposta_ok(
                    &cseq,
                    "Public: OPTIONS, DESCRIBE, SETUP, PLAY, TEARDOWN, GET_PARAMETER\r\n",
                    "",
                ),
                "DESCRIBE" => resposta_ok(
                    &cseq,
                    &format!(
                        "Content-Base: {}/\r\nContent-Type: application/sdp\r\nContent-Length: {}\r\n",
                        uri.trim_end_matches('/'),
                        sdp.len()
                    ),
                    &sdp,
                ),
                "SETUP" => match canais_tcp(&transporte) {
                    Some(c) => {
                        canais = c;
                        resposta_ok(
                            &cseq,
                            &format!(
                                "Transport: RTP/AVP/TCP;unicast;interleaved={}-{}\r\nSession: {SESSAO}\r\n",
                                c.0, c.1
                            ),
                            "",
                        )
                    }
                    // Só TCP: o player tenta de novo com interleaved
                    None => format!("RTSP/1.0 461 Unsupported Transport\r\nCSeq: {cseq}\r\n\r\n"),
                },
                // Segundo PLAY na mesma conexão: o vídeo já está vindo, não abre outra sessão
                "PLAY" if camera.is_some() => {
                    resposta_ok(&cseq, &format!("Session: {SESSAO}\r\n"), "")
                }
                "PLAY" => match tocar_na_camera(&mut origem, endereco, canais) {
                    Ok((aberta, video)) => {
                        // Daqui em diante qualquer saída encerra a sessão na câmera
                        camera = Some(aberta);
                        eprintln!(
                            "aurafetch[ponte] câmera em PLAY ({} bytes já chegaram)",
                            video.sobra.len()
                        );
                        let resposta = resposta_ok(
                            &cseq,
                            &format!("Session: {SESSAO}\r\nRange: npt=0.000-\r\n"),
                            "",
                        );
                        if escrever(&escrita, resposta.as_bytes()).is_err() {
                            return;
                        }
                        repassar(video, escrita.clone(), canais);
                        continue;
                    }
                    Err(erro) => {
                        eprintln!("aurafetch[ponte] PLAY na câmera falhou: {erro}");
                        if let Ok(mut f) = falha.lock() {
                            *f = Some(erro.clone());
                        }
                        format!(
                            "RTSP/1.0 502 Bad Gateway\r\nCSeq: {cseq}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{erro}",
                            erro.len()
                        )
                    }
                },
                "TEARDOWN" => {
                    let _ = escrever(&escrita, resposta_ok(&cseq, "", "").as_bytes());
                    break;
                }
                _ => resposta_ok(&cseq, &format!("Session: {SESSAO}\r\n"), ""),
            };
            if escrever(&escrita, resposta.as_bytes()).is_err() {
                return;
            }
        }
    }
    // Soltar a sessão manda o TEARDOWN (também nos `return` acima, pelo Drop)
    drop(camera);
}

const SESSAO: &str = "AuraFetch1";

/// O vídeo que vem da câmera, para o repasse.
struct Video {
    conexao: TcpStream,
    /// O que já chegou junto da resposta ao PLAY.
    sobra: Vec<u8>,
    /// Os canais interleaved do lado da câmera.
    canais: (u8, u8),
    fluxo: FluxoH265,
    /// Onde guardar o desafio de senha que chegar no meio do vídeo (caminho padrão).
    desafio: Option<Arc<Mutex<String>>>,
}

// Começa o vídeo na câmera, pelo caminho da ponte
fn tocar_na_camera(
    origem: &mut Option<Origem>,
    endereco: &Endereco,
    canais: (u8, u8),
) -> Result<(Aberta, Video), String> {
    match origem.take() {
        Some(Origem::Padrao(mut s)) => {
            let sobra = s.tocar()?;
            let video = Video {
                conexao: s.leitura().map_err(|e| format!("Ponte local: {e}."))?,
                sobra,
                canais: s.canais,
                fluxo: FluxoH265::novo(&s.video.parametros),
                desafio: Some(s.desafio.clone()),
            };
            Ok((Aberta::Padrao(s), video))
        }
        Some(Origem::SemDescribe) => {
            // Se não abrir, o próximo PLAY tenta de novo
            *origem = Some(Origem::SemDescribe);
            let (conexao, sessao, sobra) = abrir_com_tentativas(endereco, canais)?;
            let copia = conexao.try_clone();
            let sessao = SessaoNaCamera::nova(conexao, sessao, endereco);
            let video = Video {
                conexao: copia.map_err(|e| format!("Ponte local: {e}."))?,
                sobra,
                canais,
                fluxo: FluxoH265::default(),
                desafio: None,
            };
            Ok((Aberta::SemDescribe(sessao), video))
        }
        None => Err("A sessão na câmera já terminou.".into()),
    }
}

// Lê os quadros interleaved da câmera, passa o vídeo pela emenda e escreve para o player
// (respostas RTSP da câmera, como as do keep-alive, ficam na ponte)
fn repassar(video: Video, player: Arc<Mutex<TcpStream>>, canais: (u8, u8)) {
    let Video {
        conexao: mut camera,
        sobra,
        canais: da_camera,
        mut fluxo,
        desafio,
    } = video;
    thread::spawn(move || {
        let _ = camera.set_read_timeout(Some(Duration::from_secs(20)));
        let mut leitor = Leitor::default();
        let mut buffer = [0u8; 65536];
        let mut repassados = 0u64;
        let mut contas = (0, 0);
        let mut itens = leitor.alimentar(&sobra);
        loop {
            let mut saida = Vec::new();
            for item in itens {
                match item {
                    Item::Quadro { canal, dados } if canal == da_camera.0 => {
                        for pacote in fluxo.receber(dados) {
                            saida.extend(quadro(canais.0, &pacote));
                        }
                    }
                    Item::Quadro { canal, dados } if canal == da_camera.1 => {
                        saida.extend(quadro(canais.1, &dados));
                    }
                    Item::Quadro { .. } => {}
                    Item::Mensagem(texto) => {
                        if let Some(d) = &desafio {
                            padrao::resposta_no_video(d, &texto);
                        }
                    }
                }
            }
            if !saida.is_empty() {
                repassados += 1;
                if repassados == 1 {
                    eprintln!("aurafetch[ponte] primeiro quadro da câmera repassado ao player");
                }
                if escrever(&player, &saida).is_err() {
                    // O player saiu. A conexão da câmera fica: quem a fecha é a sessão, com o
                    // TEARDOWN. Soltar o player acorda quem atende, que solta a sessão
                    if let Ok(p) = player.lock() {
                        let _ = p.shutdown(Shutdown::Both);
                    }
                    return;
                }
            }
            if fluxo.contas() != contas {
                contas = fluxo.contas();
                // No log, 1, 2, 4, 8… para uma rede ruim não encher o terminal
                if contas.0.is_power_of_two() || contas.1.is_power_of_two() {
                    eprintln!(
                        "aurafetch[ponte] faltou quadro da câmera: {} emendas, {} quadros pela metade descartados",
                        contas.0, contas.1
                    );
                }
            }
            itens = match camera.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(n) => leitor.alimentar(&buffer[..n]),
            };
        }
        if let Ok(p) = player.lock() {
            let _ = p.shutdown(Shutdown::Both);
        }
    });
}

// Um quadro interleaved: `$`, canal, tamanho (16 bits) e os dados
fn quadro(canal: u8, dados: &[u8]) -> Vec<u8> {
    let mut q = Vec::with_capacity(dados.len() + 4);
    q.push(b'$');
    q.push(canal);
    q.extend_from_slice(&(dados.len() as u16).to_be_bytes());
    q.extend_from_slice(dados);
    q
}

// Escreve tudo de uma vez (quadros e respostas não se misturam)
fn escrever(destino: &Arc<Mutex<TcpStream>>, dados: &[u8]) -> std::io::Result<()> {
    let mut conexao = destino
        .lock()
        .map_err(|_| std::io::Error::other("ponte travada"))?;
    conexao.write_all(dados)
}
// #endregion

// #region Protocolo
/// O que vem de uma conexão RTSP com vídeo interleaved.
#[derive(Debug, PartialEq, Eq)]
pub enum Item {
    /// Um pedido ou resposta RTSP inteiro (cabeçalho + corpo).
    Mensagem(String),
    /// Um quadro `$ canal tamanho dados` (RTP ou RTCP).
    Quadro { canal: u8, dados: Vec<u8> },
}

/// Separa mensagens e quadros de um fluxo que chega em pedaços.
#[derive(Default)]
pub struct Leitor {
    pendente: Vec<u8>,
}

impl Leitor {
    // Junta o pedaço novo e devolve os itens que ficaram completos
    pub fn alimentar(&mut self, pedaco: &[u8]) -> Vec<Item> {
        self.pendente.extend_from_slice(pedaco);
        let mut itens = Vec::new();
        loop {
            match self.pendente.first() {
                None => break,
                Some(b'$') => {
                    if self.pendente.len() < 4 {
                        break;
                    }
                    let tamanho = u16::from_be_bytes([self.pendente[2], self.pendente[3]]) as usize;
                    if self.pendente.len() < 4 + tamanho {
                        break;
                    }
                    let canal = self.pendente[1];
                    let dados = self.pendente[4..4 + tamanho].to_vec();
                    self.pendente.drain(..4 + tamanho);
                    itens.push(Item::Quadro { canal, dados });
                }
                Some(_) => {
                    let Some(fim) = self.pendente.windows(4).position(|j| j == b"\r\n\r\n") else {
                        break;
                    };
                    let cabeca = String::from_utf8_lossy(&self.pendente[..fim]).to_string();
                    let corpo = tamanho_do_corpo(&cabeca);
                    if self.pendente.len() < fim + 4 + corpo {
                        break;
                    }
                    let texto =
                        String::from_utf8_lossy(&self.pendente[..fim + 4 + corpo]).to_string();
                    self.pendente.drain(..fim + 4 + corpo);
                    itens.push(Item::Mensagem(texto));
                }
            }
        }
        itens
    }
}

// O Content-Length do cabeçalho (0 sem ele)
fn tamanho_do_corpo(cabeca: &str) -> usize {
    cabeca
        .lines()
        .find_map(|l| {
            l.split_once(':')
                .filter(|(n, _)| n.trim().eq_ignore_ascii_case("content-length"))
                .and_then(|(_, v)| v.trim().parse().ok())
        })
        .unwrap_or(0)
}

// Método, URI, CSeq e Transport de um pedido do player
fn ler_pedido(texto: &str) -> (String, String, String, String) {
    let mut linhas = texto.lines();
    let mut primeira = linhas.next().unwrap_or_default().split_whitespace();
    let metodo = primeira.next().unwrap_or_default().to_ascii_uppercase();
    let uri = primeira.next().unwrap_or_default().to_string();
    let (mut cseq, mut transporte) = (String::from("0"), String::new());
    for linha in linhas {
        if let Some((nome, valor)) = linha.split_once(':') {
            match nome.trim().to_ascii_lowercase().as_str() {
                "cseq" => cseq = valor.trim().to_string(),
                "transport" => transporte = valor.trim().to_string(),
                _ => {}
            }
        }
    }
    (metodo, uri, cseq, transporte)
}

// Os canais interleaved pedidos (só se o transporte for TCP); sem canais, 0-1
pub(super) fn canais_tcp(transporte: &str) -> Option<(u8, u8)> {
    let opcao = transporte
        .split(',')
        .find(|o| o.to_ascii_uppercase().contains("RTP/AVP/TCP"))?;
    let canais = opcao
        .split(';')
        .find_map(|p| p.trim().strip_prefix("interleaved="))
        .and_then(|v| {
            let (a, b) = v.split_once('-').unwrap_or((v, ""));
            let a: u8 = a.trim().parse().ok()?;
            Some((a, b.trim().parse().unwrap_or(a.saturating_add(1))))
        });
    Some(canais.unwrap_or((0, 1)))
}

// O SDP que a ponte dá ao player: um vídeo H.265, controle track1 (o `fmtp` é o da câmera)
fn sdp_h265(payload: u8, fmtp: &str) -> String {
    let fmtp = if fmtp.is_empty() {
        String::new()
    } else {
        format!("a=fmtp:{payload} {fmtp}\r\n")
    };
    format!(
        "v=0\r\no=- 0 0 IN IP4 127.0.0.1\r\ns=AuraFetch\r\nc=IN IP4 0.0.0.0\r\nt=0 0\r\na=control:*\r\nm=video 0 RTP/AVP {payload}\r\na=rtpmap:{payload} H265/90000\r\n{fmtp}a=control:track1\r\n"
    )
}

// Uma resposta 200 com cabeçalhos extras e corpo
fn resposta_ok(cseq: &str, extras: &str, corpo: &str) -> String {
    format!("RTSP/1.0 200 OK\r\nCSeq: {cseq}\r\nServer: {AGENTE}\r\n{extras}\r\n{corpo}")
}

// Um pedido RTSP para a câmera
pub(super) fn pedido(
    metodo: &str,
    uri: &str,
    cseq: u32,
    autorizacao: &str,
    extras: &str,
) -> String {
    let autorizacao = if autorizacao.is_empty() {
        String::new()
    } else {
        format!("Authorization: {autorizacao}\r\n")
    };
    format!(
        "{metodo} {uri} RTSP/1.0\r\nCSeq: {cseq}\r\nUser-Agent: {AGENTE}\r\n{autorizacao}{extras}\r\n"
    )
}

// Conecta na câmera com prazo
pub(super) fn conectar(host: &str, porta: u16) -> Result<TcpStream, String> {
    let conexao = super::sonda::conectar(host, porta)?;
    let _ = conexao.set_read_timeout(Some(PRAZO));
    Ok(conexao)
}

// Manda um pedido e lê a resposta inteira na mesma conexão
fn trocar(conexao: &mut TcpStream, texto: &str) -> Result<Resposta, String> {
    trocar_com_sobra(conexao, texto).map(|(r, _)| r)
}

// Como o trocar, mas devolve também os quadros que vieram junto da resposta (o PLAY já
// manda vídeo na mesma leitura), recodificados como chegaram
pub(super) fn trocar_com_sobra(
    conexao: &mut TcpStream,
    texto: &str,
) -> Result<(Resposta, Vec<u8>), String> {
    conexao
        .write_all(texto.as_bytes())
        .map_err(|e| format!("Falha ao enviar: {e}."))?;
    let mut leitor = Leitor::default();
    let mut buffer = [0u8; 4096];
    let limite = Instant::now() + PRAZO;
    while Instant::now() < limite {
        let lidos = conexao
            .read(&mut buffer)
            .map_err(|e| format!("A câmera não respondeu: {e}."))?;
        if lidos == 0 {
            return Err("A câmera fechou a conexão.".into());
        }
        let mut resposta = None;
        let mut sobra = Vec::new();
        let mut quadros_antes = false;
        for item in leitor.alimentar(&buffer[..lidos]) {
            match item {
                Item::Mensagem(t) if resposta.is_none() && t.starts_with("RTSP/") => {
                    resposta = Some(t)
                }
                Item::Quadro { canal, dados } => {
                    quadros_antes |= resposta.is_none();
                    sobra.extend(quadro(canal, &dados))
                }
                _ => {}
            }
        }
        // A Yoosee 38.x não responde ao PLAY: o vídeo já chegando vale como 200
        if resposta.is_none() && quadros_antes {
            sobra.extend_from_slice(&leitor.pendente);
            let implicita = Resposta {
                codigo: 200,
                cabecalhos: vec![],
                corpo: String::new(),
            };
            return Ok((implicita, sobra));
        }
        if let Some(texto) = resposta {
            sobra.extend_from_slice(&leitor.pendente);
            return Ok((ler_resposta(&texto)?, sobra));
        }
    }
    Err("A câmera não respondeu a tempo.".into())
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn leitor_separa_mensagens_e_quadros_em_pedacos() {
        let mut fluxo = b"RTSP/1.0 200 OK\r\nCSeq: 3\r\nContent-Length: 2\r\n\r\nok".to_vec();
        fluxo.extend_from_slice(&[b'$', 0, 0, 3, 0x80, 0x60, 0x01]);
        fluxo.extend_from_slice(&[b'$', 1, 0, 1, 0xff]);
        let mut leitor = Leitor::default();
        let mut itens = Vec::new();
        for pedaco in fluxo.chunks(5) {
            itens.extend(leitor.alimentar(pedaco));
        }
        assert_eq!(itens.len(), 3);
        assert!(matches!(&itens[0], Item::Mensagem(t) if t.ends_with("\r\n\r\nok")));
        assert_eq!(
            itens[1],
            Item::Quadro {
                canal: 0,
                dados: vec![0x80, 0x60, 0x01]
            }
        );
        assert_eq!(
            itens[2],
            Item::Quadro {
                canal: 1,
                dados: vec![0xff]
            }
        );
    }

    #[test]
    fn transporte_so_tcp() {
        assert_eq!(canais_tcp("RTP/AVP;unicast;client_port=5000-5001"), None);
        assert_eq!(
            canais_tcp("RTP/AVP/TCP;unicast;interleaved=2-3"),
            Some((2, 3))
        );
        assert_eq!(
            canais_tcp("RTP/AVP;unicast;client_port=1-2,RTP/AVP/TCP;unicast"),
            Some((0, 1))
        );
    }

    #[test]
    fn pedidos_e_sdp() {
        let p = pedido(
            "SETUP",
            "rtsp://c:554/onvif1/track1",
            2,
            "",
            "Transport: RTP/AVP/TCP;unicast;interleaved=0-1\r\n",
        );
        assert_eq!(
            p,
            "SETUP rtsp://c:554/onvif1/track1 RTSP/1.0\r\nCSeq: 2\r\nUser-Agent: AuraFetch\r\nTransport: RTP/AVP/TCP;unicast;interleaved=0-1\r\n\r\n"
        );
        assert!(sdp_h265(96, "").contains("a=rtpmap:96 H265/90000\r\na=control:track1"));
        let (m, u, c, t) = ler_pedido(
            "SETUP rtsp://127.0.0.1:9/onvif1/track1 RTSP/1.0\r\nCSeq: 4\r\nTransport: RTP/AVP/TCP;interleaved=0-1\r\n\r\n",
        );
        assert_eq!(
            (m.as_str(), u.as_str(), c.as_str()),
            ("SETUP", "rtsp://127.0.0.1:9/onvif1/track1", "4")
        );
        assert!(t.contains("TCP"));
    }

    // Câmera falsa no jeito da Yoosee 38.x: DESCRIBE dá 400; OPTIONS/SETUP track1
    // (só TCP)/PLAY funcionam e mandam quadros RTP interleaved
    fn camera_falsa() -> u16 {
        let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = ouvinte.local_addr().unwrap().port();
        // Uma sessão por vez, como a câmera real: só o TEARDOWN libera
        let ocupada = Arc::new(AtomicBool::new(false));
        thread::spawn(move || {
            for conexao in ouvinte.incoming() {
                let Ok(mut c) = conexao else { break };
                let ocupada = ocupada.clone();
                thread::spawn(move || {
                    let mut leitor = Leitor::default();
                    let mut b = [0u8; 4096];
                    while let Ok(n) = c.read(&mut b) {
                        if n == 0 {
                            break;
                        }
                        for item in leitor.alimentar(&b[..n]) {
                            let Item::Mensagem(t) = item else { continue };
                            let (m, u, cseq, tr) = ler_pedido(&t);
                            let r = match m.as_str() {
                                "DESCRIBE" => {
                                    format!("RTSP/1.0 400 Bad Request\r\nCSeq: {cseq}\r\n\r\n")
                                }
                                "SETUP" if ocupada.load(Ordering::SeqCst) => format!(
                                    "RTSP/1.0 503 Service Unavailable\r\nCSeq: {cseq}\r\n\r\n"
                                ),
                                "TEARDOWN" => {
                                    ocupada.store(false, Ordering::SeqCst);
                                    format!("RTSP/1.0 200 OK\r\nCSeq: {cseq}\r\n\r\n")
                                }
                                "SETUP" if u.ends_with("/onvif1/track1") && tr.contains("TCP") => {
                                    format!(
                                        "RTSP/1.0 200 OK\r\nCSeq: {cseq}\r\nSession: 77;timeout=60\r\nTransport: {tr}\r\n\r\n"
                                    )
                                }
                                "SETUP" => format!(
                                    "RTSP/1.0 461 Unsupported Transport\r\nCSeq: {cseq}\r\n\r\n"
                                ),
                                "PLAY" if t.contains("Session: 77") => {
                                    // Como a câmera real: não responde ao PLAY, só manda o vídeo
                                    ocupada.store(true, Ordering::SeqCst);
                                    let mut r = Vec::new();
                                    for i in 0..3u8 {
                                        r.extend_from_slice(&[b'$', 0, 0, 4, 0x80, 0x60, 0, i]);
                                    }
                                    let _ = c.write_all(&r);
                                    continue;
                                }
                                _ => format!(
                                    "RTSP/1.0 200 OK\r\nCSeq: {cseq}\r\nPublic: OPTIONS, DESCRIBE, SETUP, PLAY\r\n\r\n"
                                ),
                            };
                            let _ = c.write_all(r.as_bytes());
                        }
                    }
                });
            }
        });
        porta
    }

    #[test]
    fn caminho_sem_describe_recebe_video() {
        let porta = camera_falsa();
        let e = super::super::endereco::ler(&format!("rtsp://admin:x@127.0.0.1:{porta}/onvif1"))
            .unwrap();
        let ok = testar_sem_describe(&e).unwrap();
        assert!(ok.starts_with("vídeo chegando (RTP payload 96"), "{ok}");
    }

    #[test]
    fn ponte_entrega_sdp_e_quadros_ao_player() {
        let porta = camera_falsa();
        let e = super::super::endereco::ler(&format!("rtsp://admin:x@127.0.0.1:{porta}/onvif1"))
            .unwrap();
        let ponte = Ponte::iniciar(e).unwrap();
        assert!(ponte.url.starts_with("rtsp://127.0.0.1:") && ponte.url.ends_with("/onvif1"));
        let local: u16 = ponte
            .url
            .trim_start_matches("rtsp://127.0.0.1:")
            .split('/')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        let mut p = TcpStream::connect(("127.0.0.1", local)).unwrap();
        let d = trocar(
            &mut p,
            &pedido("DESCRIBE", &ponte.url, 1, "", "Accept: application/sdp\r\n"),
        )
        .unwrap();
        assert_eq!(d.codigo, 200);
        assert!(d.corpo.contains("H265/90000"));
        let s = trocar(
            &mut p,
            &pedido(
                "SETUP",
                &format!("{}/track1", ponte.url),
                2,
                "",
                "Transport: RTP/AVP;unicast;client_port=5000-5001\r\n",
            ),
        )
        .unwrap();
        assert_eq!(s.codigo, 461);
        let s = trocar(
            &mut p,
            &pedido(
                "SETUP",
                &format!("{}/track1", ponte.url),
                3,
                "",
                "Transport: RTP/AVP/TCP;unicast;interleaved=0-1\r\n",
            ),
        )
        .unwrap();
        assert_eq!(s.codigo, 200);
        let (pl, sobra) = trocar_com_sobra(
            &mut p,
            &pedido("PLAY", &ponte.url, 4, "", "Session: AuraFetch1\r\n"),
        )
        .unwrap();
        assert_eq!(pl.codigo, 200);
        let mut leitor = Leitor::default();
        let mut quadros = leitor
            .alimentar(&sobra)
            .into_iter()
            .filter(|i| matches!(i, Item::Quadro { canal: 0, .. }))
            .count();
        let mut b = [0u8; 1024];
        let limite = Instant::now() + Duration::from_secs(3);
        while quadros < 3 && Instant::now() < limite {
            let n = p.read(&mut b).unwrap();
            quadros += leitor
                .alimentar(&b[..n])
                .into_iter()
                .filter(|i| matches!(i, Item::Quadro { canal: 0, .. }))
                .count();
        }
        assert_eq!(quadros, 3);
    }

    // Parar e Ver ao vivo 10 vezes seguidas, rápido: a câmera aceita uma sessão por vez e
    // todas as aberturas recebem vídeo (a ponte nova espera o TEARDOWN da anterior)
    #[test]
    fn dez_ciclos_rapidos_de_parar_e_ver() {
        let porta = camera_falsa();
        let e = super::super::endereco::ler(&format!("rtsp://127.0.0.1:{porta}/onvif1")).unwrap();
        for ciclo in 1..=10 {
            let inicio = Instant::now();
            let ponte = Ponte::iniciar(e.clone()).unwrap();
            let local: u16 = ponte
                .url
                .trim_start_matches("rtsp://127.0.0.1:")
                .split('/')
                .next()
                .unwrap()
                .parse()
                .unwrap();
            let mut p = TcpStream::connect(("127.0.0.1", local)).unwrap();
            let _ = trocar(&mut p, &pedido("DESCRIBE", &ponte.url, 1, "", "")).unwrap();
            let _ = trocar(
                &mut p,
                &pedido(
                    "SETUP",
                    &format!("{}/track1", ponte.url),
                    2,
                    "",
                    "Transport: RTP/AVP/TCP;unicast;interleaved=0-1\r\n",
                ),
            )
            .unwrap();
            let (pl, sobra) = trocar_com_sobra(
                &mut p,
                &pedido("PLAY", &ponte.url, 3, "", "Session: AuraFetch1\r\n"),
            )
            .unwrap();
            assert_eq!(pl.codigo, 200, "ciclo {ciclo}");
            let mut leitor = Leitor::default();
            let mut quadros = leitor
                .alimentar(&sobra)
                .into_iter()
                .filter(|i| matches!(i, Item::Quadro { canal: 0, .. }))
                .count();
            let mut b = [0u8; 1024];
            let limite = Instant::now() + Duration::from_secs(3);
            while quadros == 0 && Instant::now() < limite {
                let n = p.read(&mut b).unwrap_or(0);
                quadros += leitor
                    .alimentar(&b[..n])
                    .into_iter()
                    .filter(|i| matches!(i, Item::Quadro { canal: 0, .. }))
                    .count();
            }
            assert!(quadros > 0, "ciclo {ciclo} sem vídeo");
            // Sem esperar as tentativas de 2 s: a espera pelo TEARDOWN resolve antes
            assert!(
                inicio.elapsed() < Duration::from_millis(1800),
                "ciclo {ciclo} levou {:?}",
                inicio.elapsed()
            );
            // Parar: o player some e a ponte é solta; o próximo Ver ao vivo vem logo em seguida
            drop(p);
            drop(ponte);
        }
    }

    // Porta da ponte a partir da URL dela
    fn porta_da(ponte: &Ponte) -> u16 {
        ponte
            .url
            .trim_start_matches("rtsp://127.0.0.1:")
            .split('/')
            .next()
            .unwrap()
            .parse()
            .unwrap()
    }

    // Faz DESCRIBE/SETUP/PLAY na ponte e devolve a conexão já recebendo vídeo
    fn tocar(ponte: &Ponte) -> TcpStream {
        let mut p = TcpStream::connect(("127.0.0.1", porta_da(ponte))).unwrap();
        let _ = trocar(&mut p, &pedido("DESCRIBE", &ponte.url, 1, "", "")).unwrap();
        let _ = trocar(
            &mut p,
            &pedido(
                "SETUP",
                &format!("{}/track1", ponte.url),
                2,
                "",
                "Transport: RTP/AVP/TCP;unicast;interleaved=0-1\r\n",
            ),
        )
        .unwrap();
        let (pl, _) = trocar_com_sobra(
            &mut p,
            &pedido("PLAY", &ponte.url, 3, "", "Session: AuraFetch1\r\n"),
        )
        .unwrap();
        assert_eq!(pl.codigo, 200);
        p
    }

    // Espera o contador desta câmera chegar a `n` (o TEARDOWN corre noutra thread)
    fn esperar_sessoes(e: &Endereco, n: usize) -> bool {
        let limite = Instant::now() + Duration::from_secs(3);
        while Instant::now() < limite {
            if sessoes_abertas(e) == n {
                return true;
            }
            thread::sleep(Duration::from_millis(20));
        }
        false
    }

    // Quem não conhece o caminho secreto da ponte recebe 404
    #[test]
    fn ponte_recusa_url_sem_o_caminho_secreto() {
        let porta = camera_falsa();
        let e = super::super::endereco::ler(&format!("rtsp://127.0.0.1:{porta}/onvif1")).unwrap();
        let ponte = Ponte::iniciar(e).unwrap();
        assert!(ponte.url.contains("/af-"));
        let local = porta_da(&ponte);
        let mut p = TcpStream::connect(("127.0.0.1", local)).unwrap();
        let r = trocar(
            &mut p,
            &pedido(
                "DESCRIBE",
                &format!("rtsp://127.0.0.1:{local}/onvif1"),
                1,
                "",
                "",
            ),
        )
        .unwrap();
        assert_eq!(r.codigo, 404);
    }

    // Depois do player, uma segunda conexão à ponte é fechada sem resposta
    #[test]
    fn ponte_aceita_um_cliente_so() {
        let porta = camera_falsa();
        let e = super::super::endereco::ler(&format!("rtsp://127.0.0.1:{porta}/onvif1")).unwrap();
        let ponte = Ponte::iniciar(e).unwrap();
        let _player = tocar(&ponte);
        let mut intruso = TcpStream::connect(("127.0.0.1", porta_da(&ponte))).unwrap();
        intruso
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let _ = intruso.write_all(pedido("OPTIONS", &ponte.url, 1, "", "").as_bytes());
        let mut b = [0u8; 64];
        assert!(matches!(intruso.read(&mut b), Ok(0) | Err(_)));
    }

    // Um segundo PLAY na mesma conexão não abre outra sessão na câmera
    #[test]
    fn segundo_play_nao_abre_outra_sessao() {
        let porta = camera_falsa();
        let e = super::super::endereco::ler(&format!("rtsp://127.0.0.1:{porta}/onvif1")).unwrap();
        let ponte = Ponte::iniciar(e.clone()).unwrap();
        let mut p = tocar(&ponte);
        assert!(esperar_sessoes(&e, 1));
        let _ =
            p.write_all(pedido("PLAY", &ponte.url, 4, "", "Session: AuraFetch1\r\n").as_bytes());
        thread::sleep(Duration::from_millis(300));
        assert_eq!(sessoes_abertas(&e), 1);
    }

    // O player que some sem TEARDOWN ainda encerra a sessão na câmera e zera o contador
    #[test]
    fn player_que_some_encerra_a_sessao() {
        let porta = camera_falsa();
        let e = super::super::endereco::ler(&format!("rtsp://127.0.0.1:{porta}/onvif1")).unwrap();
        let ponte = Ponte::iniciar(e.clone()).unwrap();
        let p = tocar(&ponte);
        assert!(esperar_sessoes(&e, 1));
        drop(p);
        assert!(esperar_sessoes(&e, 0), "a sessão ficou aberta");
        // A câmera (uma sessão por vez) aceita a próxima na hora: o TEARDOWN chegou
        let outra = Ponte::iniciar(e).unwrap();
        let _ = tocar(&outra);
    }
}
