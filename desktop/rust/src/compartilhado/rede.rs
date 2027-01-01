//! Validação de endereços de rede digitados pelo usuário, usada antes de qualquer conexão
//! ou programa externo (a defesa contra a injeção de opções do app antigo).

// #region Validação
// Host: nome, IPv4 ou IPv6 (com ou sem colchetes); nunca começa com "-"
pub fn host_valido(host: &str) -> bool {
    if host.is_empty() || host.starts_with('-') || host.len() > 253 {
        return false;
    }
    let sem_colchetes = host
        .strip_prefix('[')
        .and_then(|h| h.strip_suffix(']'))
        .unwrap_or(host);
    if sem_colchetes.contains(':') {
        return sem_colchetes.parse::<std::net::Ipv6Addr>().is_ok();
    }
    host.chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
}

// O host validado em ASCII: nome com acento (ação.com.br) vira punycode (xn--ao-...), que é
// o que o DNS entende
pub fn host_ascii(host: &str) -> Result<String, String> {
    let ascii = if host.is_ascii() {
        host.to_string()
    } else {
        idna::domain_to_ascii(host).map_err(|_| "nome internacional inválido".to_string())?
    };
    if host_valido(&ascii) {
        Ok(ascii)
    } else {
        Err("host inválido".into())
    }
}

// "host:porta", com o IPv6 entre colchetes ([::1]:443) para não confundir com a porta
pub fn host_porta(host: &str, porta: u16) -> String {
    if host.contains(':') {
        format!("[{host}]:{porta}")
    } else {
        format!("{host}:{porta}")
    }
}

// Limpa e valida o host digitado (aceita colar uma URL: fica só o host)
pub fn ler_host(texto: &str) -> Result<String, String> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Err("Informe o host (nome, IP ou URL).".into());
    }
    let sem_esquema = texto.split_once("://").map_or(texto, |(_, resto)| resto);
    let autoridade = sem_esquema
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default();
    let servidor = autoridade.rsplit_once('@').map_or(autoridade, |(_, s)| s);
    let host = if servidor.starts_with('[') || servidor.matches(':').count() > 1 {
        servidor
            .split("]:")
            .next()
            .unwrap_or(servidor)
            .trim_start_matches('[')
            .trim_end_matches(']')
    } else {
        servidor.split(':').next().unwrap_or(servidor)
    };
    host_ascii(host).map_err(|_| {
        format!(
            "Host inválido: \"{}\"",
            crate::compartilhado::texto::valor(texto.trim())
        )
    })
}
// #endregion

// A porta que o texto já diz: a explícita (host:8080, [::1]:443) ou a padrão do esquema
// (http 80, https 443, rtsp 554, ws 80, wss 443); None sem nenhuma das duas
pub fn porta_do_host(texto: &str) -> Option<u16> {
    let texto = texto.trim();
    let (esquema, resto) = texto.split_once("://").unwrap_or(("", texto));
    let autoridade = resto.split(['/', '?', '#']).next().unwrap_or_default();
    let servidor = autoridade.rsplit_once('@').map_or(autoridade, |(_, s)| s);
    let explicita = if servidor.starts_with('[') {
        servidor.split_once("]:").map(|(_, p)| p)
    } else if servidor.matches(':').count() == 1 {
        servidor.split_once(':').map(|(_, p)| p)
    } else {
        None
    };
    if let Some(p) = explicita
        .and_then(|p| p.parse::<u16>().ok())
        .filter(|p| *p > 0)
    {
        return Some(p);
    }
    match esquema.to_ascii_lowercase().as_str() {
        "http" | "ws" => Some(80),
        "https" | "wss" => Some(443),
        "rtsp" => Some(554),
        _ => None,
    }
}

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // A porta vem da URL: explícita, ou a padrão do esquema
    #[test]
    fn porta_da_url() {
        assert_eq!(
            super::porta_do_host("http://127.0.0.1:47380/x"),
            Some(47380)
        );
        assert_eq!(super::porta_do_host("https://exemplo.com/a"), Some(443));
        assert_eq!(super::porta_do_host("rtsp://[::1]:8554/cam"), Some(8554));
        assert_eq!(super::porta_do_host("192.168.1.1"), None);
    }

    #[test]
    fn valida_hosts() {
        assert!(host_valido("example.com"));
        assert!(host_valido("192.168.0.1"));
        assert!(host_valido("[::1]"));
        assert!(!host_valido("-c 100 x"));
        assert!(!host_valido("a b"));
        assert!(!host_valido(""));
    }

    #[test]
    fn le_host_de_url_colada() {
        assert_eq!(
            ler_host(" https://user@site.com:8080/x?y ").unwrap(),
            "site.com"
        );
        assert_eq!(ler_host("[2001:db8::1]:80").unwrap(), "2001:db8::1");
        assert!(ler_host("-f").is_err());
    }
}

// A mensagem de erro de rede (do sistema ou do ureq, em inglês) em português, sem o
// "(os error 111)"
pub fn erro_pt(erro: &str) -> String {
    const TRADUCOES: &[(&str, &str)] = &[
        // No Windows a mensagem vem no idioma do sistema: vale o código
        ("os error 10061)", "conexão recusada"),
        ("os error 10060)", "sem resposta a tempo"),
        ("os error 10051)", "rede inalcançável"),
        ("os error 10065)", "destino inalcançável"),
        ("os error 10053)", "a conexão caiu"),
        ("os error 10054)", "a conexão caiu"),
        ("os error 11001)", "nome não encontrado"),
        ("connection refused", "conexão recusada"),
        ("connection failed", "não conectou"),
        ("timed out", "sem resposta a tempo"),
        ("resource temporarily unavailable", "sem resposta a tempo"),
        ("would block", "sem resposta a tempo"),
        ("no route to host", "destino inalcançável"),
        ("network is unreachable", "rede inalcançável"),
        ("host is unreachable", "destino inalcançável"),
        ("connection reset", "a conexão caiu"),
        (
            "unexpected eof",
            "o servidor fechou a conexão sem terminar a resposta",
        ),
        ("broken pipe", "a conexão caiu"),
        ("failed to lookup address", "nome não encontrado"),
        ("name or service not known", "nome não encontrado"),
        ("dns failed", "nome não encontrado"),
        ("permission denied", "sem permissão"),
        ("too many redirects", "redirecionamentos demais"),
        ("bad status", "resposta inválida"),
        ("io error", "falha de rede"),
    ];
    let minusculo = erro.to_ascii_lowercase();
    TRADUCOES
        .iter()
        .find(|(ingles, _)| minusculo.contains(ingles))
        .map_or_else(
            || erro.split(" (os error").next().unwrap_or(erro).to_string(),
            |(_, pt)| pt.to_string(),
        )
}
// #endregion
