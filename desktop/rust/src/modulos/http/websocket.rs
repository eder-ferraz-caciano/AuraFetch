//! WebSocket: conecta numa thread (com o mesmo prazo de conexão do HTTP), recebe e envia
//! mensagens de texto e avisa a tela por um canal; a tela lê o canal num timer.

use std::io::ErrorKind;
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::time::Duration;

use tungstenite::client::IntoClientRequest;
use tungstenite::http::HeaderValue;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket};

// #region Tipos
/// O que a tela pede à conexão.
pub enum Comando {
    Enviar(String),
    Fechar,
}

/// O que a conexão conta à tela.
#[derive(Debug, PartialEq)]
pub enum Evento {
    Conectada(String),
    Recebida(String),
    Erro(String),
    Fechada(String),
}

/// Uma conexão aberta: mande comandos e leia eventos.
pub struct Conexao {
    pub comandos: Sender<Comando>,
    pub eventos: Receiver<Evento>,
}

/// O maior texto mostrado de uma mensagem (o resto é cortado com aviso).
pub const LIMITE_MENSAGEM: usize = 64 * 1024;
/// O maior tamanho de mensagem aceito do servidor.
const LIMITE_RECEBER: usize = 16 * 1024 * 1024;
// #endregion

// #region Conexão
// Abre a conexão numa thread; o primeiro evento é Conectada ou Erro
pub fn conectar(url: &str, headers: &[(String, String)], prazo: Duration) -> Conexao {
    conectar_com_tls(
        url,
        headers,
        prazo,
        Some(crate::compartilhado::tls::config_cliente()),
    )
}

// Como conectar, com uma configuração TLS própria (os testes usam uma CA local)
pub fn conectar_com_tls(
    url: &str,
    headers: &[(String, String)],
    prazo: Duration,
    tls: Option<std::sync::Arc<rustls::ClientConfig>>,
) -> Conexao {
    crate::compartilhado::tls::instalar_provedor();
    let (tx_cmd, rx_cmd) = mpsc::channel();
    let (tx_evt, rx_evt) = mpsc::channel();
    let url = url.to_string();
    let headers = headers.to_vec();
    std::thread::spawn(move || {
        // Um panic na biblioteca vira erro na tela (a tela nunca fica presa em "Conectando…")
        let tx = tx_evt.clone();
        let resultado =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
                match abrir(&url, &headers, prazo, tls) {
                    Ok(socket) => {
                        let _ = tx_evt.send(Evento::Conectada(url));
                        laco(socket, &rx_cmd, &tx_evt);
                    }
                    Err(erro) => {
                        let _ = tx_evt.send(Evento::Erro(erro));
                    }
                }
            }));
        if resultado.is_err() {
            let _ = tx.send(Evento::Erro(
                "Falha interna na conexão (a conexão foi descartada).".into(),
            ));
        }
    });
    Conexao {
        comandos: tx_cmd,
        eventos: rx_evt,
    }
}

// Conecta o TCP com prazo e faz o handshake (TLS para wss://)
fn abrir(
    url: &str,
    headers: &[(String, String)],
    prazo: Duration,
    tls: Option<std::sync::Arc<rustls::ClientConfig>>,
) -> Result<WebSocket<MaybeTlsStream<TcpStream>>, String> {
    if !(url.starts_with("ws://") || url.starts_with("wss://")) {
        return Err("A URL do WebSocket precisa começar com ws:// ou wss://.".into());
    }
    let mut pedido = url
        .into_client_request()
        .map_err(|e| format!("URL inválida: {e}."))?;
    for (k, v) in headers {
        let nome = tungstenite::http::HeaderName::from_bytes(k.as_bytes())
            .map_err(|_| format!("Header inválido: {k}."))?;
        let valor =
            HeaderValue::from_str(v).map_err(|_| format!("Valor inválido no header {k}."))?;
        pedido.headers_mut().insert(nome, valor);
    }
    let uri = pedido.uri().clone();
    let host = uri
        .host()
        .unwrap_or_default()
        .trim_matches(['[', ']'])
        .to_string();
    let porta = uri
        .port_u16()
        .unwrap_or(if uri.scheme_str() == Some("wss") {
            443
        } else {
            80
        });
    let enderecos: Vec<_> = (host.as_str(), porta)
        .to_socket_addrs()
        .map_err(|_| format!("Não achou o endereço de {host} (DNS)."))?
        .collect();
    let mut ultimo = String::from("sem endereço");
    let mut tcp = None;
    for endereco in enderecos {
        match TcpStream::connect_timeout(&endereco, prazo) {
            Ok(s) => {
                tcp = Some(s);
                break;
            }
            Err(e) => ultimo = erro_tcp(&e),
        }
    }
    let tcp = tcp.ok_or_else(|| format!("Não conectou em {host}:{porta}: {ultimo}."))?;
    tcp.set_read_timeout(Some(prazo)).ok();
    tcp.set_write_timeout(Some(prazo)).ok();
    let config =
        tungstenite::protocol::WebSocketConfig::default().max_message_size(Some(LIMITE_RECEBER));
    let (socket, _) = tungstenite::client_tls_with_config(
        pedido,
        tcp,
        Some(config),
        tls.map(tungstenite::Connector::Rustls),
    )
    .map_err(|e| match e {
        tungstenite::HandshakeError::Failure(e) => erro_handshake(&e),
        tungstenite::HandshakeError::Interrupted(_) => {
            "O handshake não terminou no prazo.".to_string()
        }
    })?;
    // Depois do handshake, a leitura espera pouco para dar a vez aos comandos
    definir_espera(&socket, Some(Duration::from_millis(50)));
    Ok(socket)
}

