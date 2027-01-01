//! O endereço RTSP da câmera: lido, validado e mostrado sem a senha.
//! A validação é a defesa contra a injeção de opções do app antigo: nada que comece com
//! `-`, sem espaço nem caractere de controle, e só o esquema `rtsp://`.

// #region Tipos
/// Um endereço `rtsp://usuario:senha@host:porta/caminho` já separado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endereco {
    pub usuario: String,
    pub senha: String,
    pub host: String,
    pub porta: u16,
    pub caminho: String,
}

pub const PORTA_PADRAO: u16 = 554;
// #endregion

// #region Leitura
// Lê e valida um endereço RTSP digitado pelo usuário
pub fn ler(texto: &str) -> Result<Endereco, String> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Err("Informe o endereço da câmera (rtsp://usuário:senha@ip:554/caminho) ou escolha uma salva.".into());
    }
    if texto.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("O endereço não pode ter espaços nem caracteres de controle.".into());
    }
    let resto = texto
        .strip_prefix("rtsp://")
        .or_else(|| texto.strip_prefix("RTSP://"))
        .ok_or("O endereço precisa começar com rtsp://")?;
    let (autoridade, caminho) = resto.split_once('/').map_or((resto, ""), |(a, c)| (a, c));
    // Uma barra crua na senha corta o endereço no meio dela: o resto da senha viraria host e
    // caminho, à vista na tela e na lista. O erro não repete nada do que foi digitado
    if caminho
        .split(['?', '#'])
        .next()
        .unwrap_or_default()
        .contains('@')
    {
        return Err("Há um \"@\" depois da primeira \"/\" do endereço. Se a senha tem \"/\" ou \"@\", escreva %2F no lugar da \"/\" e %40 no lugar do \"@\" (no caminho, também %40).".into());
    }
    let (credenciais, servidor) = match autoridade.rsplit_once('@') {
        Some((c, s)) => (Some(c), s),
        None => (None, autoridade),
    };
    let (usuario, senha) = match credenciais {
        Some(c) => c.split_once(':').map_or((c, ""), |(u, s)| (u, s)),
        None => ("", ""),
    };
    let (host, porta) = separar_porta(servidor)?;
    if host.is_empty() {
        return Err("Falta o host depois de rtsp:// (ex.: rtsp://192.168.1.10:554/stream).".into());
    }
    let host_convertido = crate::compartilhado::rede::host_ascii(host).map_err(|_| {
        // Com ":" sobrando, o "host" pode ser usuário:senha sem o "@"
        if host.contains(':') {
            return "Host inválido: confira o endereço (com usuário e senha, falta o @ antes do host).".into();
        }
        format!(
            "Host inválido: \"{}\"",
            crate::compartilhado::texto::valor(host)
        )
    })?;
    let host = host_convertido.as_str();
    Ok(Endereco {
        usuario: decodificar(usuario),
        senha: decodificar(senha),
        host: host.to_string(),
        porta,
        caminho: format!("/{caminho}"),
    })
}
// #endregion

// #region Montagem
impl Endereco {
    // O endereço completo, com a senha (para o player e a sonda)
    pub fn completo(&self) -> String {
        format!(
            "rtsp://{}{}:{}{}",
            self.credenciais(true),
            self.host,
            self.porta,
            self.caminho
        )
    }

    // O endereço sem as credenciais (o que vai na linha do RTSP)
    pub fn sem_credenciais(&self) -> String {
        format!("rtsp://{}:{}{}", self.host, self.porta, self.caminho)
    }

    // O endereço para mostrar e guardar na lista, com a senha trocada por ***
    pub fn mascarado(&self) -> String {
        format!(
            "rtsp://{}{}:{}{}",
            self.credenciais(false),
            self.host,
            self.porta,
            self.caminho
        )
    }

    // O endereço para mostrar na tela: o usuário decodificado (usuário, não usu%C3%A1rio),
    // a senha trocada por *** e caracteres invisíveis à vista
    pub fn legivel(&self) -> String {
        let credenciais = match (self.usuario.is_empty(), self.senha.is_empty()) {
            (true, _) => String::new(),
            (false, true) => format!("{}@", self.usuario),
            (false, false) => format!("{}:***@", self.usuario),
        };
        crate::compartilhado::texto::valor(&format!(
            "rtsp://{credenciais}{}:{}{}",
            self.host,
            self.porta,
            esconder(&self.caminho)
        ))
    }

