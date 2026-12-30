//! A sonda RTSP: conecta na câmera, pede OPTIONS e DESCRIBE (com autenticação Basic ou
//! Digest) e lê do SDP os codecs. Tudo por TCP com prazo, sem programa externo.

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

use base64::Engine;
use md5::{Digest, Md5};

use super::endereco::Endereco;

// #region Tipos
/// Uma resposta RTSP/HTTP: o código, os cabeçalhos e o corpo.
#[derive(Debug, Clone, Default)]
pub struct Resposta {
    pub codigo: u16,
    pub cabecalhos: Vec<(String, String)>,
    pub corpo: String,
}

/// O que a sonda descobriu da câmera.
#[derive(Debug, Clone, Default)]
pub struct Diagnostico {
    pub latencia_ms: u128,
    pub servidor: String,
    pub metodos: String,
    pub autenticacao: String,
    pub codigo_describe: u16,
    pub midias: Vec<String>,
}

const PRAZO: Duration = Duration::from_secs(5);
const AGENTE: &str = "AuraFetch";
// #endregion

// #region Sonda
// Testa a câmera: OPTIONS, depois DESCRIBE (repetido com a autenticação pedida)
pub fn testar(endereco: &Endereco) -> Result<Diagnostico, String> {
    let inicio = Instant::now();
    let uri = endereco.sem_credenciais();
    let opcoes = requisitar(
        &endereco.host,
        endereco.porta,
        &pedido("OPTIONS", &uri, 1, None, ""),
    )?;
    let latencia_ms = inicio.elapsed().as_millis();
    let mut describe = requisitar(
        &endereco.host,
        endereco.porta,
        &pedido("DESCRIBE", &uri, 2, None, "Accept: application/sdp\r\n"),
    )?;
    let mut autenticacao = "nenhuma".to_string();
    if describe.codigo == 401 {
        let desafio = describe
            .cabecalho("WWW-Authenticate")
            .unwrap_or_default()
            .to_string();
        if endereco.usuario.is_empty() {
            return Err("A câmera pede usuário e senha (401).".into());
        }
        let autorizacao = autorizar(&desafio, endereco, "DESCRIBE", &uri)?;
        autenticacao = desafio.split_whitespace().next().unwrap_or("?").to_string();
        describe = requisitar(
            &endereco.host,
            endereco.porta,
            &pedido(
                "DESCRIBE",
                &uri,
                3,
                Some(&autorizacao),
                "Accept: application/sdp\r\n",
            ),
        )?;
        if describe.codigo == 401 {
            return Err("Usuário ou senha recusados pela câmera (401).".into());
        }
    }
    Ok(Diagnostico {
        latencia_ms,
        servidor: opcoes
            .cabecalho("Server")
            .or(describe.cabecalho("Server"))
            .unwrap_or("(não informado)")
            .to_string(),
        metodos: opcoes
            .cabecalho("Public")
            .unwrap_or("(não informado)")
            .to_string(),
        autenticacao,
        codigo_describe: describe.codigo,
        midias: midias_do_sdp(&describe.corpo),
    })
}

// Texto do diagnóstico para o painel
pub fn descrever(diagnostico: &Diagnostico) -> String {
    let mut texto = format!(
        "Conectou em {} ms\nServidor: {}\nMétodos: {}\nAutenticação: {}\nDESCRIBE: {}\n",
        diagnostico.latencia_ms,
        diagnostico.servidor,
        diagnostico.metodos,
        diagnostico.autenticacao,
        diagnostico.codigo_describe
    );
    texto.push_str("\nMídias:\n");
    if diagnostico.midias.is_empty() {
        texto.push_str("  (o SDP não trouxe nenhuma)\n");
    }
    for midia in &diagnostico.midias {
        texto.push_str(&format!("  {midia}\n"));
    }
    texto
}

// Procura o ONVIF da câmera e pede a URL do vídeo: se ele respondeu e o texto do que achou
// (ou do que falta)
pub fn onvif_da_camera(endereco: &super::endereco::Endereco) -> (bool, String, Option<String>) {
    let (Some(porta), _) = super::onvif::descobrir_porta(&endereco.host, None) else {
        return (false, "nenhuma porta ONVIF respondeu: ligue o RTSP no app da câmera (nas Yoosee: Conexão NVR, desligada de fábrica).".into(), None);
    };
    let camera = super::onvif::Camera {
        host: endereco.host.clone(),
        porta,
        usuario: endereco.usuario.clone(),
        senha: endereco.senha.clone(),
    };
    match super::onvif::url_do_stream(&camera) {
        Ok(uri) => (
            true,
            format!(
                "porta {porta}, URL do vídeo: {} (o endereço está certo)",
                super::endereco::ler(&uri).map_or("(ilegível)".into(), |e| e.legivel())
            ),
            Some(uri),
        ),
        Err(erro) => (
            true,
            format!(
                "porta {porta}: {erro} Nas Yoosee, ligue a Conexão NVR no app e use a senha definida lá."
            ),
            None,
        ),
    }
}

