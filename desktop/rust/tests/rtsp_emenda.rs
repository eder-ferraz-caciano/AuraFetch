//! A tela cinza do H.265, de ponta a ponta: uma câmera falsa manda vídeo de verdade com
//! quadros perdidos, e o decodificador do app (GStreamer) mostra o que o usuário veria. Sem a
//! emenda a imagem perde a cor até o próximo quadro-chave; com ela, não.
//!
//! O vídeo é sintético (`tests/dados/cena_h265.h265`, 90 quadros, um quadro-chave a cada 30):
//! ffmpeg -f lavfi -i testsrc2=s=320x180:r=15:d=6 -c:v libx265 -b:v 250k -pix_fmt yuv420p
//!   -x265-params keyint=30:min-keyint=30:scenecut=0:bframes=0:open-gop=0:repeat-headers=1:slices=2:ref=1:info=0
//!
//! `servir` (ignorado) deixa a mesma câmera no ar para o QA na tela:
//! AURAFETCH_CAMERA_PORTA=8654 cargo test --test rtsp_emenda servir -- --ignored --nocapture

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use aura_fetch::modulos::rtsp::gstreamer::VideoRtsp;
use aura_fetch::modulos::rtsp::{endereco, ponte::Ponte};
use aylis::media::{MediaSource, VideoDecoder, VideoDecoderFactory};

const CENA: &[u8] = include_bytes!("dados/cena_h265.h265");

// #region Câmera falsa
/// Como a câmera falsa se comporta.
#[derive(Clone)]
struct Camera {
    /// Recusa o DESCRIBE com 400 e não responde ao PLAY (Yoosee 38.x).
    sem_describe: bool,
    /// Pede Digest (admin / teste).
    com_senha: bool,
    /// Quadros que se perdem inteiros (posição no vídeo).
    perdidos: Vec<usize>,
    /// Quadros que perdem um pacote do meio.
    furados: Vec<usize>,
    /// O buraco aparece na numeração do RTP (perda na rede) ou não (perda na câmera).
    na_rede: bool,
    /// Pausa entre os quadros.
    pausa: Duration,
    /// Repete o vídeo sem parar.
    repete: bool,
    /// O vídeo servido.
    cena: Arc<Vec<u8>>,
    /// Quantos avisos de sessão viva e TEARDOWN chegaram.
    vivos: Arc<AtomicUsize>,
    encerradas: Arc<AtomicUsize>,
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            sem_describe: false,
            com_senha: false,
            perdidos: vec![],
            furados: vec![],
            na_rede: false,
            pausa: Duration::from_millis(4),
            repete: false,
            cena: Arc::new(CENA.to_vec()),
            vivos: Arc::default(),
            encerradas: Arc::default(),
        }
    }
}

impl Camera {
    // Põe a câmera no ar e devolve a porta
    fn ligar(&self, porta: u16) -> u16 {
        let ouvinte = TcpListener::bind(("127.0.0.1", porta)).unwrap();
        let porta = ouvinte.local_addr().unwrap().port();
        let camera = self.clone();
        thread::spawn(move || {
            for c in ouvinte.incoming().flatten() {
                let camera = camera.clone();
                thread::spawn(move || camera.atender(c));
            }
        });
        porta
    }