// Lê mensagens e atende comandos até fechar
fn laco(
    mut socket: WebSocket<MaybeTlsStream<TcpStream>>,
    comandos: &Receiver<Comando>,
    eventos: &Sender<Evento>,
) {
    loop {
        match comandos.try_recv() {
            Ok(Comando::Enviar(texto)) => {
                if let Err(e) = socket.send(Message::text(texto)) {
                    let _ = eventos.send(Evento::Erro(format!("Não enviou: {e}.")));
                }
            }
            Ok(Comando::Fechar) | Err(TryRecvError::Disconnected) => {
                let _ = socket.close(None);
                let _ = socket.flush();
                let _ = eventos.send(Evento::Fechada("Desconectado.".into()));
                return;
            }
            Err(TryRecvError::Empty) => {}
        }
        match socket.read() {
            Ok(Message::Text(t)) => {
                if eventos.send(Evento::Recebida(t.to_string())).is_err() {
                    return;
                }
            }
            Ok(Message::Binary(b)) => {
                let _ = eventos.send(Evento::Recebida(format!("[binário, {} bytes]", b.len())));
            }
            Ok(Message::Close(quadro)) => {
                let motivo = quadro.map(|q| {
                    format!(
                        "O servidor fechou ({}{}).",
                        u16::from(q.code),
                        if q.reason.is_empty() {
                            String::new()
                        } else {
                            format!(": {}", q.reason)
                        }
                    )
                });
                let _ = eventos.send(Evento::Fechada(
                    motivo.unwrap_or_else(|| "O servidor fechou a conexão.".into()),
                ));
                return;
            }
            Ok(_) => {}
            Err(tungstenite::Error::Io(e))
                if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            Err(tungstenite::Error::ConnectionClosed | tungstenite::Error::AlreadyClosed) => {
                let _ = eventos.send(Evento::Fechada("A conexão foi fechada.".into()));
                return;
            }
            Err(e) => {
                let _ = eventos.send(Evento::Fechada(format!(
                    "A conexão caiu: {}.",
                    erro_leitura(&e)
                )));
                return;
            }
        }
    }
}
// #endregion

// #region Auxiliares
// Muda quanto a leitura espera (no TCP, mesmo por baixo do TLS)
fn definir_espera(socket: &WebSocket<MaybeTlsStream<TcpStream>>, espera: Option<Duration>) {
    match socket.get_ref() {
        MaybeTlsStream::Plain(s) => {
            s.set_read_timeout(espera).ok();
        }
        MaybeTlsStream::Rustls(s) => {
            s.get_ref().set_read_timeout(espera).ok();
        }
        _ => {}
    }
}

// O erro de conexão TCP em português
fn erro_tcp(e: &std::io::Error) -> String {
    match e.kind() {
        ErrorKind::ConnectionRefused => "conexão recusada (nada escutando nessa porta)".into(),
        ErrorKind::TimedOut | ErrorKind::WouldBlock => "o prazo acabou".into(),
        _ => crate::compartilhado::rede::erro_pt(&e.to_string()),
    }
}

// O erro da conexão aberta em português (o tungstenite fala inglês)
fn erro_leitura(e: &tungstenite::Error) -> String {
    use tungstenite::error::ProtocolError;
    match e {
        tungstenite::Error::Protocol(ProtocolError::ResetWithoutClosingHandshake) => {
            "o servidor derrubou a conexão sem o fechamento do WebSocket".into()
        }
        tungstenite::Error::Protocol(_) => "o servidor quebrou o protocolo WebSocket".into(),
        tungstenite::Error::Capacity(_) => "mensagem maior que o limite".into(),
        tungstenite::Error::Utf8(_) => "mensagem de texto com UTF-8 inválido".into(),
        tungstenite::Error::Io(io) => erro_tcp(io),
        tungstenite::Error::Tls(t) => crate::compartilhado::tls::erro_tls(&format!("{t:?} {t}")),
        _ => "falha na conexão".into(),
    }
}