    // "usuario:senha@" (ou "usuario:***@"), vazio sem usuário
    pub fn credenciais(&self, com_senha: bool) -> String {
        match (self.usuario.is_empty(), self.senha.is_empty()) {
            (true, _) => String::new(),
            (false, true) => format!("{}@", codificar(&self.usuario)),
            (false, false) if com_senha => {
                format!("{}:{}@", codificar(&self.usuario), codificar(&self.senha))
            }
            (false, false) => format!("{}:***@", codificar(&self.usuario)),
        }
    }
}
// #endregion

// #region Senha no caminho
/// O que fica no lugar de uma senha escondida.
pub const ESCONDIDA: &str = "***";

/// Os nomes que levam senha no caminho ou na query de algumas câmeras (o fim do nome).
const NOMES_DE_SENHA: &[&str] = &[
    "password",
    "passwd",
    "passw",
    "pass",
    "pas",
    "pwd",
    "pswd",
    "psw",
    "pw",
    "senha",
    "clave",
    "token",
    "secret",
    "auth",
    "key",
    "session",
    "sig",
    "signature",
];

/// Os nomes que se sabe não levarem senha: o valor deles fica à vista.
const NOMES_INOFENSIVOS: &[&str] = &[
    "user",
    "usr",
    "username",
    "usuario",
    "login",
    "loginuse",
    "channel",
    "ch",
    "chn",
    "canal",
    "stream",
    "streamid",
    "streamtype",
    "subtype",
    "type",
    "unicast",
    "multicast",
    "proto",
    "protocol",
    "profile",
    "codec",
    "videocodec",
    "audiocodec",
    "audio",
    "video",
    "resolution",
    "res",
    "fps",
    "framerate",
    "bitrate",
    "compression",
    "camera",
    "cam",
    "id",
    "trackid",
    "track",
    "transportmode",
    "starttime",
    "endtime",
    "linkmode",
    "inst",
    "quality",
    "size",
    "format",
    "mode",
    "tcp",
    "source",
    "name",
    "index",
    "idx",
    "overview",
    "line",
];

// Troca por *** as senhas escritas no caminho ou na query (?password=…, /user=admin_password=…,
// /admin:senha/ch1). Na dúvida esconde: um parâmetro desconhecido só aparece se o valor for um
// número curto
pub fn esconder(caminho: &str) -> String {
    let (antes, query) = match caminho.find('?') {
        Some(p) => caminho.split_at(p),
        None => (caminho, ""),
    };
    let segmentos: Vec<&str> = antes.split('/').collect();
    let mut fora = Vec::new();
    for (i, segmento) in segmentos.iter().enumerate() {
        // /admin/senha/ch1
        let depois_do_usuario =
            i > 0 && segmentos[i - 1].eq_ignore_ascii_case("admin") && i + 1 < segmentos.len();
        fora.push(if segmento.is_empty() {
            String::new()
        } else if depois_do_usuario {
            ESCONDIDA.into()
        } else if segmento.contains('=') || tem_igual_codificado(segmento) {
            esconder_parametros(segmento)
        } else if let Some((usuario, senha)) = segmento.split_once(':') {
            let senha = if senha.is_empty() { "" } else { ESCONDIDA };
            format!("{usuario}:{senha}")
        } else {
            segmento.to_string()
        });
    }
    fora.join("/") + &esconder_parametros(query)
}

// O endereço inteiro (sem a senha das credenciais) com as senhas do caminho escondidas
pub fn esconder_url(url: &str) -> String {
    let inicio = url.find("://").map_or(0, |p| p + 3);
    match url[inicio..].find('/') {
        Some(p) => {
            let (servidor, caminho) = url.split_at(inicio + p);
            format!("{servidor}{}", esconder(caminho))
        }
        None => url.to_string(),
    }
}

// Esconde os valores de "nome=valor" separados por & ; ou _
fn esconder_parametros(texto: &str) -> String {
    let mut fora = String::new();
    let mut i = 0;
    while let Some(igual) = texto[i..].find('=').map(|p| p + i) {
        let nome = decodificar(&texto[i..igual]).to_lowercase();
        let nome = nome
            .rsplit(|c: char| !c.is_alphanumeric())
            .next()
            .unwrap_or_default();
        fora.push_str(&texto[i..=igual]);
        i = igual + 1;
        let fim = i + fim_do_valor(&texto[i..]);
        let valor = &texto[i..fim];
        fora.push_str(if valor.is_empty() || pode_mostrar(nome, valor) {
            valor
        } else {
            ESCONDIDA
        });
        i = fim;
    }
    let resto = &texto[i..];
    // Um "=" codificado, sem nenhum de verdade: %70wd%3Dsenha
    match resto.to_ascii_lowercase().find("%3d") {
        Some(p) => fora + &resto[..p + 3] + ESCONDIDA,
        None => fora + resto,
    }
}

