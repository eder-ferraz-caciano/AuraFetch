//! Envia o pedido (ureq, em segundo plano) e classifica a resposta pelo Content-Type,
//! como o React: json, image, pdf, html, text ou binary.
//!
//! Cancelar (e o Parar do Runner): um vigia fecha o socket do envio (ureq 3,
//! `Agent::shutdown`), o que solta na hora o envio do corpo, a espera dos cabeçalhos e o
//! download. Só a abertura da conexão (DNS + TCP) não é interrompida: ela desiste em
//! [`PRAZO_CONEXAO`].

use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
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
    /// json, image, pdf, audio, video, html, text ou binary.
    pub tipo: &'static str,
    /// O corpo passou do limite e foi cortado.
    pub cortado: bool,
    /// O pote de cookies depois desta resposta (e dos redirecionamentos), para gravar.
    pub cookies: Option<super::cookies::Pote>,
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

/// Maior URL aceita (o `http` recusa a partir de 64 KB).
const LIMITE_URL: usize = 65_000;

/// De quanto em quanto tempo o vigia olha o Cancelar.
const VIGIA: Duration = Duration::from_millis(25);
// #endregion

// #region Envio
// Envia o pedido e espera a resposta inteira (4xx/5xx também são resposta, não erro)
pub fn enviar(pedido: &Pedido, prazo: Duration) -> Result<Resposta, String> {
    enviar_cancelavel(pedido, prazo, &AtomicBool::new(false))
}

// Como `enviar`, mas `cancelar` fecha a conexão na hora (envio, espera ou download)
pub fn enviar_cancelavel(
    pedido: &Pedido,
    prazo: Duration,
    cancelar: &AtomicBool,
) -> Result<Resposta, String> {
    enviar_para(pedido, prazo, cancelar, None)
}

/// O andamento de um download: bytes recebidos e o total (0: o servidor não disse).
#[derive(Debug, Default)]
pub struct Progresso {
    pub baixados: std::sync::atomic::AtomicU64,
    pub total: std::sync::atomic::AtomicU64,
}

/// Para onde vai o corpo num download direto para arquivo.
pub struct Destino<'a> {
    pub arquivo: &'a mut dyn std::io::Write,
    pub progresso: &'a Progresso,
}

/// Quanto do corpo um download guarda na memória (para a prévia e o tipo).
pub const PREVIA_DOWNLOAD: usize = 64 * 1024;

// Baixa a resposta direto num arquivo, em pedaços e sem o limite de 50 MB, contando o
// progresso; o corpo da Resposta traz só o começo (PREVIA_DOWNLOAD)
pub fn baixar(
    pedido: &Pedido,
    prazo: Duration,
    cancelar: &AtomicBool,
    arquivo: &mut dyn std::io::Write,
    progresso: &Progresso,
) -> Result<Resposta, String> {
    enviar_para(
        pedido,
        prazo,
        cancelar,
        Some(Destino { arquivo, progresso }),
    )
}