// O resultado em uma linha: ✔ só quando o DESCRIBE deu certo (2xx); 401 é senha recusada;
// 400 depois da autenticação, com o ONVIF respondendo, é o firmware (Yoosee 38.x rejeita
// todo DESCRIBE Digest, em qualquer cliente); outro código (404…) é caminho ou pedido errado
pub fn veredito(diagnostico: &Diagnostico, onvif_respondeu: bool) -> (&'static str, String) {
    match diagnostico.codigo_describe {
        200..=299 => ("✔", "A câmera respondeu e descreveu o vídeo.".into()),
        401 | 403 => (
            "✖",
            format!(
                "A câmera recusou o acesso ({}): confira o usuário e a senha na URL (nas Yoosee, a senha de RTSP da Conexão NVR).",
                diagnostico.codigo_describe
            ),
        ),
        400 if diagnostico.autenticacao != "nenhuma" && onvif_respondeu => (
            "✖",
            "O firmware da câmera não suporta RTSP padrão (DESCRIBE com Digest rejeitado com 400, \
             em qualquer programa). Tente reiniciar a câmera, desligar e religar a Conexão NVR no app \
             e procurar atualização de firmware."
                .into(),
        ),
        400 if diagnostico.autenticacao != "nenhuma" => (
            "✖",
            "A câmera rejeitou o pedido autenticado (400). Confira se a Conexão NVR está ligada no \
             app e a senha dela; se estiver, o firmware pode não suportar RTSP padrão."
                .into(),
        ),
        404 => (
            "⚠",
            "A câmera respondeu, mas o caminho não existe (404): confira o /caminho da URL.".into(),
        ),
        codigo => (
            "⚠",
            format!("A câmera respondeu, mas o DESCRIBE falhou ({codigo})."),
        ),
    }
}
// #endregion

// #region Rede
// Conecta na câmera, com prazo, tentando cada endereço do nome (o IPv6 e o IPv4 do localhost)
pub fn conectar(host: &str, porta: u16) -> Result<TcpStream, String> {
    let sem_colchetes = host.trim_start_matches('[').trim_end_matches(']');
    let destinos = (sem_colchetes, porta).to_socket_addrs().map_err(|e| {
        format!(
            "Não achei {host}: {}",
            crate::compartilhado::rede::erro_pt(&e.to_string())
        )
    })?;
    let mut ultimo = format!("Não achei {host}");
    for destino in destinos {
        match TcpStream::connect_timeout(&destino, PRAZO) {
            Ok(conexao) => return Ok(conexao),
            Err(e) => {
                ultimo = format!(
                    "Sem conexão com {host}:{porta}: {}",
                    crate::compartilhado::rede::erro_pt(&e.to_string())
                )
            }
        }
    }
    Err(ultimo)
}

// Manda um pedido de texto (RTSP ou HTTP) e lê a resposta inteira, com prazo
pub fn requisitar(host: &str, porta: u16, pedido: &str) -> Result<Resposta, String> {
    let mut conexao = conectar(host, porta)?;
    conexao.set_read_timeout(Some(PRAZO)).ok();
    conexao.set_write_timeout(Some(PRAZO)).ok();
    conexao.write_all(pedido.as_bytes()).map_err(|e| {
        format!(
            "Falha ao enviar: {}",
            crate::compartilhado::rede::erro_pt(&e.to_string())
        )
    })?;
    let mut bruto = Vec::new();
    let mut buffer = [0u8; 4096];
    loop {
        match conexao.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => bruto.extend_from_slice(&buffer[..n]),
            Err(_) if !bruto.is_empty() => break,
            Err(e) => {
                return Err(format!(
                    "A câmera não respondeu: {}",
                    crate::compartilhado::rede::erro_pt(&e.to_string())
                ));
            }
        }
        if resposta_completa(&bruto) {
            break;
        }
    }
    ler_resposta(&String::from_utf8_lossy(&bruto))
}

// Monta um pedido RTSP
fn pedido(
    metodo: &str,
    uri: &str,
    sequencia: u32,
    autorizacao: Option<&str>,
    extra: &str,
) -> String {
    let autorizacao = autorizacao
        .map(|a| format!("Authorization: {a}\r\n"))
        .unwrap_or_default();
    format!(
        "{metodo} {uri} RTSP/1.0\r\nCSeq: {sequencia}\r\nUser-Agent: {AGENTE}\r\n{autorizacao}{extra}\r\n"
    )
}

