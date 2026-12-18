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
    if host_valido(host) {
        Ok(host.to_string())
    } else {
        Err(format!("Host inválido: {texto}"))
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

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
// #endregion
