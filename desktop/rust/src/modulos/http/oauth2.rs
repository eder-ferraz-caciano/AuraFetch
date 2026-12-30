//! OAuth 2 "client credentials": pede o token ao servidor de autorização e devolve o
//! `access_token`. Manda as credenciais no header Basic (o padrão do Postman); se o servidor
//! recusar (400/401), tenta de novo com elas no corpo (client_secret_post).

use std::time::Duration;

use base64::Engine;

use super::envio;
use super::modelo::OAuth2;
use super::montagem::{Pedido, codificar_form};

// #region Tipos
/// O token recebido.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub access_token: String,
    /// Segundos de validade, se o servidor disse.
    pub expira_em: Option<u64>,
    pub tipo: String,
}
// #endregion

// #region Pedido do token
// Pede o token; `v` aplica as variáveis {{x}} nos campos
pub fn obter_token(
    config: &OAuth2,
    v: &dyn Fn(&str) -> String,
    prazo: Duration,
) -> Result<Token, String> {
    let url = v(config.access_token_url.trim());
    if url.is_empty() {
        return Err("Preencha a URL do token (Access Token URL).".into());
    }
    let (id, segredo, escopo) = (
        v(config.client_id.trim()),
        v(config.client_secret.trim()),
        v(config.scope.trim()),
    );
    if id.is_empty() {
        return Err("Preencha o Client ID.".into());
    }
    let mut campos = vec![("grant_type", "client_credentials".to_string())];
    if !escopo.is_empty() {
        campos.push(("scope", escopo));
    }
    let corpo = |extra: &[(&str, String)]| {
        campos
            .iter()
            .chain(extra)
            .map(|(k, x)| format!("{}={}", codificar_form(k), codificar_form(x)))
            .collect::<Vec<_>>()
            .join("&")
            .into_bytes()
    };
    let base = vec![
        (
            "Content-Type".to_string(),
            "application/x-www-form-urlencoded".to_string(),
        ),
        ("Accept".to_string(), "application/json".to_string()),
    ];
    let basic = format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode(format!(
            "{}:{}",
            codificar_form(&id),
            codificar_form(&segredo)
        ))
    );
    let mut com_basic = base.clone();
    com_basic.push(("Authorization".into(), basic));
    let pedido = |headers: Vec<(String, String)>, corpo: Vec<u8>| Pedido {
        metodo: "POST".into(),
        url: url.clone(),
        headers,
        corpo,
        sem_valor: Vec::new(),
        opcoes: Default::default(),
        cookies: None,
    };
    let mut resposta = envio::enviar(&pedido(com_basic, corpo(&[])), prazo)?;
    if matches!(resposta.status, 400 | 401) {
        let no_corpo = corpo(&[
            ("client_id", id.clone()),
            ("client_secret", segredo.clone()),
        ]);
        resposta = envio::enviar(&pedido(base, no_corpo), prazo)?;
    }
    ler_token(resposta.status, &resposta.corpo)
}

// Lê a resposta do servidor de autorização (o erro OAuth vira mensagem)
pub fn ler_token(status: u16, corpo: &[u8]) -> Result<Token, String> {
    let json: serde_json::Value = serde_json::from_slice(corpo).map_err(|_| {
        format!("O servidor do token respondeu {status} sem JSON (confira a URL do token).")
    })?;
    if !(200..300).contains(&status) || json.get("error").is_some() {
        let erro = json.get("error").and_then(|e| e.as_str()).unwrap_or("");
        let detalhe = json
            .get("error_description")
            .and_then(|e| e.as_str())
            .unwrap_or("");
        let motivo = match erro {
            "invalid_client" => "Client ID ou Client Secret recusados",
            "invalid_scope" => "escopo recusado",
            "unauthorized_client" => "este cliente não pode usar client credentials",
            "unsupported_grant_type" => "o servidor não aceita client credentials",
            "" => "erro sem código",
            _ => erro,
        };
        let detalhe = if detalhe.is_empty() {
            String::new()
        } else {
            format!(" ({})", crate::compartilhado::texto::valor(detalhe))
        };
        return Err(format!(
            "O servidor do token recusou ({status}): {motivo}{detalhe}."
        ));
    }
    let token = json
        .get("access_token")
        .and_then(|t| t.as_str())
        .filter(|t| !t.is_empty())
        .ok_or("A resposta do token não tem access_token.")?;
    Ok(Token {
        access_token: token.to_string(),
        expira_em: json.get("expires_in").and_then(|e| {
            e.as_u64()
                .or_else(|| e.as_str().and_then(|s| s.parse().ok()))
        }),
        tipo: json
            .get("token_type")
            .and_then(|t| t.as_str())
            .unwrap_or("Bearer")
            .to_string(),
    })
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_token_e_erros() {
        let t = ler_token(200, br#"{"access_token":"abc","expires_in":"3600"}"#).unwrap();
        assert_eq!(t.access_token, "abc");
        assert_eq!(t.expira_em, Some(3600));
        assert_eq!(t.tipo, "Bearer");
        let e = ler_token(401, br#"{"error":"invalid_client"}"#).unwrap_err();
        assert!(e.contains("Client ID ou Client Secret recusados"), "{e}");
        assert!(ler_token(200, b"<html>").unwrap_err().contains("sem JSON"));
        assert!(ler_token(200, b"{}").unwrap_err().contains("access_token"));
    }
}
// #endregion