// Diz se já chegou o cabeçalho e o corpo inteiro (pelo Content-Length)
fn resposta_completa(bruto: &[u8]) -> bool {
    let texto = String::from_utf8_lossy(bruto);
    let Some(fim) = texto.find("\r\n\r\n") else {
        return false;
    };
    let tamanho = texto[..fim]
        .lines()
        .find_map(|l| {
            l.split_once(':')
                .filter(|(n, _)| n.trim().eq_ignore_ascii_case("content-length"))
                .map(|(_, v)| v.trim().parse::<usize>().unwrap_or(0))
        })
        .unwrap_or(0);
    bruto.len() >= fim + 4 + tamanho
}

// Separa código, cabeçalhos e corpo
pub fn ler_resposta(texto: &str) -> Result<Resposta, String> {
    let (cabeca, corpo) = texto.split_once("\r\n\r\n").unwrap_or((texto, ""));
    let mut linhas = cabeca.lines();
    let status = linhas.next().ok_or("Resposta vazia da câmera.")?;
    let codigo = status
        .split_whitespace()
        .nth(1)
        .and_then(|c| c.parse().ok())
        .ok_or_else(|| format!("Resposta estranha: {status}"))?;
    let cabecalhos = linhas
        .filter_map(|l| l.split_once(':'))
        .map(|(n, v)| (n.trim().to_string(), v.trim().to_string()))
        .collect();
    Ok(Resposta {
        codigo,
        cabecalhos,
        corpo: corpo.to_string(),
    })
}

impl Resposta {
    // Um cabeçalho pelo nome, sem diferenciar maiúsculas
    pub fn cabecalho(&self, nome: &str) -> Option<&str> {
        self.cabecalhos
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(nome))
            .map(|(_, v)| v.as_str())
    }
}
// #endregion

// #region Autenticação
// A autorização de um pedido (para a ponte, que fala com a câmera por conta própria)
pub fn autorizar_pedido(
    desafio: &str,
    endereco: &Endereco,
    metodo: &str,
    uri: &str,
) -> Result<String, String> {
    autorizar(desafio, endereco, metodo, uri)
}

// Responde ao desafio do WWW-Authenticate (Basic ou Digest MD5)
fn autorizar(
    desafio: &str,
    endereco: &Endereco,
    metodo: &str,
    uri: &str,
) -> Result<String, String> {
    if desafio
        .trim_start()
        .to_ascii_lowercase()
        .starts_with("basic")
    {
        let credenciais = format!("{}:{}", endereco.usuario, endereco.senha);
        return Ok(format!(
            "Basic {}",
            base64::engine::general_purpose::STANDARD.encode(credenciais)
        ));
    }
    let realm = parametro(desafio, "realm").ok_or("Desafio Digest sem realm.")?;
    let nonce = parametro(desafio, "nonce").ok_or("Desafio Digest sem nonce.")?;
    let ha1 = md5_hex(&format!("{}:{realm}:{}", endereco.usuario, endereco.senha));
    let ha2 = md5_hex(&format!("{metodo}:{uri}"));
    let resposta = md5_hex(&format!("{ha1}:{nonce}:{ha2}"));
    Ok(format!(
        "Digest username=\"{}\", realm=\"{realm}\", nonce=\"{nonce}\", uri=\"{uri}\", response=\"{resposta}\"",
        endereco.usuario
    ))
}

// O valor de nome="valor" num cabeçalho de desafio
fn parametro<'a>(desafio: &'a str, nome: &str) -> Option<&'a str> {
    let inicio = desafio.find(&format!("{nome}=\""))? + nome.len() + 2;
    let fim = desafio[inicio..].find('"')?;
    Some(&desafio[inicio..inicio + fim])
}

