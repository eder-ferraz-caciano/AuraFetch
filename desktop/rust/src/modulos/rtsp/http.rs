//! Foto e MJPEG pelo HTTP da câmera (quando o RTSP não abre ou para ver um quadro parado):
//! tenta os caminhos conhecidos dos fabricantes com as credenciais do endereço (Basic) e
//! devolve o log de cada tentativa.

use std::io::Read;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use super::endereco::Endereco;

// #region Caminhos
/// Caminhos de foto (JPEG) dos fabricantes comuns: genérico, Hikvision, Dahua, ONVIF.
pub const CAMINHOS_FOTO: [&str; 9] = [
    "/snapshot.jpg",
    "/snap.jpg",
    "/image.jpg",
    "/cgi-bin/snapshot.cgi",
    "/cgi-bin/snapshot.cgi?channel=1",
    "/ISAPI/Streaming/channels/101/picture",
    "/Streaming/channels/101/picture",
    "/onvif/snapshot",
    "/snapshot",
];

/// Caminhos de MJPEG dos fabricantes comuns.
pub const CAMINHOS_MJPEG: [&str; 8] = [
    "/video.mjpg",
    "/mjpeg",
    "/video",
    "/video1",
    "/video1.mjpeg",
    "/cgi-bin/mjpeg?channel=0&subtype=1",
    "/Streaming/channels/101/httppreview",
    "/video.cgi",
];

/// Tamanho máximo de uma foto.
const LIMITE_FOTO: u64 = 15 * 1024 * 1024;
// #endregion

// #region Foto
// A primeira foto JPEG que a câmera der: (caminho, bytes, log)
pub fn capturar_foto(
    endereco: &Endereco,
    porta: u16,
) -> (Result<(String, Vec<u8>), String>, Vec<String>) {
    let mut log = Vec::new();
    // Porta fechada: uma linha só, em vez de um "conexão recusada" por caminho
    // Porta fechada: a frase vai só no resultado (no log também, ela saía duas vezes)
    if let Err(erro) = porta_aberta(endereco, porta) {
        return (Err(erro), log);
    }
    for caminho in CAMINHOS_FOTO {
        match pedir(endereco, porta, caminho) {
            Ok((tipo, mut leitor)) if tipo.starts_with("image/") || tipo.is_empty() => {
                let mut bytes = Vec::new();
                if leitor
                    .by_ref()
                    .take(LIMITE_FOTO)
                    .read_to_end(&mut bytes)
                    .is_ok()
                    && e_jpeg(&bytes)
                {
                    log.push(format!(
                        "✔ {caminho}: {}",
                        crate::modulos::http::exibicao::tamanho(bytes.len())
                    ));
                    return (Ok((caminho.to_string(), bytes)), log);
                }
                log.push(format!("· {caminho}: não veio um JPEG"));
            }
            Ok((tipo, _)) => log.push(format!("· {caminho}: respondeu {tipo}")),
            Err(erro) => log.push(format!("✖ {caminho}: {erro}")),
        }
    }
    (
        Err("Nenhum caminho de foto respondeu com JPEG.".into()),
        log,
    )
}

// A porta HTTP da câmera aceita conexão? (fechada: diz isso numa frase)
fn porta_aberta(endereco: &Endereco, porta: u16) -> Result<(), String> {
    crate::modulos::rede::ping::testar_porta(&endereco.host, porta)
        .map(|_| ())
        .map_err(|e| {
            if e.contains("recusad") {
                format!(
                    "A porta {porta} da câmera está fechada (conexão recusada): o HTTP dela pode estar em outra porta, ou desligado."
                )
            } else {
                e
            }
        })
}

// O texto do diagnóstico: o título, as linhas do log (se houver) e o fim
pub fn relatorio(titulo: &str, log: &[String], fim: &str) -> String {
    if log.is_empty() {
        format!("{titulo}\n\n{fim}")
    } else {
        format!("{titulo}\n{}\n\n{fim}", log.join("\n"))
    }
}

// O arquivo começa com o marcador do JPEG
fn e_jpeg(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0xFF, 0xD8])
}
// #endregion

// #region MJPEG
// O primeiro caminho que responde com MJPEG: (endereço para o player, log)
pub fn achar_mjpeg(endereco: &Endereco, porta: u16) -> (Result<String, String>, Vec<String>) {
    let mut log = Vec::new();
    // Porta fechada: a frase vai só no resultado (no log também, ela saía duas vezes)
    if let Err(erro) = porta_aberta(endereco, porta) {
        return (Err(erro), log);
    }
    for caminho in CAMINHOS_MJPEG {
        match pedir(endereco, porta, caminho) {
            Ok((tipo, _))
                if tipo.contains("multipart")
                    || tipo.contains("mjpeg")
                    || tipo.contains("mjpg") =>
            {
                log.push(format!("✔ {caminho}: {tipo}"));
                return (Ok(url_player(endereco, porta, caminho)), log);
            }
            Ok((tipo, _)) => log.push(format!("· {caminho}: respondeu {tipo}")),
            Err(erro) => log.push(format!("✖ {caminho}: {erro}")),
        }
    }
    (Err("Nenhum caminho de MJPEG respondeu.".into()), log)
}