    // Conversa RTSP com quem conectou
    fn atender(&self, mut c: TcpStream) {
        let saida = Arc::new(Mutex::new(c.try_clone().unwrap()));
        let mut pendente = Vec::new();
        let mut b = [0u8; 4096];
        while let Ok(n) = c.read(&mut b) {
            if n == 0 {
                break;
            }
            pendente.extend_from_slice(&b[..n]);
            loop {
                // RTCP do player: pula
                if pendente.first() == Some(&b'$') {
                    if pendente.len() < 4 {
                        break;
                    }
                    let t = 4 + u16::from_be_bytes([pendente[2], pendente[3]]) as usize;
                    if pendente.len() < t {
                        break;
                    }
                    pendente.drain(..t);
                    continue;
                }
                let Some(fim) = pendente.windows(4).position(|j| j == b"\r\n\r\n") else {
                    break;
                };
                let pedido = String::from_utf8_lossy(&pendente[..fim]).to_string();
                pendente.drain(..fim + 4);
                if let Some(r) = self.responder(&pedido) {
                    saida.lock().unwrap().write_all(r.as_bytes()).unwrap();
                }
                if pedido.starts_with("PLAY") {
                    let (camera, saida) = (self.clone(), saida.clone());
                    thread::spawn(move || camera.transmitir(&saida));
                }
            }
        }
    }

    // A resposta a um pedido; None quando a câmera fica calada
    fn responder(&self, pedido: &str) -> Option<String> {
        let metodo = pedido.split_whitespace().next().unwrap_or_default();
        let campo = |nome: &str| {
            pedido
                .lines()
                .find_map(|l| l.strip_prefix(nome))
                .map(|v| v.trim().to_string())
        };
        let cseq = campo("CSeq:").unwrap_or_default();
        let resposta = |codigo: &str, extras: &str, corpo: &str| {
            Some(format!(
                "RTSP/1.0 {codigo}\r\nCSeq: {cseq}\r\n{extras}\r\n{corpo}"
            ))
        };
        let uri = pedido.split_whitespace().nth(1).unwrap_or_default();
        let autorizado = campo("Authorization:")
            .is_some_and(|a| a.contains(&format!("response=\"{}\"", digest(metodo, uri))));
        match metodo {
            "OPTIONS" => {
                return resposta(
                    "200 OK",
                    "Public: OPTIONS, DESCRIBE, SETUP, PLAY, TEARDOWN, GET_PARAMETER\r\n",
                    "",
                );
            }
            "DESCRIBE" if self.sem_describe => return resposta("400 Bad Request", "", ""),
            _ if self.com_senha && !autorizado => {
                return resposta(
                    "401 Unauthorized",
                    "WWW-Authenticate: Digest realm=\"teste\", nonce=\"abc\"\r\n",
                    "",
                );
            }
            _ => {}
        }
        match metodo {
            "DESCRIBE" if !uri.ends_with("/onvif1") => resposta("404 Not Found", "", ""),
            "DESCRIBE" => {
                let sdp = "v=0\r\no=- 0 0 IN IP4 127.0.0.1\r\ns=teste\r\nt=0 0\r\nm=video 0 RTP/AVP 98\r\na=rtpmap:98 H265/90000\r\na=control:trackID=1\r\n";
                resposta(
                    "200 OK",
                    &format!(
                        "Content-Type: application/sdp\r\nContent-Length: {}\r\n",
                        sdp.len()
                    ),
                    sdp,
                )
            }
            "SETUP" => match campo("Transport:") {
                Some(t) if t.contains("TCP") => resposta(
                    "200 OK",
                    &format!("Session: 77;timeout=9\r\nTransport: {t}\r\n"),
                    "",
                ),
                _ => resposta("461 Unsupported Transport", "", ""),
            },
            "PLAY" if self.sem_describe => None,
            "PLAY" => resposta("200 OK", "Session: 77\r\n", ""),
            "GET_PARAMETER" => {
                self.vivos.fetch_add(1, Ordering::SeqCst);
                resposta("200 OK", "Session: 77\r\n", "")
            }
            "TEARDOWN" => {
                self.encerradas.fetch_add(1, Ordering::SeqCst);
                resposta("200 OK", "", "")
            }
            _ => resposta("200 OK", "", ""),
        }
    }

