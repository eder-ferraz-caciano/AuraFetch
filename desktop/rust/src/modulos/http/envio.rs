//! Envia o pedido (ureq, em segundo plano) e classifica a resposta pelo Content-Type,
//! como o React: json, image, pdf, html, text ou binary.
//!
//! Cancelar: o ureq 2 não interrompe a conexão nem a espera dos cabeçalhos. O Cancelar (e o
//! Parar do Runner) solta a tela na hora; o download do corpo para no pedaço seguinte; a
//! conexão que não abre desiste em [`PRAZO_CONEXAO`]; e a espera dos cabeçalhos acaba no
//! prazo da requisição (30 s), com a resposta descartada.

use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use super::montagem::Pedido;

// O prazo para a mensagem: "300 ms", "1,5 s", "30 s"
pub fn prazo_em_texto(prazo: Duration) -> String {
    let ms = prazo.as_millis();
    if ms < 1000 {
        format!("{ms} ms")
    } else if ms % 1000 == 0 {
        format!("{} s", ms / 1000)
    } else {
        format!("{:.1} s", ms as f64 / 1000.0).replace('.', ",")
    }
}

// #region Tipos
/// A resposta recebida.
#[derive(Debug, Clone, PartialEq)]
pub struct Resposta {
    pub status: u16,
    pub status_texto: String,
    pub tempo_ms: u128,
    /// O mesmo tempo em microssegundos (respostas locais levam menos de 1 ms).
    pub tempo_us: u128,
    pub headers: Vec<(String, String)>,
    pub content_type: String,
    pub corpo: Vec<u8>,
    /// json, image, pdf, html, text ou binary.
    pub tipo: &'static str,
    /// O corpo passou do limite e foi cortado.
    pub cortado: bool,
}

/// Prazo padrão de uma requisição (o mesmo do React).
pub const PRAZO_PADRAO: Duration = Duration::from_secs(30);

/// Maior corpo de resposta guardado.
pub const LIMITE_RESPOSTA: u64 = 50 * 1024 * 1024;

/// Quantos redirecionamentos um envio segue.
const MAX_REDIRECIONAMENTOS: usize = 5;

/// O erro de um envio cancelado no meio.
pub const CANCELADO: &str = "Cancelado.";

/// Prazo para abrir a conexão (DNS + TCP + TLS): um servidor que não atende solta antes dos 30 s.
pub const PRAZO_CONEXAO: Duration = Duration::from_secs(10);
// #endregion

// #region Envio
// Envia o pedido e espera a resposta inteira (4xx/5xx também são resposta, não erro)
pub fn enviar(pedido: &Pedido, prazo: Duration) -> Result<Resposta, String> {
    enviar_cancelavel(pedido, prazo, &AtomicBool::new(false))
}

