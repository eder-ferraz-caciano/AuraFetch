//! PTZ pelo ONVIF: descobre a porta do serviço, pega o perfil e manda mover e parar
//! (SOAP por HTTP, com o WS-UsernameToken).

use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use sha1::{Digest, Sha1};

use super::sonda::{Resposta, requisitar};

// #region Tipos
/// Onde e com quem falar ONVIF.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Camera {
    pub host: String,
    pub porta: u16,
    pub usuario: String,
    pub senha: String,
}

/// Portas em que as câmeras costumam pôr o ONVIF.
pub const PORTAS_COMUNS: [u16; 7] = [80, 8080, 5000, 8000, 2020, 8899, 10080];

/// Perfil usado quando a câmera não diz o dela (o das Yoosee/GWIPC).
const PERFIL_PADRAO: &str = "IPCProfilesToken1";

/// Caminhos do serviço de PTZ: o padrão e o das Yoosee.
const SERVICOS_PTZ: [&str; 2] = ["/onvif/ptz_service", "/onvif/deviceio_service"];
// #endregion

// #region Descoberta
// Acha a primeira porta que responde ao GetSystemDateAndTime (não pede senha) e devolve o
// log de cada tentativa (porta, o que respondeu)
pub fn descobrir_porta(host: &str, primeira: Option<u16>) -> (Option<u16>, Vec<String>) {
    let corpo = envelope(
        "",
        "<tds:GetSystemDateAndTime xmlns:tds=\"http://www.onvif.org/ver10/device/wsdl\"/>",
    );
    let mut log = Vec::new();
    // A porta que o usuário digitou vem primeiro; depois as comuns (sem repetir)
    let portas = primeira
        .into_iter()
        .chain(PORTAS_COMUNS.into_iter().filter(|p| Some(*p) != primeira));
    for porta in portas {
        let resposta = requisitar(
            host,
            porta,
            &post(host, porta, "/onvif/device_service", &corpo),
        );
        let (achou, linha) = avaliar_tentativa(porta, &resposta);
        log.push(linha);
        if achou {
            return (Some(porta), log);
        }
    }
    (None, log)
}

// Uma linha do log de descoberta e se a porta é ONVIF
fn avaliar_tentativa(porta: u16, resposta: &Result<Resposta, String>) -> (bool, String) {
    match resposta {
        Ok(r) if r.codigo == 200 && r.corpo.contains("SystemDateAndTime") => {
            (true, format!("✔ {porta}: ONVIF respondeu"))
        }
        Ok(r) => (
            false,
            format!("· {porta}: respondeu {}, mas não é ONVIF", r.codigo),
        ),
        Err(erro) => (false, format!("✖ {porta}: {erro}")),
    }
}
// #endregion

// #region Movimento
// Move sem parar na direção (x, y entre -1 e 1) até o `parar`
pub fn mover(camera: &Camera, x: f64, y: f64) -> Result<(), String> {
    let perfil = perfil(camera);
    let acao = format!(
        "<tptz:ContinuousMove xmlns:tptz=\"http://www.onvif.org/ver20/ptz/wsdl\" xmlns:tt=\"http://www.onvif.org/ver10/schema\"><tptz:ProfileToken>{perfil}</tptz:ProfileToken><tptz:Velocity><tt:PanTilt x=\"{x:.2}\" y=\"{y:.2}\"/></tptz:Velocity></tptz:ContinuousMove>"
    );
    enviar_ptz(camera, &acao)
}

// Para o movimento
pub fn parar(camera: &Camera) -> Result<(), String> {
    let perfil = perfil(camera);
    let acao = format!(
        "<tptz:Stop xmlns:tptz=\"http://www.onvif.org/ver20/ptz/wsdl\"><tptz:ProfileToken>{perfil}</tptz:ProfileToken><tptz:PanTilt>true</tptz:PanTilt><tptz:Zoom>true</tptz:Zoom></tptz:Stop>"
    );
    enviar_ptz(camera, &acao)
}

