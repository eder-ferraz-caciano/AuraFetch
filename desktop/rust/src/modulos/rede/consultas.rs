//! Consultas por HTTPS: DNS pelo DoH da Cloudflare e o IP público pelo ipinfo.io (o antigo
//! usava o ip-api.com por https, que só funciona no plano pago).

use std::time::Duration;

use serde_json::Value;

use crate::compartilhado::rede::ler_host;

// #region Tipos
/// Os tipos de registro que a tela oferece.
pub const TIPOS_DNS: [&str; 7] = ["A", "AAAA", "CNAME", "MX", "TXT", "NS", "SOA"];

const PRAZO: Duration = Duration::from_secs(8);
// #endregion

// #region DNS
// Consulta um tipo de registro e devolve as respostas em texto
pub fn consultar_dns(texto: &str, tipo: &str) -> Result<String, String> {
    let dominio = ler_host(texto)?;
    if !TIPOS_DNS.contains(&tipo) {
        return Err(format!("Tipo de registro desconhecido: {tipo}"));
    }
    // Nome local (localhost, sem ponto, .local): o DNS público diria NXDOMAIN, o que confunde;
    // vale só o que o sistema resolve, e nada sai para a internet
    if nome_local(&dominio) {
        let locais = resolver_no_sistema(&dominio, tipo == "AAAA");
        return Ok(if locais.is_empty() {
            format!("{dominio} é um nome local e o sistema não o resolveu ({tipo}).\n")
        } else {
            format!(
                "{dominio} é um nome local (não existe no DNS público).\nResolvido pelo sistema (/etc/hosts, DNS local):\n  {}\n",
                locais.join("\n  ")
            )
        });
    }
    let json = buscar_json(
        ureq::get("https://cloudflare-dns.com/dns-query")
            .query("name", &dominio)
            .query("type", tipo)
            .set("Accept", "application/dns-json"),
    )?;
    let mut texto = formatar_dns(&dominio, tipo, &json);
    // O DoH não vê o /etc/hosts (localhost, nomes da rede local): mostra o que o sistema resolve
    if matches!(tipo, "A" | "AAAA") {
        let locais = resolver_no_sistema(&dominio, tipo == "AAAA");
        if !locais.is_empty() {
            texto.push_str(&format!(
                "\nResolvido pelo sistema (/etc/hosts, DNS local):\n  {}\n",
                locais.join("\n  ")
            ));
        }
    }
    Ok(texto)
}

// Nomes que só existem na máquina ou na rede local
fn nome_local(dominio: &str) -> bool {
    let d = dominio.trim_end_matches('.').to_ascii_lowercase();
    d == "localhost"
        || d.ends_with(".localhost")
        || d.ends_with(".local")
        || d.ends_with(".lan")
        || d.ends_with(".home.arpa")
        || (!d.contains('.') && d.parse::<std::net::IpAddr>().is_err())
}

// Os endereços IPv4 (ou IPv6) que o resolvedor do sistema dá para o nome
fn resolver_no_sistema(dominio: &str, ipv6: bool) -> Vec<String> {
    use std::net::ToSocketAddrs;
    let mut lista: Vec<String> = (dominio, 0)
        .to_socket_addrs()
        .map(|it| {
            it.filter(|a| a.is_ipv6() == ipv6)
                .map(|a| a.ip().to_string())
                .collect()
        })
        .unwrap_or_default();
    lista.dedup();
    lista
}

// O texto das respostas do DoH (ou o motivo de não ter)
fn formatar_dns(dominio: &str, tipo: &str, json: &Value) -> String {
    let status = json["Status"].as_i64().unwrap_or(-1);
    let mut texto = format!("{tipo} de {dominio}\n");
    let respostas = json["Answer"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    if status != 0 {
        let motivo = match status {
            2 => "falha no servidor (SERVFAIL)",
            3 => "o domínio não existe (NXDOMAIN)",
            5 => "consulta recusada (REFUSED)",
            _ => "erro na consulta",
        };
        texto.push_str(&format!("  {motivo}\n"));
    } else if respostas.is_empty() {
        texto.push_str("  (nenhum registro desse tipo)\n");
    }
    for resposta in respostas {
        let ttl = resposta["TTL"].as_i64().unwrap_or_default();
        texto.push_str(&format!(
            "  {}  (TTL {ttl}s)\n",
            resposta["data"].as_str().unwrap_or_default()
        ));
    }
    texto
}
// #endregion

// #region IP público
// O IP público desta máquina, com a localização e o provedor
pub fn ip_publico() -> Result<String, String> {
    let json = buscar_json(ureq::get("https://ipinfo.io/json"))?;
    Ok(formatar_ip(&json))
}

// O texto do IP público
fn formatar_ip(json: &Value) -> String {
    let campo = |nome: &str| json[nome].as_str().unwrap_or("—").to_string();
    format!(
        "IP público: {}\nCidade: {}\nRegião: {}\nPaís: {}\nProvedor: {}\nFuso: {}\nCoordenadas: {}\n",
        campo("ip"),
        campo("city"),
        campo("region"),
        campo("country"),
        campo("org"),
        campo("timezone"),
        campo("loc")
    )
}
// #endregion

// #region Auxiliares
// Faz o pedido com prazo e lê o JSON
fn buscar_json(pedido: ureq::Request) -> Result<Value, String> {
    pedido
        .timeout(PRAZO)
        .call()
        .map_err(|e| format!("A consulta falhou: {e}"))?
        .into_json::<Value>()
        .map_err(|e| format!("Resposta inválida: {e}"))
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn formata_dns_e_ip() {
        let json: Value =
            serde_json::from_str(r#"{"Status":0,"Answer":[{"data":"1.2.3.4","TTL":60}]}"#).unwrap();
        assert_eq!(
            formatar_dns("x.com", "A", &json),
            "A de x.com\n  1.2.3.4  (TTL 60s)\n"
        );
        let nx: Value = serde_json::from_str(r#"{"Status":3}"#).unwrap();
        assert!(formatar_dns("x.com", "A", &nx).contains("NXDOMAIN"));
        let ip: Value = serde_json::from_str(r#"{"ip":"8.8.8.8","city":"X"}"#).unwrap();
        assert!(formatar_ip(&ip).starts_with("IP público: 8.8.8.8\nCidade: X\n"));
    }

    #[test]
    fn recusa_tipo_estranho() {
        assert!(consultar_dns("x.com", "ANY; rm").is_err());
        let local = consultar_dns("localhost", "A").unwrap();
        assert!(local.contains("nome local") && !local.contains("NXDOMAIN"));
    }
}
// #endregion