    // Manda o vídeo em RTP interleaved, com as perdas pedidas
    fn transmitir(&self, saida: &Mutex<TcpStream>) {
        let quadros = quadros(&self.cena);
        let carga = if self.sem_describe { 96 } else { 98 };
        let (mut sequencia, mut tempo) = (65500u16, 0u32);
        loop {
            for (i, quadro) in quadros.iter().enumerate() {
                tempo = tempo.wrapping_add(6000);
                thread::sleep(self.pausa);
                let partes = pacotes(quadro);
                let ultimo = partes.len() - 1;
                let meio = partes.len() / 2;
                let mut fora = Vec::new();
                for (k, conteudo) in partes.iter().enumerate() {
                    let perdido =
                        self.perdidos.contains(&i) || (self.furados.contains(&i) && k == meio);
                    if !perdido || self.na_rede {
                        sequencia = sequencia.wrapping_add(1);
                    }
                    if perdido {
                        continue;
                    }
                    let marcador = if k == ultimo { 0x80 } else { 0 };
                    fora.extend([b'$', 0]);
                    fora.extend((conteudo.len() as u16 + 12).to_be_bytes());
                    fora.extend([0x80, carga | marcador]);
                    fora.extend(sequencia.to_be_bytes());
                    fora.extend(tempo.to_be_bytes());
                    fora.extend([9, 9, 9, 9]);
                    fora.extend(conteudo);
                }
                if saida.lock().unwrap().write_all(&fora).is_err() {
                    return;
                }
            }
            if !self.repete {
                // O fim do vídeo fecha a conexão: o player termina
                thread::sleep(Duration::from_millis(300));
                let _ = saida.lock().unwrap().shutdown(std::net::Shutdown::Both);
                return;
            }
        }
    }
}