// Manda a ação ao serviço de PTZ, tentando os caminhos conhecidos
fn enviar_ptz(camera: &Camera, acao: &str) -> Result<(), String> {
    let corpo = envelope(&seguranca(&camera.usuario, &camera.senha), acao);
    let mut ultimo = String::new();
    for caminho in SERVICOS_PTZ {
        let resposta = requisitar(
            &camera.host,
            camera.porta,
            &post(&camera.host, camera.porta, caminho, &corpo),
        )?;
        if resposta.codigo == 200 {
            return Ok(());
        }
        ultimo = format!("{} em {caminho}", resposta.codigo);
    }
    Err(format!("A câmera recusou o PTZ ({ultimo})."))
}

// O token do primeiro perfil de mídia (ou o padrão das Yoosee)
fn perfil(camera: &Camera) -> String {
    let corpo = envelope(
        &seguranca(&camera.usuario, &camera.senha),
        "<trt:GetProfiles xmlns:trt=\"http://www.onvif.org/ver10/media/wsdl\"/>",
    );
    requisitar(
        &camera.host,
        camera.porta,
        &post(&camera.host, camera.porta, "/onvif/media_service", &corpo),
    )
    .ok()
    .filter(|r| r.codigo == 200)
    .and_then(|r| token_do_perfil(&r.corpo))
    .unwrap_or_else(|| PERFIL_PADRAO.to_string())
}
// #endregion

// #region URL do vídeo
// Pergunta à câmera a URL do vídeo (GetProfiles + GetStreamUri), em vez de chutar o caminho
pub fn url_do_stream(camera: &Camera) -> Result<String, String> {
    let token = perfil(camera);
    let corpo = envelope(
        &seguranca(&camera.usuario, &camera.senha),
        &format!(
            "<trt:GetStreamUri xmlns:trt=\"http://www.onvif.org/ver10/media/wsdl\" xmlns:tt=\"http://www.onvif.org/ver10/schema\"><trt:StreamSetup><tt:Stream>RTP-Unicast</tt:Stream><tt:Transport><tt:Protocol>RTSP</tt:Protocol></tt:Transport></trt:StreamSetup><trt:ProfileToken>{}</trt:ProfileToken></trt:GetStreamUri>",
            escapar_xml(&token)
        ),
    );
    let resposta = requisitar(
        &camera.host,
        camera.porta,
        &post(&camera.host, camera.porta, "/onvif/media_service", &corpo),
    )?;
    match resposta.codigo {
        200 => uri_da_resposta(&resposta.corpo)
            .ok_or_else(|| "A câmera respondeu ao ONVIF sem a URL do vídeo.".into()),
        400 | 401 | 403 => Err(format!(
            "O ONVIF recusou o usuário ou a senha ({}).",
            resposta.codigo
        )),
        codigo => Err(format!("O ONVIF respondeu {codigo} ao GetStreamUri.")),
    }
}

// O texto do <…:Uri> da resposta, com as entidades XML desfeitas
fn uri_da_resposta(xml: &str) -> Option<String> {
    let inicio = xml
        .find(":Uri>")
        .map(|i| i + 5)
        .or_else(|| xml.find("<Uri>").map(|i| i + 5))?;
    let fim = xml[inicio..].find('<')?;
    let uri = xml[inicio..inicio + fim]
        .trim()
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'");
    (!uri.is_empty()).then_some(uri)
}
// #endregion

// #region SOAP
// O envelope SOAP 1.2 com o cabeçalho de segurança e a ação
fn envelope(cabecalho: &str, corpo: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><s:Envelope xmlns:s=\"http://www.w3.org/2003/05/soap-envelope\"><s:Header>{cabecalho}</s:Header><s:Body>{corpo}</s:Body></s:Envelope>"
    )
}