// O envio com o corpo na memória (destino None) ou num arquivo
fn enviar_para(
    pedido: &Pedido,
    prazo: Duration,
    cancelar: &AtomicBool,
    destino: Option<Destino>,
) -> Result<Resposta, String> {
    // ws:// com método HTTP: aponta o método certo em vez de "URL inválida"
    let esquema = pedido.url.trim_start().to_ascii_lowercase();
    if esquema.starts_with("ws://") || esquema.starts_with("wss://") {
        return Err("Esta URL é de WebSocket (ws://): escolha WS no método.".into());
    }
    let prazo = pedido
        .opcoes
        .timeout_ms
        .filter(|ms| *ms > 0)
        .map_or(prazo, Duration::from_millis);
    let tls = if pedido.opcoes.insecure_tls == Some(true) {
        crate::compartilhado::tls::config_ureq_inseguro()
    } else {
        crate::compartilhado::tls::config_ureq()
    };
    let proxy_digitado = pedido.opcoes.proxy.as_deref().map(str::trim).filter(|p| !p.is_empty());
    let proxy = match pedido.opcoes.proxy.as_deref().map(str::trim) {
        Some(p) if !p.is_empty() => Some(ler_proxy(p)?),
        _ => ureq3::Proxy::try_from_env(),
    };
    let agente: ureq3::Agent = ureq3::Agent::config_builder()
        .proxy(proxy)
        .timeout_global(Some(prazo))
        .timeout_connect(Some(PRAZO_CONEXAO.min(prazo)))
        // Os redirecionamentos são seguidos aqui, para os headers não vazarem de host
        .max_redirects(0)
        .max_redirects_will_error(false)
        .http_status_as_error(false)
        .allow_non_standard_methods(true)
        .max_idle_connections(0)
        .user_agent("AuraFetch")
        .tls_config(tls)
        .build()
        .into();
    // O vigia fecha o socket quando o Cancelar liga; sai sozinho quando o envio acaba
    let (fim, aviso) = mpsc::channel::<()>();
    std::thread::scope(|escopo| {
        let vigiado = agente.clone();
        escopo.spawn(move || {
            loop {
                match aviso.recv_timeout(VIGIA) {
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        if cancelar.load(Ordering::SeqCst) {
                            vigiado.shutdown();
                            return;
                        }
                    }
                    _ => return,
                }
            }
        });
        let resultado = enviar_com(&agente, pedido, prazo, cancelar, destino);
        drop(fim);
        // Qualquer erro depois do Cancelar é o próprio Cancelar (socket fechado)
        match resultado {
            Err(_) if cancelar.load(Ordering::SeqCst) => Err(CANCELADO.into()),
            // Proxy que recusa o túnel CONNECT (https:// passa por túnel; http:// vai direto)
            Err(e) if proxy_digitado.is_some() && e.contains("CONNECT") => Err(format!(
                "O proxy {} recusou o túnel CONNECT para a porta {} (URL https:// passa por túnel): confira se o proxy libera essa porta e se pede usuário e senha.",
                crate::compartilhado::texto::valor(proxy_digitado.unwrap_or_default()),
                porta_da_url(&pedido.url)
            )),
            // Proxy com nome que não existe
            Err(e) if e.starts_with("Não achei o servidor") && proxy_digitado.is_some() => Err(format!(
                "Não achei o proxy {} nem o servidor (DNS): confira o endereço do proxy.",
                crate::compartilhado::texto::valor(proxy_digitado.unwrap_or_default())
            )),
            // Com proxy digitado, a falha de conexão é com o proxy
            Err(e) if e.starts_with("Sem conexão") && proxy_digitado.is_some() => Err(format!(
                "O proxy {} não aceitou a conexão ({e}).",
                crate::compartilhado::texto::valor(proxy_digitado.unwrap_or_default())
            )),
            r => r,
        }
    })
}

// A porta da URL (a explícita ou a padrão do esquema)
fn porta_da_url(url: &str) -> u16 {
    url::Url::parse(url).ok().and_then(|u| u.port_or_known_default()).unwrap_or(80)
}

