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
            self.host, self.porta, self.caminho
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
        Some(p) => p.parse::<u16>().map_err(|_| {
            format!(
                "Porta inválida: \"{}\" (use de 1 a 65535).",
                crate::compartilhado::texto::valor(p)
            )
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