// O pedido HTTP POST do SOAP
fn post(host: &str, porta: u16, caminho: &str, corpo: &str) -> String {
    format!(
        "POST {caminho} HTTP/1.1\r\nHost: {host}:{porta}\r\nContent-Type: application/soap+xml; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    )
}

// O WS-UsernameToken: digest = base64(sha1(nonce + criado + senha))
fn seguranca(usuario: &str, senha: &str) -> String {
    if usuario.is_empty() {
        return String::new();
    }
    let nonce = nonce();
    let criado = agora_iso();
    let mut sha = Sha1::new();
    sha.update(nonce);
    sha.update(criado.as_bytes());
    sha.update(senha.as_bytes());
    let b64 = base64::engine::general_purpose::STANDARD;
    format!(
        "<wsse:Security xmlns:wsse=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-secext-1.0.xsd\" xmlns:wsu=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-utility-1.0.xsd\"><wsse:UsernameToken><wsse:Username>{}</wsse:Username><wsse:Password Type=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-username-token-profile-1.0#PasswordDigest\">{}</wsse:Password><wsse:Nonce EncodingType=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-soap-message-security-1.0#Base64Binary\">{}</wsse:Nonce><wsu:Created>{criado}</wsu:Created></wsse:UsernameToken></wsse:Security>",
        escapar_xml(usuario),
        b64.encode(sha.finalize()),
        b64.encode(nonce)
    )
}
// #endregion

// #region Auxiliares
// O token="..." do primeiro <...Profiles ...> da resposta
fn token_do_perfil(xml: &str) -> Option<String> {
    let inicio = xml.find("Profiles ")?;
    let resto = &xml[inicio..];
    let token = resto.find("token=\"")? + 7;
    let fim = resto[token..].find('"')?;
    Some(resto[token..token + fim].to_string())
}

// 16 bytes de nonce, do relógio e do gerador de hash do sistema
fn nonce() -> [u8; 16] {
    use std::hash::{BuildHasher, RandomState};
    let a = RandomState::new().hash_one(SystemTime::now());
    let b = RandomState::new().hash_one(std::process::id());
    let mut bytes = [0u8; 16];
    bytes[..8].copy_from_slice(&a.to_le_bytes());
    bytes[8..].copy_from_slice(&b.to_le_bytes());
    bytes
}

// A hora atual em UTC no formato do WS-Security (2026-12-17T19:03:00Z)
fn agora_iso() -> String {
    let segundos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (dias, resto) = (segundos / 86_400, segundos % 86_400);
    let (ano, mes, dia) = crate::compartilhado::datas::data_civil(dias as i64);
    format!(
        "{ano:04}-{mes:02}-{dia:02}T{:02}:{:02}:{:02}Z",
        resto / 3600,
        resto % 3600 / 60,
        resto % 60
    )
}

// Escapa o texto para dentro de um elemento XML
fn escapar_xml(texto: &str) -> String {
    texto
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_a_uri_do_get_stream_uri() {
        let xml = "<trt:GetStreamUriResponse><trt:MediaUri><tt:Uri>rtsp://192.168.1.51:554/onvif1?a=1&amp;b=2</tt:Uri><tt:InvalidAfterConnect>false</tt:InvalidAfterConnect></trt:MediaUri></trt:GetStreamUriResponse>";
        assert_eq!(
            uri_da_resposta(xml).as_deref(),
            Some("rtsp://192.168.1.51:554/onvif1?a=1&b=2")
        );
        assert_eq!(uri_da_resposta("<x><tt:Uri></tt:Uri></x>"), None);
        assert_eq!(uri_da_resposta("<x/>"), None);
    }

    #[test]
    fn perfil_e_seguranca() {
        let xml =
            "<trt:Profiles fixed=\"true\" token=\"Perfil_1\"><tt:Name>x</tt:Name></trt:Profiles>";
        assert_eq!(token_do_perfil(xml).as_deref(), Some("Perfil_1"));
        assert!(seguranca("ad<m", "s").contains("<wsse:Username>ad&lt;m</wsse:Username>"));
        assert_eq!(seguranca("", "s"), "");
    }

    #[test]
    fn log_de_descoberta() {
        let ok = Ok(Resposta {
            codigo: 200,
            cabecalhos: vec![],
            corpo: "<SystemDateAndTime>".into(),
        });
        assert_eq!(
            avaliar_tentativa(80, &ok),
            (true, "✔ 80: ONVIF respondeu".to_string())
        );
        let outro = Ok(Resposta {
            codigo: 404,
            cabecalhos: vec![],
            corpo: String::new(),
        });
        assert_eq!(
            avaliar_tentativa(8080, &outro).1,
            "· 8080: respondeu 404, mas não é ONVIF"
        );
        assert!(
            avaliar_tentativa(5000, &Err("recusada".into()))
                .1
                .starts_with("✖ 5000")
        );
    }
}
// #endregion