// O envio em si: segue os redirecionamentos e baixa o corpo em pedaços
fn enviar_com(
    agente: &ureq3::Agent,
    pedido: &Pedido,
    prazo: Duration,
    cancelar: &AtomicBool,
    mut destino: Option<Destino>,
) -> Result<Resposta, String> {
    let inicio = Instant::now();
    let (mut metodo, mut url) = (pedido.metodo.clone(), pedido.url.clone());
    let mut headers_envio = pedido.headers.clone();
    let mut corpo_envio = pedido.corpo.clone();
    let mut saltos = 0;
    let seguir = pedido.opcoes.follow_redirects != Some(false);
    let maximo = pedido
        .opcoes
        .max_redirects
        .map_or(MAX_REDIRECIONAMENTOS, |m| m as usize);
    let mut pote = pedido.cookies.clone();
    let resposta = loop {
        let mut com_cookie = headers_envio.clone();
        if let Some(c) = pote
            .as_ref()
            .and_then(|p| p.cabecalho(&url, super::cookies::agora()))
        {
            // O Cookie digitado pelo usuário vence o do pote
            if !com_cookie
                .iter()
                .any(|(k, _)| k.eq_ignore_ascii_case("cookie"))
            {
                com_cookie.push(("Cookie".into(), c));
            }
        }
        let req = montar(&metodo, &url, &com_cookie)?;
        let resultado =
            if corpo_envio.is_empty() && !matches!(metodo.as_str(), "POST" | "PUT" | "PATCH") {
                agente.run(req.body(()).map_err(|e| erro_montagem(&e))?)
            } else {
                agente.run(
                    req.body(corpo_envio.clone())
                        .map_err(|e| erro_montagem(&e))?,
                )
            };
        let resposta = resultado.map_err(|e| erro_envio(&e, prazo))?;
        let status = resposta.status().as_u16();
        if let Some(p) = pote.as_mut() {
            let novos: Vec<String> = resposta
                .headers()
                .get_all("set-cookie")
                .iter()
                .map(|v| String::from_utf8_lossy(v.as_bytes()).into_owned())
                .collect();
            p.guardar(&url, &novos, super::cookies::agora());
        }
        let destino = match resposta
            .headers()
            .get("location")
            .and_then(|l| l.to_str().ok())
        {
            Some(l) if seguir && (300..400).contains(&status) && saltos < maximo => l.to_string(),
            _ => break resposta,
        };
        let Ok(novo) = url::Url::parse(&url).and_then(|base| base.join(&destino)) else {
            break resposta;
        };
        saltos += 1;
        headers_envio = headers_no_redirecionamento(&headers_envio, &url, novo.as_str());
        // 301/302/303 viram GET sem corpo (como os navegadores); 307/308 mantêm
        if matches!(status, 301..=303) && metodo != "HEAD" {
            metodo = "GET".into();
            corpo_envio.clear();
            headers_envio.retain(|(k, _)| !k.eq_ignore_ascii_case("content-type"));
        }
        url = novo.to_string();
    };
    let status = resposta.status().as_u16();
    let mut status_texto = resposta
        .status()
        .canonical_reason()
        .unwrap_or("")
        .to_string();
    if seguir && saltos >= maximo && (300..400).contains(&status) && resposta.headers().contains_key("location") {
        status_texto = format!("{status_texto} (parou no máximo de {maximo} redirecionamentos)");
    }
    let headers: Vec<(String, String)> = resposta
        .headers()
        .iter()
        .map(|(n, v)| {
            (
                n.as_str().to_string(),
                String::from_utf8_lossy(v.as_bytes()).to_string(),
            )
        })
        .collect();
    let content_type = resposta
        .headers()
        .get("content-type")
        .map(|v| String::from_utf8_lossy(v.as_bytes()).to_string())
        .unwrap_or_default();
    if cancelar.load(Ordering::SeqCst) {
        return Err(CANCELADO.into());
    }
    // Em pedaços: o Cancelar também é visto entre um pedaço e outro
    let mut corpo = Vec::new();
    if let Some(d) = destino.as_ref() {
        let total = headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
            .and_then(|(_, v)| v.trim().parse::<u64>().ok())
            .unwrap_or(0);
        d.progresso.total.store(total, Ordering::SeqCst);
        d.progresso.baixados.store(0, Ordering::SeqCst);
    }
    let limite = if destino.is_some() {
        u64::MAX
    } else {
        LIMITE_RESPOSTA + 1
    };
    let mut leitor = resposta
        .into_body()
        .into_with_config()
        .limit(u64::MAX)
        .reader()
        .take(limite);
    let mut pedaco = vec![0u8; 64 * 1024];
    loop {
        let lidos = leitor.read(&mut pedaco).map_err(|e| {
            if e.kind() == std::io::ErrorKind::TimedOut {
                return format!("Sem resposta em {} (prazo da requisição).", prazo_em_texto(prazo));
            }
            format!(
                "A resposta foi interrompida: {}",
                crate::compartilhado::rede::erro_pt(&e.to_string())
            )
        })?;
        if lidos == 0 {
            break;
        }
        match destino.as_mut() {
            Some(d) => {
                d.arquivo.write_all(&pedaco[..lidos]).map_err(|e| {
                    format!(
                        "Não consegui gravar o arquivo: {}",
                        crate::compartilhado::rede::erro_pt(&e.to_string())
                    )
                })?;
                d.progresso
                    .baixados
                    .fetch_add(lidos as u64, Ordering::SeqCst);
                let falta = PREVIA_DOWNLOAD.saturating_sub(corpo.len());
                corpo.extend_from_slice(&pedaco[..lidos.min(falta)]);
            }
            None => corpo.extend_from_slice(&pedaco[..lidos]),
        }
        if cancelar.load(Ordering::SeqCst) {
            return Err(CANCELADO.into());
        }
    }
    if let Some(d) = destino.as_mut() {
        d.arquivo.flush().map_err(|e| {
            format!(
                "Não consegui gravar o arquivo: {}",
                crate::compartilhado::rede::erro_pt(&e.to_string())
            )
        })?;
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
        cookies: pote,
    })
}

// O proxy digitado: só http:// ou https:// (host:porta sem esquema vira http://)
fn ler_proxy(texto: &str) -> Result<ureq3::Proxy, String> {
    let com_esquema = if texto.contains("://") {
        texto.to_string()
    } else {
        format!("http://{texto}")
    };
    let minusculo = com_esquema.to_ascii_lowercase();
    if !(minusculo.starts_with("http://") || minusculo.starts_with("https://")) {
        return Err(format!(
            "Proxy {} não suportado: use http:// ou https://host:porta (SOCKS e outros esquemas não são suportados).",
            crate::compartilhado::texto::valor(texto)
        ));
    }
    ureq3::Proxy::new(&com_esquema).map_err(|_| {
        format!(
            "Proxy inválido: {} (use http://host:porta).",
            crate::compartilhado::texto::valor(texto)
        )
    })
}