// Como `enviar`, mas para de baixar o corpo quando `cancelar` liga
pub fn enviar_cancelavel(
    pedido: &Pedido,
    prazo: Duration,
    cancelar: &AtomicBool,
) -> Result<Resposta, String> {
    // ws:// com método HTTP: aponta o método certo em vez de "URL inválida"
    let esquema = pedido.url.trim_start().to_ascii_lowercase();
    if esquema.starts_with("ws://") || esquema.starts_with("wss://") {
        return Err("Esta URL é de WebSocket (ws://): escolha WS no método.".into());
    }
    let agente = ureq::AgentBuilder::new()
        .timeout(prazo)
        .timeout_connect(PRAZO_CONEXAO.min(prazo))
        // Os redirecionamentos são seguidos aqui, para os headers não vazarem de host
        .redirects(0)
        .user_agent("AuraFetch")
        .tls_config(crate::compartilhado::tls::config_cliente())
        .build();
    let inicio = Instant::now();
    let (mut metodo, mut url) = (pedido.metodo.clone(), pedido.url.clone());
    let mut headers_envio = pedido.headers.clone();
    let mut corpo_envio = pedido.corpo.clone();
    let mut saltos = 0;
    let resposta = loop {
        let mut req = agente.request(&metodo, &url);
        for (k, v) in &headers_envio {
            req = req.set(k, v);
        }
        let resultado =
            if corpo_envio.is_empty() && !matches!(metodo.as_str(), "POST" | "PUT" | "PATCH") {
                req.call()
            } else {
                req.send_bytes(&corpo_envio)
            };
        let resposta = match resultado {
            Ok(r) => r,
            Err(ureq::Error::Status(_, r)) => r,
            Err(ureq::Error::Transport(t)) => return Err(erro_transporte(&t, prazo)),
        };
        let destino = match resposta.header("location") {
            Some(l)
                if (300..400).contains(&resposta.status()) && saltos < MAX_REDIRECIONAMENTOS =>
            {
                l.to_string()
            }
            _ => break resposta,
        };
        let Ok(novo) = url::Url::parse(&url).and_then(|base| base.join(&destino)) else {
            break resposta;
        };
        saltos += 1;
        headers_envio = headers_no_redirecionamento(&headers_envio, &url, novo.as_str());
        // 301/302/303 viram GET sem corpo (como os navegadores); 307/308 mantêm
        if matches!(resposta.status(), 301..=303) && metodo != "HEAD" {
            metodo = "GET".into();
            corpo_envio.clear();
            headers_envio.retain(|(k, _)| !k.eq_ignore_ascii_case("content-type"));
        }
        url = novo.to_string();
    };
    let status = resposta.status();
    let status_texto = resposta.status_text().to_string();
    let headers: Vec<(String, String)> = resposta
        .headers_names()
        .into_iter()
        .flat_map(|n| {
            resposta
                .all(&n)
                .into_iter()
                .map(move |v| (n.clone(), v.to_string()))
                .collect::<Vec<_>>()
        })
        .collect();
    let content_type = resposta.header("content-type").unwrap_or("").to_string();
    if cancelar.load(Ordering::SeqCst) {
        return Err(CANCELADO.into());
    }
    // Em pedaços: o Cancelar para o download no pedaço seguinte
    let mut corpo = Vec::new();
    let mut leitor = resposta.into_reader().take(LIMITE_RESPOSTA + 1);
    let mut pedaco = vec![0u8; 64 * 1024];
    loop {
        let lidos = leitor.read(&mut pedaco).map_err(|e| {
            format!(
                "A resposta foi interrompida: {}",
                crate::compartilhado::rede::erro_pt(&e.to_string())
            )
        })?;
        if lidos == 0 {
            break;
        }
        corpo.extend_from_slice(&pedaco[..lidos]);
        if cancelar.load(Ordering::SeqCst) {
            return Err(CANCELADO.into());
        }
    }
    let cortado = corpo.len() as u64 > LIMITE_RESPOSTA;
    corpo.truncate(LIMITE_RESPOSTA as usize);
    let tipo = classificar(&content_type, &corpo);
    Ok(Resposta {
        status,
        status_texto,
        tempo_ms: inicio.elapsed().as_millis(),
        tempo_us: inicio.elapsed().as_micros(),
        headers,
        content_type,
        corpo,
        tipo,
        cortado,
    })
}

// Ao mudar de host (ou de esquema/porta), só passam os headers sem credencial: os
// personalizados (X-API-Key…), Authorization e Cookie ficam no host original
fn headers_no_redirecionamento(
    headers: &[(String, String)],
    de: &str,
    para: &str,
) -> Vec<(String, String)> {
    let origem = |u: &str| {
        url::Url::parse(u).ok().map(|u| {
            (
                u.scheme().to_string(),
                u.host_str().map(str::to_ascii_lowercase),
                u.port_or_known_default(),
            )
        })
    };
    if origem(de) == origem(para) {
        return headers.to_vec();
    }
    const SEGUROS: [&str; 5] = [
        "accept",
        "accept-language",
        "accept-encoding",
        "content-type",
        "user-agent",
    ];
    headers
        .iter()
        .filter(|(k, _)| SEGUROS.contains(&k.to_ascii_lowercase().as_str()))
        .cloned()
        .collect()
}