// A resposta Digest certa para admin / teste
fn digest(metodo: &str, uri: &str) -> String {
    use md5::{Digest, Md5};
    let md5 = |t: String| -> String {
        Md5::digest(t.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    let (ha1, ha2) = (
        md5("admin:teste:teste".into()),
        md5(format!("{metodo}:{uri}")),
    );
    md5(format!("{ha1}:abc:{ha2}"))
}

// Os quadros do vídeo: os NALs de cada um (os parâmetros vão com o quadro seguinte)
fn quadros(cena: &[u8]) -> Vec<Vec<Vec<u8>>> {
    let inicios: Vec<usize> = (0..cena.len() - 2)
        .filter(|&i| cena[i..i + 3] == [0, 0, 1])
        .collect();
    let mut quadros: Vec<Vec<Vec<u8>>> = Vec::new();
    let mut atual: Vec<Vec<u8>> = Vec::new();
    let mut tem_slice = false;
    for (k, &i) in inicios.iter().enumerate() {
        let mut fim = inicios.get(k + 1).copied().unwrap_or(cena.len());
        while k + 1 < inicios.len() && cena[fim - 1] == 0 {
            fim -= 1;
        }
        let nal = cena[i + 3..fim].to_vec();
        let slice = (nal[0] >> 1) & 0x3F <= 31;
        if tem_slice && (!slice || nal[2] & 0x80 != 0) {
            quadros.push(std::mem::take(&mut atual));
            tem_slice = false;
        }
        tem_slice |= slice;
        atual.push(nal);
    }
    quadros.push(atual);
    quadros
}

// Os conteúdos RTP de um quadro: NAL inteiro, ou FU em pedaços de até 600 bytes
fn pacotes(nals: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let mut fora = Vec::new();
    for nal in nals {
        if nal.len() <= 600 {
            fora.push(nal.clone());
            continue;
        }
        let tipo = (nal[0] >> 1) & 0x3F;
        let pedacos: Vec<&[u8]> = nal[2..].chunks(600).collect();
        for (k, p) in pedacos.iter().enumerate() {
            let marca =
                if k == 0 { 0x80 } else { 0 } | if k + 1 == pedacos.len() { 0x40 } else { 0 };
            let mut c = vec![(nal[0] & 0x81) | (49 << 1), nal[1], marca | tipo];
            c.extend_from_slice(p);
            fora.push(c);
        }
    }
    fora
}
// #endregion

// #region O que o usuário vê
// A cor média (0 = cinza) de cada quadro que o decodificador do app mostra; None sem GStreamer
fn cores(url: &str) -> Option<Vec<u32>> {
    let url = url.to_string();
    let (envio, chegada) = std::sync::mpsc::channel();
    // Numa thread, com prazo: um vídeo preso falha o teste em vez de travar a suíte
    thread::spawn(move || {
        let mut d = match VideoRtsp::abrir(&url, Box::new(|| false)) {
            Ok(d) => d,
            Err(e) => {
                let _ = envio.send(Err(e));
                return;
            }
        };
        while let Some(f) = d.next_frame() {
            let (_, _, p) = f.image.source().to_rgba8().unwrap();
            let soma: u64 = p
                .chunks_exact(4)
                .map(|c| (c[..3].iter().max().unwrap() - c[..3].iter().min().unwrap()) as u64)
                .sum();
            if envio
                .send(Ok((soma / (p.len() as u64 / 4)) as u32))
                .is_err()
            {
                return;
            }
        }
        // O motivo do decodificador, para a falha não ser só "nenhum quadro"
        if let Some(e) = d.error() {
            let _ = envio.send(Err(e));
        }
    });
    let mut cores = Vec::new();
    // A primeira imagem espera o GStreamer carregar o decodificador do disco
    let mut prazo = Duration::from_secs(90);
    while let Ok(quadro) = chegada.recv_timeout(prazo) {
        match quadro {
            Ok(cor) => cores.push(cor),
            Err(e) if e.contains("não instalado") || e.contains("GStreamer: falta") => {
                eprintln!("PULADO: {e}");
                return None;
            }
            Err(e) => panic!("o vídeo não abriu: {e}"),
        }
        prazo = Duration::from_secs(4);
    }
    assert!(!cores.is_empty(), "nenhum quadro");
    Some(cores)
}

// O endereço da câmera falsa
fn url(porta: u16) -> String {
    format!("rtsp://admin:teste@127.0.0.1:{porta}/onvif1")
}

// Assiste pela ponte e confere que nenhum quadro ficou cinza
fn sem_cinza(camera: Camera, no_minimo: usize) {
    let porta = camera.ligar(0);
    let e = endereco::ler(&url(porta)).unwrap();
    let ponte = if camera.sem_describe {
        Ponte::iniciar(e)
    } else {
        Ponte::iniciar_padrao(e)
    }
    .unwrap();
    assert_eq!(ponte.sem_describe, camera.sem_describe);
    let Some(cores) = cores(&ponte.url) else {
        return;
    };
    let menor = cores.iter().min().unwrap();
    assert!(*menor > COLORIDO, "quadro cinza: {cores:?}");
    assert!(cores.len() >= no_minimo, "{} quadros", cores.len());
}

/// A cena tem cor média perto de 240; a tela cinza começa abaixo de 30.
const COLORIDO: u32 = 150;
// #endregion

// #region Testes
// O defeito existe: sem a ponte, o quadro-chave perdido deixa a tela cinza
#[test]
fn sem_a_emenda_a_tela_fica_cinza() {
    let camera = Camera {
        perdidos: vec![30],
        ..Default::default()
    };
    let porta = camera.ligar(0);
    let Some(cores) = cores(&url(porta)) else {
        return;
    };
    let sem_cor = cores.iter().filter(|c| **c < COLORIDO).count();
    assert!(
        sem_cor > 20 && cores.iter().min() < Some(&30),
        "esperava a tela cinza: {cores:?}"
    );
}

// Sem perda, a ponte não muda nada: os 90 quadros, todos coloridos
#[test]
fn sem_perda_passa_tudo() {
    sem_cinza(Camera::default(), 88);
}

// Quadro-chave perdido na câmera (sem buraco no RTP), nos dois caminhos
#[test]
fn quadro_chave_perdido_na_camera() {
    for sem_describe in [false, true] {
        sem_cinza(
            Camera {
                sem_describe,
                perdidos: vec![30],
                ..Default::default()
            },
            87,
        );
    }
}

// Quadro-chave e quadros comuns perdidos na rede (com buraco no RTP), com senha
#[test]
fn quadros_perdidos_na_rede() {
    sem_cinza(
        Camera {
            com_senha: true,
            na_rede: true,
            perdidos: vec![1, 12, 13, 14, 30, 47, 60, 61],
            ..Default::default()
        },
        80,
    );
}

// Quadros que perdem um pedaço (o quadro-chave e um comum)
#[test]
fn quadros_pela_metade() {
    sem_cinza(
        Camera {
            sem_describe: true,
            na_rede: true,
            furados: vec![30, 60, 75],
            ..Default::default()
        },
        85,
    );
}

// Fechar com a fila cheia (a tela parou de ler) não pode prender a thread do vídeo
#[test]
fn fechar_com_a_fila_cheia() {
    let camera = Camera {
        repete: true,
        pausa: Duration::ZERO,
        ..Default::default()
    };
    let porta = camera.ligar(0);
    let (envio, chegada) = std::sync::mpsc::channel();
    const VIDEOS: u64 = 6;
    for i in 0..VIDEOS {
        let (endereco, envio) = (url(porta), envio.clone());
        thread::spawn(move || {
            let mut d = match VideoRtsp::abrir(&endereco, Box::new(|| false)) {
                Ok(d) => d,
                Err(e) => return envio.send((i, Err(e))).unwrap(),
            };
            let imagem = d.next_frame().is_some();
            envio
                .send((i, Ok(if imagem { "imagem" } else { "sem imagem" })))
                .unwrap();
            // Ninguém lê: a saída, o decodificador e o RTSP enchem
            thread::sleep(Duration::from_millis(4000 + 500 * i));
            drop(d);
            envio.send((i, Ok("fechou"))).unwrap();
        });
    }
    let mut passos = Vec::new();
    while passos.len() < VIDEOS as usize * 2 {
        match chegada.recv_timeout(Duration::from_secs(90)) {
            Ok((_, Err(e))) if e.contains("não instalado") => return eprintln!("PULADO: {e}"),
            Ok((i, Err(e))) => panic!("o vídeo {i} não abriu: {e}"),
            Ok((i, Ok(passo))) => passos.push((i, passo)),
            Err(_) => panic!("vídeo preso; o que andou: {passos:?}"),
        }
    }
    assert!(passos.iter().all(|p| p.1 != "sem imagem"), "{passos:?}");
}

// A sessão pelo caminho padrão avisa que está viva e termina com TEARDOWN
#[test]
fn sessao_viva_e_encerrada() {
    let camera = Camera {
        com_senha: true,
        repete: true,
        ..Default::default()
    };
    let porta = camera.ligar(0);
    let e = endereco::ler(&url(porta)).unwrap();
    let ponte = Ponte::iniciar_padrao(e).unwrap();
    let Ok(mut d) = VideoRtsp::abrir(&ponte.url, Box::new(|| false)) else {
        eprintln!("PULADO: sem GStreamer");
        return;
    };
    let inicio = std::time::Instant::now();
    while inicio.elapsed() < Duration::from_secs(5) {
        d.next_frame().expect("o vídeo parou");
    }
    assert!(camera.vivos.load(Ordering::SeqCst) >= 1, "sem aviso");
    assert_eq!(camera.encerradas.load(Ordering::SeqCst), 0);
    drop(d);
    drop(ponte);
    let limite = std::time::Instant::now() + Duration::from_secs(10);
    while camera.encerradas.load(Ordering::SeqCst) == 0 && std::time::Instant::now() < limite {
        thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(camera.encerradas.load(Ordering::SeqCst), 1);
}

// Sem senha, ou com a errada, a ponte diz o motivo logo, sem insistir na câmera
#[test]
fn senha_que_falta_ou_errada_sai_logo() {
    let camera = Camera {
        com_senha: true,
        ..Default::default()
    };
    let porta = camera.ligar(0);
    for (acesso, motivo) in [("", "pede usuário e senha"), ("admin:errada@", "recusou")] {
        let e = endereco::ler(&format!("rtsp://{acesso}127.0.0.1:{porta}/onvif1")).unwrap();
        let ponte = Ponte::iniciar(e).unwrap();
        let fonte = MediaSource::File(ponte.url.clone().into());
        // O decodificador fica aberto: solto na hora, ele nem chega ao PLAY
        thread::spawn(move || {
            aylis::media::gst::GStreamer
                .open(&fonte)
                .map(|mut d| d.next_frame().is_some())
        });
        let inicio = std::time::Instant::now();
        while ponte.falha().is_none() && inicio.elapsed() < Duration::from_secs(4) {
            thread::sleep(Duration::from_millis(50));
        }
        let falha = ponte.falha().expect("a ponte não disse o motivo");
        assert!(falha.contains(motivo), "{falha}");
    }
}

// Um vídeo aberto logo depois do outro não herda o "fim" do anterior: o decodificador antigo
// termina antes, e a busca do player não mexe na conexão
#[test]
fn abrir_de_novo_nao_encerra_o_video() {
    use aura_fetch::modulos::rtsp::quadros;
    quadros::instalar();
    let camera = Camera {
        repete: true,
        pausa: Duration::from_millis(20),
        ..Default::default()
    };
    let porta = camera.ligar(0);
    for _ in 0..3 {
        let e = endereco::ler(&url(porta)).unwrap();
        let ponte = Ponte::iniciar_padrao(e).unwrap();
        let fonte = MediaSource::File(ponte.url.clone().into());
        let Ok(mut d) = aylis::media::open_video(&fonte) else {
            eprintln!("PULADO: sem GStreamer");
            return;
        };
        for i in 0..20 {
            assert!(d.next_frame().is_some(), "o vídeo terminou no quadro {i}");
            d.seek(0.0);
        }
    }
}

// A câmera falsa no ar para o QA na tela. AURAFETCH_CAMERA_PORTA (a porta; na seguinte, a que
// recusa o DESCRIBE), AURAFETCH_CAMERA_CENA (outro .h265 a 15 q/s), AURAFETCH_CAMERA_MINUTOS
#[test]
#[ignore = "serve a câmera falsa até o prazo"]
fn servir() {
    let var = |n: &str| std::env::var(n).ok();
    let numero = |n: &str, padrao: u16| var(n).and_then(|v| v.parse().ok()).unwrap_or(padrao);
    let porta = numero("AURAFETCH_CAMERA_PORTA", 8654);
    let cena = var("AURAFETCH_CAMERA_CENA").map_or(CENA.to_vec(), |c| std::fs::read(c).unwrap());
    let total = quadros(&cena).len();
    let camera = Camera {
        com_senha: true,
        // Um quadro-chave sim, um não, e um quadro comum por segundo
        perdidos: (0..total).filter(|i| i % 60 == 30 || i % 15 == 7).collect(),
        pausa: Duration::from_millis(66),
        repete: true,
        cena: Arc::new(cena),
        ..Default::default()
    };
    camera.ligar(porta);
    let yoosee = Camera {
        sem_describe: true,
        com_senha: false,
        ..camera
    };
    yoosee.ligar(porta + 1);
    eprintln!(
        "câmeras falsas em {porta} (padrão, admin/teste) e {} (sem DESCRIBE)",
        porta + 1
    );
    thread::sleep(Duration::from_secs(
        60 * numero("AURAFETCH_CAMERA_MINUTOS", 60) as u64,
    ));
}
// #endregion