// O erro do handshake em português
fn erro_handshake(e: &tungstenite::Error) -> String {
    match e {
        tungstenite::Error::Http(resposta) => format!(
            "O servidor respondeu HTTP {} em vez de aceitar o WebSocket.",
            resposta.status()
        ),
        tungstenite::Error::Tls(t) => crate::compartilhado::tls::erro_tls(&format!("{t:?} {t}")),
        // Erro do rustls dentro do Io (porta sem TLS, certificado): em português
        tungstenite::Error::Io(io) if io.get_ref().is_some_and(|e| e.is::<rustls::Error>()) => {
            crate::compartilhado::tls::erro_tls(&format!("{io:?} {io}"))
        }
        tungstenite::Error::Io(io) => {
            crate::compartilhado::tls::erro_certificado(&format!("{io:?} {io}"))
                .unwrap_or_else(|| format!("Falha no handshake: {}.", erro_tcp(io)))
        }
        outro => format!("Falha no handshake: {outro}."),
    }
}

// Corta uma mensagem longa para mostrar
pub fn cortar(texto: &str) -> String {
    if texto.len() <= LIMITE_MENSAGEM {
        return texto.to_string();
    }
    let mut fim = LIMITE_MENSAGEM;
    while !texto.is_char_boundary(fim) {
        fim -= 1;
    }
    format!(
        "{}… [cortado: {} bytes ao todo]",
        &texto[..fim],
        texto.len()
    )
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn erro_de_protocolo_em_portugues() {
        use tungstenite::error::ProtocolError;
        let e = erro_leitura(&tungstenite::Error::Protocol(
            ProtocolError::ResetWithoutClosingHandshake,
        ));
        assert_eq!(
            e,
            "o servidor derrubou a conexão sem o fechamento do WebSocket"
        );
        let e = erro_leitura(&tungstenite::Error::Protocol(
            ProtocolError::NonZeroReservedBits,
        ));
        assert_eq!(e, "o servidor quebrou o protocolo WebSocket");
    }

    // Servidor de eco de uma conexão
    fn eco() -> u16 {
        let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = ouvinte.local_addr().unwrap().port();
        std::thread::spawn(move || {
            let (s, _) = ouvinte.accept().unwrap();
            let mut ws = tungstenite::accept(s).unwrap();
            while let Ok(m) = ws.read() {
                if m.is_text() {
                    let t = m.into_text().unwrap();
                    ws.send(Message::text(format!("eco: {t}"))).unwrap();
                } else if m.is_close() {
                    break;
                }
            }
        });
        porta
    }

    // Espera o próximo evento (até 5 s)
    fn proximo(c: &Conexao) -> Evento {
        c.eventos
            .recv_timeout(Duration::from_secs(5))
            .expect("evento")
    }

    #[test]
    fn conecta_ecoa_e_fecha() {
        let porta = eco();
        let c = conectar(
            &format!("ws://127.0.0.1:{porta}/"),
            &[("X-A".into(), "1".into())],
            Duration::from_secs(5),
        );
        assert!(matches!(proximo(&c), Evento::Conectada(_)));
        c.comandos.send(Comando::Enviar("oi".into())).unwrap();
        assert_eq!(proximo(&c), Evento::Recebida("eco: oi".into()));
        c.comandos.send(Comando::Fechar).unwrap();
        assert_eq!(proximo(&c), Evento::Fechada("Desconectado.".into()));
    }

    #[test]
    fn erros_em_portugues() {
        let c = conectar("http://x", &[], Duration::from_secs(1));
        assert_eq!(
            proximo(&c),
            Evento::Erro("A URL do WebSocket precisa começar com ws:// ou wss://.".into())
        );
        // O Windows insiste cerca de 2 s numa porta fechada antes de dizer que foi recusada
        let livre = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let c = conectar(
            &format!("ws://127.0.0.1:{livre}"),
            &[],
            Duration::from_secs(4),
        );
        match proximo(&c) {
            Evento::Erro(e) => assert!(e.contains("conexão recusada"), "{e}"),
            outro => panic!("{outro:?}"),
        }
        // Um servidor HTTP comum recusa o upgrade
        let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = ouvinte.local_addr().unwrap().port();
        std::thread::spawn(move || {
            use std::io::{Read, Write};
            let (mut s, _) = ouvinte.accept().unwrap();
            let mut b = [0u8; 1024];
            let _ = s.read(&mut b);
            let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
        });
        let c = conectar(
            &format!("ws://127.0.0.1:{porta}"),
            &[],
            Duration::from_secs(2),
        );
        assert_eq!(
            proximo(&c),
            Evento::Erro(
                "O servidor respondeu HTTP 404 Not Found em vez de aceitar o WebSocket.".into()
            )
        );
        assert_eq!(cortar("abc"), "abc");
        assert!(cortar(&"é".repeat(LIMITE_MENSAGEM)).ends_with("ao todo]"));
    }
}