// O tipo da resposta pelo Content-Type (sem tipo: JSON se o texto for JSON)
pub fn classificar(content_type: &str, corpo: &[u8]) -> &'static str {
    let ct = content_type.to_ascii_lowercase();
    if ct.contains("image/") {
        return "image";
    }
    if ct.contains("application/pdf") {
        return "pdf";
    }
    let texto = ct.contains("text/")
        || ct.contains("json")
        || ct.contains("xml")
        || ct.contains("javascript");
    if !texto && (ct.contains("application/") || ct.contains("font/")) {
        return "binary";
    }
    let e_json = || serde_json::from_slice::<serde_json::Value>(corpo).is_ok();
    if ct.contains("json") {
        return if e_json() { "json" } else { "text" };
    }
    if ct.contains("text/html") {
        return "html";
    }
    if !corpo.is_empty() && e_json() {
        "json"
    } else {
        "text"
    }
}
// #endregion

// #region Auxiliares
// Falha de rede em português
fn erro_transporte(t: &ureq::Transport, prazo: Duration) -> String {
    // Sem a URL: o texto do ureq começa por ela (uma URL de 120 KB virava a mensagem)
    let texto = texto_sem_url(t);
    let minusculo = texto.to_ascii_lowercase();
    if let Some(certificado) = crate::compartilhado::tls::erro_certificado(&texto) {
        return certificado;
    }
    // Erro do TLS (porta sem TLS, recusa): em português, não o texto do rustls
    if minusculo.contains("tls")
        || minusculo.contains("corrupt message")
        || minusculo.contains("alert")
    {
        return crate::compartilhado::tls::erro_tls(&texto);
    }
    if minusculo.contains("timed out")
        || minusculo.contains("would block")
        || minusculo.contains("temporarily unavailable")
    {
        return format!(
            "Sem resposta em {} (prazo da requisição).",
            prazo_em_texto(prazo)
        );
    }
    match t.kind() {
        ureq::ErrorKind::Dns => format!(
            "Não achei o servidor (DNS): {}",
            crate::compartilhado::rede::erro_pt(&texto)
        ),
        ureq::ErrorKind::ConnectionFailed => format!(
            "Sem conexão: {}",
            crate::compartilhado::rede::erro_pt(&texto)
        ),
        ureq::ErrorKind::InvalidUrl | ureq::ErrorKind::UnknownScheme => {
            "URL inválida: use http:// ou https:// e um host.".into()
        }
        ureq::ErrorKind::TooManyRedirects => "Redirecionamentos demais (mais de 5).".into(),
        _ => format!(
            "Falha na requisição: {}",
            crate::compartilhado::rede::erro_pt(&texto)
        ),
    }
}