// Monta o pedido do ureq 3; URL e headers inválidos viram mensagem com o nome do problema
fn montar(
    metodo: &str,
    url: &str,
    headers: &[(String, String)],
) -> Result<ureq3::http::request::Builder, String> {
    const URL_INVALIDA: &str = "URL inválida: use http:// ou https:// e um host.";
    // O `url` normaliza (acentos e espaços viram %XX), como o ureq 2 fazia
    let normal = url::Url::parse(url.trim()).map_err(|_| URL_INVALIDA.to_string())?;
    if !matches!(normal.scheme(), "http" | "https") || normal.host_str().is_none() {
        return Err(URL_INVALIDA.into());
    }
    // O limite do `http` (64 KB): servidores costumam recusar bem antes (8 a 16 KB)
    if normal.as_str().len() > LIMITE_URL {
        return Err(format!(
            "A URL é longa demais ({} KB; o limite é 64 KB). Mande os dados no corpo.",
            normal.as_str().len() / 1024
        ));
    }
    let metodo = ureq3::http::Method::from_bytes(metodo.as_bytes())
        .map_err(|_| format!("Método inválido: {}", metodo))?;
    let mut req = ureq3::http::Request::builder()
        .method(metodo)
        .uri(normal.as_str());
    for (k, v) in headers {
        let nome = ureq3::http::HeaderName::from_bytes(k.trim().as_bytes()).map_err(|_| {
            format!(
                "Header com nome inválido: \"{}\"",
                crate::compartilhado::texto::encurtar(k, 60)
            )
        })?;
        let valor = ureq3::http::HeaderValue::from_str(v).map_err(|_| {
            format!(
                "O header \"{}\" tem um valor inválido (quebra de linha ou caractere de controle).",
                nome
            )
        })?;
        req = req.header(nome, valor);
    }
    Ok(req)
}