// O endereço HTTP com as credenciais na URL (o GStreamer autentica com elas)
pub fn url_player(endereco: &Endereco, porta: u16, caminho: &str) -> String {
    format!(
        "http://{}{}:{porta}{caminho}",
        endereco.credenciais(true),
        endereco.host
    )
}
// #endregion

// #region Auxiliares
// GET com Basic; devolve o tipo do conteúdo e o leitor do corpo
fn pedir(
    endereco: &Endereco,
    porta: u16,
    caminho: &str,
) -> Result<(String, Box<dyn Read + Send + Sync>), String> {
    let url = format!("http://{}:{porta}{caminho}", endereco.host);
    let mut pedido = ureq::get(&url).timeout(Duration::from_secs(4));
    if !endereco.usuario.is_empty() {
        let chave = STANDARD.encode(format!("{}:{}", endereco.usuario, endereco.senha));
        pedido = pedido.set("Authorization", &format!("Basic {chave}"));
    }
    match pedido.call() {
        Ok(r) => Ok((r.content_type().to_ascii_lowercase(), r.into_reader())),
        Err(ureq::Error::Status(401, _)) => {
            Err("401 (senha errada ou a câmera pede Digest)".into())
        }
        Err(ureq::Error::Status(codigo, _)) => Err(format!("HTTP {codigo}")),
        Err(e) => Err(crate::compartilhado::rede::erro_pt(&e.to_string())),
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::rtsp::endereco;
    use std::io::Write;
    use std::net::TcpListener;

    // Um servidor HTTP mínimo que responde 404 a tudo e `alvo` com o tipo e o corpo dados
    fn servidor(alvo: &'static str, tipo: &'static str, corpo: &'static [u8]) -> u16 {
        let s = TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = s.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for conexao in s.incoming().flatten() {
                let mut c = conexao;
                let mut b = [0u8; 2048];
                let n = c.read(&mut b).unwrap_or(0);
                let pedido = String::from_utf8_lossy(&b[..n]).to_string();
                let caminho = pedido
                    .split_whitespace()
                    .nth(1)
                    .unwrap_or_default()
                    .to_string();
                let resposta: Vec<u8> = if caminho == alvo {
                    [format!("HTTP/1.1 200 OK\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", corpo.len()).as_bytes(), corpo].concat()
                } else {
                    b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                        .to_vec()
                };
                let _ = c.write_all(&resposta);
            }
        });
        porta
    }

    #[test]
    fn acha_a_foto_e_o_mjpeg() {
        let e = endereco::ler("rtsp://admin:s%40nha@127.0.0.1/onvif1").unwrap();
        let porta = servidor(
            "/cgi-bin/snapshot.cgi",
            "image/jpeg",
            &[0xFF, 0xD8, 0xFF, 0xD9],
        );
        let (foto, log) = capturar_foto(&e, porta);
        assert_eq!(foto.unwrap().0, "/cgi-bin/snapshot.cgi");
        assert_eq!(log.len(), 4);
        assert!(log[0].contains("HTTP 404"));
        let porta = servidor("/mjpeg", "multipart/x-mixed-replace; boundary=x", b"");
        let (url, _) = achar_mjpeg(&e, porta);
        assert_eq!(
            url.unwrap(),
            format!("http://admin:s%40nha@127.0.0.1:{porta}/mjpeg")
        );
    }

    // Porta fechada: a frase só no resultado, o log vazio (N2: saía duas vezes)
    #[test]
    fn porta_fechada_uma_vez() {
        let porta = {
            let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            l.local_addr().unwrap().port()
        };
        let e = super::super::endereco::ler("rtsp://127.0.0.1/onvif1").unwrap();
        let (r, log) = capturar_foto(&e, porta);
        assert!(log.is_empty(), "{log:?}");
        assert!(r.unwrap_err().contains("está fechada"));
        let (r, log) = achar_mjpeg(&e, porta);
        assert!(log.is_empty(), "{log:?}");
        assert!(r.unwrap_err().contains("está fechada"));
        assert_eq!(relatorio("Foto pelo HTTP", &[], "x"), "Foto pelo HTTP\n\nx");
        assert_eq!(
            relatorio("Foto pelo HTTP", &["✖ /a: 404".into()], "x"),
            "Foto pelo HTTP\n✖ /a: 404\n\nx"
        );
    }
}