// MD5 em hexadecimal minúsculo
fn md5_hex(texto: &str) -> String {
    Md5::digest(texto.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
// #endregion

// #region SDP
// As mídias do SDP: "video H264/90000", "audio PCMA/8000"...
fn midias_do_sdp(sdp: &str) -> Vec<String> {
    let mut midias = Vec::new();
    let mut tipo = "";
    for linha in sdp.lines().map(str::trim) {
        if let Some(m) = linha.strip_prefix("m=") {
            tipo = m.split_whitespace().next().unwrap_or("");
        } else if let Some(mapa) = linha.strip_prefix("a=rtpmap:") {
            let codec = mapa.split_whitespace().nth(1).unwrap_or(mapa);
            midias.push(format!("{tipo} {codec}"));
        }
    }
    midias
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn digest_da_yoosee() {
        let endereco = Endereco {
            usuario: "admin".into(),
            senha: "s3nha_X".into(),
            host: "c".into(),
            porta: 554,
            caminho: "/onvif1".into(),
        };
        let uri = "rtsp://c:554/onvif1";
        let a = autorizar(
            "Digest realm=\"HIipCamera\",nonce=\"abc\"",
            &endereco,
            "DESCRIBE",
            uri,
        )
        .unwrap();
        let ha1 = md5_hex("admin:HIipCamera:s3nha_X");
        let esperado = md5_hex(&format!(
            "{ha1}:abc:{}",
            md5_hex(&format!("DESCRIBE:{uri}"))
        ));
        assert!(
            a.starts_with("Digest username=\"admin\", realm=\"HIipCamera\", nonce=\"abc\""),
            "{a}"
        );
        assert!(a.ends_with(&format!("response=\"{esperado}\"")), "{a}");
    }

    #[test]
    fn quatrocentos_depois_da_senha_e_senha_errada() {
        let mut d = Diagnostico {
            latencia_ms: 1,
            servidor: String::new(),
            metodos: String::new(),
            autenticacao: "Digest".into(),
            codigo_describe: 400,
            midias: vec![],
        };
        let (icone, texto) = veredito(&d, true);
        assert_eq!(icone, "✖");
        assert!(
            texto.starts_with("O firmware da câmera não suporta RTSP padrão"),
            "{texto}"
        );
        let (_, texto) = veredito(&d, false);
        assert!(
            texto.starts_with("A câmera rejeitou o pedido autenticado (400)")
                && texto.contains("Conexão NVR"),
            "{texto}"
        );
        d.codigo_describe = 401;
        assert!(
            veredito(&d, true)
                .1
                .contains("senha de RTSP da Conexão NVR")
        );
        d.codigo_describe = 400;
        // Sem autenticação, 400 continua sendo pedido errado
        d.autenticacao = "nenhuma".into();
        assert_eq!(
            veredito(&d, true).1,
            "A câmera respondeu, mas o DESCRIBE falhou (400)."
        );
    }

    #[test]
    fn le_resposta_e_sdp() {
        let bruto = "RTSP/1.0 200 OK\r\nCSeq: 2\r\nContent-Length: 60\r\n\r\nm=video 0 RTP/AVP 96\r\na=rtpmap:96 H264/90000\r\nm=audio 0 RTP/AVP 8\r\n";
        let r = ler_resposta(bruto).unwrap();
        assert_eq!(r.codigo, 200);
        assert_eq!(r.cabecalho("cseq"), Some("2"));
        assert_eq!(midias_do_sdp(&r.corpo), vec!["video H264/90000"]);
    }

    #[test]
    fn digest_do_rfc2617() {
        // O exemplo do RFC 2617 (sem qop) dá este response
        let e = Endereco {
            usuario: "Mufasa".into(),
            senha: "Circle Of Life".into(),
            host: "h".into(),
            porta: 554,
            caminho: "/".into(),
        };
        let a = autorizar(
            "Digest realm=\"testrealm@host.com\", nonce=\"dcd98b7102dd2f0e8b11d0f600bfb0c093\"",
            &e,
            "GET",
            "/dir/index.html",
        )
        .unwrap();
        assert!(
            a.contains("response=\"670fd8c2df070c60b045671b8b24ff02\""),
            "{a}"
        );
    }

    #[test]
    fn sonda_num_servidor_falso() {
        let ouvinte = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = ouvinte.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for (i, conexao) in ouvinte.incoming().take(2).enumerate() {
                let mut c = conexao.unwrap();
                let mut b = [0u8; 1024];
                let _ = c.read(&mut b);
                let resposta = if i == 0 {
                    "RTSP/1.0 200 OK\r\nCSeq: 1\r\nServer: Falsa\r\nPublic: OPTIONS, DESCRIBE\r\n\r\n".to_string()
                } else {
                    let sdp = "m=video 0 RTP/AVP 96\r\na=rtpmap:96 H265/90000\r\n";
                    format!(
                        "RTSP/1.0 200 OK\r\nCSeq: 2\r\nContent-Length: {}\r\n\r\n{sdp}",
                        sdp.len()
                    )
                };
                c.write_all(resposta.as_bytes()).unwrap();
            }
        });
        let e = super::super::endereco::ler(&format!("rtsp://127.0.0.1:{porta}/s")).unwrap();
        let d = testar(&e).unwrap();
        assert_eq!(d.servidor, "Falsa");
        assert_eq!(d.midias, vec!["video H265/90000"]);
    }
}
// #endregion