// O erro do ureq sem a URL: o tipo, a mensagem e a causa (o `to_string` traz a URL inteira)
fn texto_sem_url(t: &ureq::Transport) -> String {
    let mut partes = vec![t.kind().to_string()];
    if let Some(m) = t.message() {
        partes.push(m.to_string());
    }
    if let Some(causa) = std::error::Error::source(t) {
        partes.push(causa.to_string());
    }
    let texto = partes.join(": ");
    crate::compartilhado::texto::encurtar(&texto, 300)
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ws_com_metodo_http_sugere_ws() {
        let pedido = Pedido {
            metodo: "GET".into(),
            url: "ws://127.0.0.1:1/x".into(),
            headers: vec![],
            corpo: vec![],
            sem_valor: vec![],
        };
        assert_eq!(
            enviar(&pedido, Duration::from_secs(1)).unwrap_err(),
            "Esta URL é de WebSocket (ws://): escolha WS no método."
        );
    }
    use std::io::Write;
    use std::net::TcpListener;

    // Servidor de um pedido: devolve o que recebeu como corpo, com o status pedido
    fn servidor(
        status: &'static str,
        tipo: &'static str,
    ) -> (String, std::thread::JoinHandle<String>) {
        let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = ouvinte.local_addr().unwrap().port();
        let t = std::thread::spawn(move || {
            let (mut c, _) = ouvinte.accept().unwrap();
            c.set_read_timeout(Some(Duration::from_millis(500)))
                .unwrap();
            let mut recebido = Vec::new();
            let mut buf = [0u8; 4096];
            while let Ok(n) = c.read(&mut buf) {
                if n == 0 {
                    break;
                }
                recebido.extend_from_slice(&buf[..n]);
                let texto = String::from_utf8_lossy(&recebido);
                if let Some(fim) = texto.find("\r\n\r\n") {
                    let tamanho = texto
                        .lines()
                        .find_map(|l| {
                            l.to_ascii_lowercase()
                                .strip_prefix("content-length:")
                                .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                        })
                        .unwrap_or(0);
                    if recebido.len() >= fim + 4 + tamanho {
                        break;
                    }
                }
            }
            let corpo = if tipo.contains("json") {
                "{\"ok\":true}".to_string()
            } else {
                "oi".to_string()
            };
            write!(c, "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nX-Teste: 1\r\n\r\n{corpo}", corpo.len()).unwrap();
            String::from_utf8_lossy(&recebido).to_string()
        });
        (format!("http://127.0.0.1:{porta}"), t)
    }

    #[test]
    fn envia_e_classifica() {
        let (url, t) = servidor("201 Created", "application/json");
        let p = Pedido {
            metodo: "POST".into(),
            url: format!("{url}/x"),
            headers: vec![("Content-Type".into(), "application/json".into())],
            corpo: b"{\"a\":1}".to_vec(),
            sem_valor: vec![],
        };
        let r = enviar(&p, PRAZO_PADRAO).unwrap();
        assert_eq!((r.status, r.tipo), (201, "json"));
        assert!(
            r.headers
                .iter()
                .any(|(k, v)| k.eq_ignore_ascii_case("x-teste") && v == "1")
        );
        let recebido = t.join().unwrap();
        assert!(recebido.starts_with("POST /x HTTP/1.1"));
        assert!(recebido.ends_with("{\"a\":1}"));
    }

    #[test]
    fn erro_http_e_resposta_e_recusa_e_erro() {
        let (url, t) = servidor("404 Not Found", "text/plain");
        let p = Pedido {
            metodo: "GET".into(),
            url,
            headers: vec![],
            corpo: vec![],
            sem_valor: vec![],
        };
        let r = enviar(&p, PRAZO_PADRAO).unwrap();
        assert_eq!(
            (r.status, r.tipo, r.corpo.as_slice()),
            (404, "text", &b"oi"[..])
        );
        t.join().unwrap();
        let fechado = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let p = Pedido {
            metodo: "GET".into(),
            url: format!("http://127.0.0.1:{fechado}"),
            headers: vec![],
            corpo: vec![],
            sem_valor: vec![],
        };
        assert!(
            enviar(&p, PRAZO_PADRAO)
                .unwrap_err()
                .starts_with("Sem conexão")
        );
    }

    #[test]
    fn classificacao() {
        assert_eq!(classificar("image/png", b""), "image");
        assert_eq!(classificar("application/octet-stream", b""), "binary");
        assert_eq!(classificar("", b"[1]"), "json");
        assert_eq!(classificar("application/json", b"x"), "text");
        assert_eq!(classificar("text/html; charset=utf-8", b"<p>"), "html");
    }

    // Cancelar no meio de um corpo lento para o download na hora (não espera os 30 s)
    #[test]
    fn cancelar_para_o_download_do_corpo() {
        use std::io::Write;
        let ouvinte = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = ouvinte.local_addr().unwrap().port();
        std::thread::spawn(move || {
            let (mut c, _) = ouvinte.accept().unwrap();
            let mut b = [0u8; 2048];
            let _ = c.read(&mut b);
            let _ = c.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 10000000\r\n\r\n");
            // Um pedaço a cada 100 ms: o corpo inteiro levaria quase 3 horas
            for _ in 0..600 {
                if c.write_all(&[b'x'; 100]).is_err() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        });
        let p = Pedido {
            metodo: "GET".into(),
            url: format!("http://127.0.0.1:{porta}/lento"),
            headers: vec![],
            corpo: vec![],
            sem_valor: vec![],
        };
        let cancelar = std::sync::Arc::new(AtomicBool::new(false));
        let sinal = cancelar.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(400));
            sinal.store(true, Ordering::SeqCst);
        });
        let inicio = Instant::now();
        let r = enviar_cancelavel(&p, PRAZO_PADRAO, &cancelar);
        assert_eq!(r.unwrap_err(), CANCELADO);
        assert!(
            inicio.elapsed() < Duration::from_secs(2),
            "{:?}",
            inicio.elapsed()
        );
    }

    // Servidor de uma resposta só que devolve o pedido recebido por um canal
    fn servidor_que_anota(resposta: String) -> (u16, std::sync::mpsc::Receiver<String>) {
        use std::io::Write;
        let ouvinte = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = ouvinte.local_addr().unwrap().port();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let (mut c, _) = ouvinte.accept().unwrap();
            let mut b = [0u8; 4096];
            let n = c.read(&mut b).unwrap_or(0);
            let _ = tx.send(String::from_utf8_lossy(&b[..n]).to_lowercase());
            let _ = c.write_all(resposta.as_bytes());
        });
        (porta, rx)
    }

    // Redirecionar para outro host não leva X-API-Key nem Authorization (B6)
    #[test]
    fn redirecionamento_para_outro_host_nao_leva_credenciais() {
        let (destino, recebido) =
            servidor_que_anota("HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok".into());
        // "localhost" e "127.0.0.1" são hosts diferentes para o redirecionamento
        let (origem, primeiro) = servidor_que_anota(format!(
            "HTTP/1.1 302 Found\r\nLocation: http://localhost:{destino}/fim\r\nContent-Length: 0\r\n\r\n"
        ));
        let p = Pedido {
            metodo: "GET".into(),
            url: format!("http://127.0.0.1:{origem}/inicio"),
            headers: vec![
                ("X-API-Key".into(), "segredo-123".into()),
                ("Authorization".into(), "Bearer abc".into()),
                ("Accept".into(), "application/json".into()),
            ],
            corpo: vec![],
            sem_valor: vec![],
        };
        let r = enviar_cancelavel(&p, PRAZO_PADRAO, &AtomicBool::new(false)).unwrap();
        assert_eq!(r.status, 200);
        assert!(primeiro.recv().unwrap().contains("x-api-key: segredo-123"));
        let segundo = recebido.recv().unwrap();
        assert!(!segundo.contains("segredo-123"), "{segundo}");
        assert!(!segundo.contains("bearer abc"), "{segundo}");
        assert!(segundo.contains("accept: application/json"), "{segundo}");
    }

    // No mesmo host, o redirecionamento leva os headers
    #[test]
    fn redirecionamento_no_mesmo_host_mantem_headers() {
        let de = "http://127.0.0.1:8080/a";
        let h = vec![("X-API-Key".to_string(), "k".to_string())];
        assert_eq!(
            headers_no_redirecionamento(&h, de, "http://127.0.0.1:8080/b"),
            h
        );
        assert!(headers_no_redirecionamento(&h, de, "http://127.0.0.1:9090/b").is_empty());
    }

    // N1: URL de 120 KB e o servidor fecha a conexão: mensagem curta, sem a URL, em pt-BR
    #[test]
    fn conexao_cortada_com_url_enorme() {
        let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = ouvinte.local_addr().unwrap().port();
        std::thread::spawn(move || {
            if let Ok((mut conexao, _)) = ouvinte.accept() {
                let mut lixo = [0u8; 4096];
                let _ = std::io::Read::read(&mut conexao, &mut lixo);
                drop(conexao);
            }
        });
        let pedido = Pedido {
            metodo: "GET".into(),
            url: format!(
                "http://127.0.0.1:{porta}/echo?q={}",
                "%C3%A9".repeat(20_000)
            ),
            headers: vec![],
            corpo: vec![],
            sem_valor: vec![],
        };
        let erro = enviar(&pedido, Duration::from_secs(5)).unwrap_err();
        assert!(
            erro.len() < 400,
            "{} bytes: {}",
            erro.len(),
            &erro[..200.min(erro.len())]
        );
        assert!(!erro.contains("%C3%A9"), "{erro}");
        assert!(
            !erro.to_ascii_lowercase().contains("unexpected eof"),
            "{erro}"
        );
        assert!(
            erro.contains("fechou a conexão") || erro.contains("caiu"),
            "{erro}"
        );
    }
}
// #endregion