// O valor deste parâmetro pode aparecer na tela e ir para o disco?
fn pode_mostrar(nome: &str, valor: &str) -> bool {
    if NOMES_DE_SENHA.iter().any(|n| nome.ends_with(n)) || tem_igual_codificado(valor) {
        return false;
    }
    NOMES_INOFENSIVOS.contains(&nome)
        || (nome != "p" && valor.len() <= 3 && valor.bytes().all(|b| b.is_ascii_digit()))
}

// Há um "=" escrito como %3D (outro parâmetro dentro do valor)?
fn tem_igual_codificado(texto: &str) -> bool {
    texto.to_ascii_lowercase().contains("%3d")
}

// O caminho ainda tem o *** de uma senha escondida (a câmera salva sem ela)
pub fn falta_senha(caminho: &str) -> bool {
    ["=", ":", "/", "%3D", "%3d"]
        .iter()
        .any(|antes| caminho.contains(&format!("{antes}{ESCONDIDA}")))
}

// Onde termina o valor de um parâmetro: no & ; ou _ que começa outro "nome=". Um & ou # solto
// é parte do valor (uma senha com & escrito cru)
fn fim_do_valor(resto: &str) -> usize {
    resto
        .char_indices()
        .find(|&(p, c)| {
            let depois = &resto[p + c.len_utf8()..];
            let ate = |fim: &[char]| depois.find(fim).filter(|&f| f > 0);
            match c {
                '&' | ';' => {
                    ate(&['=', '&', ';', '#']).is_some_and(|f| depois[f..].starts_with('='))
                }
                '_' => {
                    let nome = depois.trim_start_matches(|c: char| c.is_ascii_alphanumeric());
                    nome.len() < depois.len() && nome.starts_with('=')
                }
                _ => false,
            }
        })
        .map_or(resto.len(), |(p, _)| p)
}
// #endregion

// #region Auxiliares
// Separa "host:porta" (IPv6 vem entre colchetes); sem porta, a padrão
fn separar_porta(servidor: &str) -> Result<(&str, u16), String> {
    let (host, porta) = if servidor.starts_with('[') {
        match servidor.split_once("]:") {
            Some((h, p)) => (&servidor[..h.len() + 1], Some(p)),
            None => (servidor, None),
        }
    } else {
        match servidor.rsplit_once(':') {
            Some((h, p)) => (h, Some(p)),
            None => (servidor, None),
        }
    };
    let porta = match porta {
        Some(p) => p.parse::<u16>().ok().filter(|p| *p > 0).ok_or_else(|| {
            // Não repete o que veio: antes do "@" digitado, a "porta" é a senha
            String::from("Porta inválida: use um número de 1 a 65535 depois do host. Digitando usuário:senha, falta o @ e o host.")
        })?,
        None => PORTA_PADRAO,
    };
    Ok((host, porta))
}

// Põe %XX no que não pode ir cru nas credenciais da URL (@ : / % e afins)
fn codificar(texto: &str) -> String {
    texto
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                (b as char).to_string()
            }
            outro => format!("%{outro:02X}"),
        })
        .collect()
}