// Erro ao montar o pedido (o http recusa algo que passou pela conferência)
fn erro_montagem(e: &ureq3::http::Error) -> String {
    format!(
        "Pedido inválido: {}",
        crate::compartilhado::texto::encurtar(&e.to_string(), 200)
    )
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
    let mut ct = content_type.to_ascii_lowercase();
    // Sem tipo ou com o genérico: a assinatura dos bytes decide (PNG, PDF, MP3…)
    if ct.trim().is_empty() || ct.contains("octet-stream") || ct.contains("binary/") {
        if let Some(t) = super::mime::por_assinatura(corpo) {
            ct = t.to_string();
        }
    }
    if ct.contains("audio/") {
        return "audio";
    }
    if ct.contains("video/") {
        return "video";
    }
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
// Falha de rede em português (sem a URL: uma URL de 120 KB virava a mensagem)
fn erro_envio(e: &ureq3::Error, prazo: Duration) -> String {
    use ureq3::Error as E;
    let texto = crate::compartilhado::texto::encurtar(&texto_do_erro(e), 300);
    let prazo_esgotado = || {
        format!("Sem resposta em {} (prazo da requisição).", prazo_em_texto(prazo))
    };
    let rede = || crate::compartilhado::rede::erro_pt(&texto);
    if let Some(certificado) = crate::compartilhado::tls::erro_certificado(&texto) {
        return certificado;
    }
    // O rustls chega embrulhado em Io: porta sem TLS, recusa ou alerta, em português
    let minusculo = texto.to_ascii_lowercase();
    if minusculo.contains("tls")
        || minusculo.contains("corrupt message")
        || minusculo.contains("alert")
    {
        return crate::compartilhado::tls::erro_tls(&texto);
    }
    // A falha de DNS do sistema também chega como Io
    if [
        "lookup",
        "resolve",
        "name or service",
        "no such host",
        "nodename",
    ]
    .iter()
    .any(|t| minusculo.contains(t))
    {
        return format!("Não achei o servidor (DNS): {}", rede());
    }
    match e {
        E::Timeout(_) => prazo_esgotado(),
        E::HostNotFound => "Não achei o servidor (DNS): o nome não existe ou não há rede.".into(),
        E::BadUri(_) => "URL inválida: use http:// ou https:// e um host.".into(),
        E::TooManyRedirects => "Redirecionamentos demais (mais de 5).".into(),
        E::ConnectionFailed => format!("Sem conexão: {}", rede()),
        E::Tls(_) | E::Rustls(_) | E::Pem(_) => crate::compartilhado::tls::erro_tls(&texto),
        E::Io(io) => match io.kind() {
            std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock => prazo_esgotado(),
            std::io::ErrorKind::ConnectionRefused
            | std::io::ErrorKind::HostUnreachable
            | std::io::ErrorKind::NetworkUnreachable
            | std::io::ErrorKind::AddrNotAvailable => format!("Sem conexão: {}", rede()),
            std::io::ErrorKind::UnexpectedEof
            | std::io::ErrorKind::ConnectionReset
            | std::io::ErrorKind::ConnectionAborted
            | std::io::ErrorKind::BrokenPipe => "O servidor fechou a conexão sem responder.".into(),
            _ => format!("Falha na requisição: {}", rede()),
        },
        // Porta sem TLS ou servidor que não fala HTTP: a resposta não é HTTP
        E::Protocol(_) => format!("A resposta não é HTTP válido: {}", rede()),
        _ => format!("Falha na requisição: {}", rede()),
    }
}

// O texto do erro com a causa, sem a URL
fn texto_do_erro(e: &ureq3::Error) -> String {
    let mut partes = vec![e.to_string()];
    let mut causa = std::error::Error::source(e);
    while let Some(c) = causa {
        partes.push(c.to_string());
        causa = c.source();
    }
    partes.dedup();
    partes.join(": ")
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
            opcoes: Default::default(),
            cookies: None,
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
            opcoes: Default::default(),
            cookies: None,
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
            opcoes: Default::default(),
            cookies: None,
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
            opcoes: Default::default(),
            cookies: None,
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
            opcoes: Default::default(),
            cookies: None,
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
            opcoes: Default::default(),
            cookies: None,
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

    // N1: URL de 120 KB: mensagem curta, sem a URL, em pt-BR (nem chega a conectar)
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
            opcoes: Default::default(),
            cookies: None,
        };
        let erro = enviar(&pedido, Duration::from_secs(5)).unwrap_err();
        assert!(
            erro.len() < 400,
            "{} bytes: {}",
            erro.len(),
            &erro[..200.min(erro.len())]
        );
        assert!(!erro.contains("%C3%A9"), "{erro}");
        assert!(erro.contains("longa demais"), "{erro}");
    }

    // O servidor lê o pedido e fecha sem responder: mensagem em pt-BR, sem "unexpected eof"
    #[test]
    fn servidor_que_fecha_sem_responder() {
        let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = ouvinte.local_addr().unwrap().port();
        std::thread::spawn(move || {
            if let Ok((mut conexao, _)) = ouvinte.accept() {
                let mut lixo = [0u8; 4096];
                let _ = std::io::Read::read(&mut conexao, &mut lixo);
            }
        });
        let pedido = Pedido {
            metodo: "GET".into(),
            url: format!("http://127.0.0.1:{porta}/fecha"),
            headers: vec![],
            corpo: vec![],
            sem_valor: vec![],
            opcoes: Default::default(),
            cookies: None,
        };
        let erro = enviar(&pedido, Duration::from_secs(5)).unwrap_err();
        assert!(!erro.to_ascii_lowercase().contains("eof"), "{erro}");
        assert!(
            erro.contains("fechou a conexão") || erro.contains("caiu"),
            "{erro}"
        );
    }

    // https:// numa porta sem TLS e host que não existe: mensagens em pt-BR
    #[test]
    fn tls_em_porta_sem_tls_e_dns() {
        let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = ouvinte.local_addr().unwrap().port();
        std::thread::spawn(move || {
            if let Ok((mut c, _)) = ouvinte.accept() {
                let mut b = [0u8; 4096];
                let _ = c.read(&mut b);
                let _ = c.write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\n\r\n");
            }
        });
        let mut pedido = Pedido {
            metodo: "GET".into(),
            url: format!("https://127.0.0.1:{porta}/"),
            headers: vec![],
            corpo: vec![],
            sem_valor: vec![],
            opcoes: Default::default(),
            cookies: None,
        };
        let erro = enviar(&pedido, Duration::from_secs(5)).unwrap_err();
        eprintln!("tls: {erro}");
        assert!(erro.contains("TLS") || erro.contains("HTTPS"), "{erro}");
        pedido.url = "http://nao-existe.invalid/".into();
        let erro = enviar(&pedido, Duration::from_secs(5)).unwrap_err();
        eprintln!("dns: {erro}");
        assert!(erro.starts_with("Não achei o servidor"), "{erro}");
    }
}
// #endregion