// Desfaz o %XX das credenciais (senha com @ ou : vem codificada)
fn decodificar(texto: &str) -> String {
    let bytes = texto.as_bytes();
    let mut saida = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match (bytes[i], hex) {
            (b'%', Some(valor)) => {
                saida.push(valor);
                i += 3;
            }
            (b, _) => {
                saida.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&saida).into_owned()
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_endereco_completo() {
        let e = ler("rtsp://admin:se%40nha@192.168.1.2:8554/onvif1").unwrap();
        assert_eq!(
            (
                e.usuario.as_str(),
                e.senha.as_str(),
                e.host.as_str(),
                e.porta
            ),
            ("admin", "se@nha", "192.168.1.2", 8554)
        );
        assert_eq!(e.caminho, "/onvif1");
        assert_eq!(e.mascarado(), "rtsp://admin:***@192.168.1.2:8554/onvif1");
        assert_eq!(e.sem_credenciais(), "rtsp://192.168.1.2:8554/onvif1");
    }

    #[test]
    fn porta_padrao_e_sem_usuario() {
        let e = ler("rtsp://camera.local/stream").unwrap();
        assert_eq!(e.porta, 554);
        assert_eq!(e.completo(), "rtsp://camera.local:554/stream");
    }

    #[test]
    fn recusa_injecao_e_lixo() {
        assert!(ler("-i /etc/passwd").is_err());
        assert!(ler("rtsp://-f/x").is_err());
        assert!(ler("rtsp://host/a b").is_err());
        assert!(ler("http://host/").is_err());
        assert!(ler("rtsp://host:99999/").is_err());
        assert!(ler("rtsp://host:0/").is_err());
    }

    // Senha no caminho ou na query: escondida; o resto fica como está
    #[test]
    fn senha_no_caminho_escondida() {
        for (de, para) in [
            (
                "/?user=admin&password=S3g&x=1",
                "/?user=admin&password=***&x=1",
            ),
            (
                "/user=admin_password=S_3g_channel=1_stream=0.sdp",
                "/user=admin_password=***_channel=1_stream=0.sdp",
            ),
            ("/a/PWD=ab/ch1?token=x/y", "/a/PWD=***/ch1?token=***"),
            ("/onvif1", "/onvif1"),
            ("/live?canal=1&senha=", "/live?canal=1&senha="),
            ("/ç?password=çé&é=1", "/ç?password=***&é=1"),
            ("/x?user=admin&pw=S3g", "/x?user=admin&pw=***"),
            (
                "/x?loginuse=admin&loginpas=S3g",
                "/x?loginuse=admin&loginpas=***",
            ),
            ("/x?p=123", "/x?p=***"),
            ("/admin:S3g/ch1", "/admin:***/ch1"),
            ("/admin/S3g/ch1", "/admin/***/ch1"),
            ("/admin/ch1", "/admin/ch1"),
            // Um & ou # cru dentro da senha
            ("/x?pwd=SEG&R3DO", "/x?pwd=***"),
            ("/x?pwd=SEG#R3DO&ch=2", "/x?pwd=***&ch=2"),
            // Nome ou sinal de igual codificado
            ("/x?pass%77ord=S3g", "/x?pass%77ord=***"),
            ("/x?user=a%26pwd%3DS3g", "/x?user=***"),
            ("/x%26pwd%3DS3g", "/x%26pwd%3D***"),
            // Desconhecido: só um número curto aparece
            ("/x?abc=S3g&n=2", "/x?abc=***&n=2"),
            (
                "/h264?ch=1&subtype=0&profile=Profile_1",
                "/h264?ch=1&subtype=0&profile=Profile_1",
            ),
            (
                "/Streaming/Channels/101?transportmode=unicast",
                "/Streaming/Channels/101?transportmode=unicast",
            ),
            ("/cam/realmonitor", "/cam/realmonitor"),
        ] {
            assert_eq!(esconder(de), para);
            // Esconder de novo não muda nada (a chave da lista e das zonas)
            assert_eq!(esconder(para), para);
            assert_eq!(falta_senha(para), para.contains(ESCONDIDA), "{para}");
        }
        assert_eq!(
            esconder_url("rtsp://a@h:554/x?pw=S3g"),
            "rtsp://a@h:554/x?pw=***"
        );
        assert_eq!(esconder_url("rtsp://[::1]:554"), "rtsp://[::1]:554");
        let e = ler("rtsp://a:b@h/?pwd=S3g").unwrap();
        assert!(!e.legivel().contains("S3g"));
    }

    // Digitando usuário:senha, sem o "@" ainda: o aviso não repete a senha
    #[test]
    fn aviso_da_porta_nao_repete_a_senha() {
        for url in [
            "rtsp://admin:QApw1",
            "rtsp://admin:QApw1:x",
            "rtsp://admin:QApw1:12",
        ] {
            let erro = ler(url).unwrap_err();
            assert!(!erro.contains("QApw1"), "{erro}");
        }
    }

    // Senha com barra crua: recusada sem mostrar pedaço nenhum dela
    #[test]
    fn senha_com_barra_nao_vaza() {
        for url in [
            "rtsp://admin:abc@localhost/SEGREDO@127.0.0.1:554/x",
            "rtsp://admin:abc/SEGREDO@127.0.0.1/x",
        ] {
            let erro = ler(url).unwrap_err();
            assert!(erro.contains("%2F"), "{erro}");
            assert!(!erro.contains("abc") && !erro.contains("SEGREDO"), "{erro}");
        }
        let certo = ler("rtsp://admin:abc%2FS%40x@127.0.0.1/x?a=b@c").unwrap();
        assert_eq!(certo.senha, "abc/S@x");
    }
}
// #endregion
