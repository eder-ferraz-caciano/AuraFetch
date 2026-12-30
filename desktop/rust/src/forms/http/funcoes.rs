//! Funções sem tela do HTTP (auth, contagens e linhas de texto).

#[allow(unused_imports)]
use super::*;

// #region Auxiliares sem tela
// O app foi aberto para QA automatizado (o mesmo token que liga o MCP)
pub(super) fn modo_qa() -> bool {
    cfg!(feature = "qa") && std::env::var("AURAFETCH_QA_TOKEN").is_ok_and(|t| !t.trim().is_empty())
}

// Mostra os campos e rótulos do tipo de auth nos controles dados
pub(super) fn mostrar_auth_em(ui: &mut Ui, c: ControlesAuth, a: &Auth, dica: &str) {
    let texto = |o: &Option<String>| o.clone().unwrap_or_default();
    let (um, dois, valor1, valor2) = match a.tipo.as_str() {
        "bearer" => (Some("Token"), None, texto(&a.token), String::new()),
        "basic" => (
            Some("Usuário"),
            Some("Senha"),
            texto(&a.username),
            texto(&a.password),
        ),
        "apikey" => (
            Some("Nome da chave"),
            Some("Valor"),
            texto(&a.api_key_key),
            texto(&a.api_key_value),
        ),
        "oauth2" => (
            Some("Access token"),
            None,
            a.oauth2_config
                .as_ref()
                .map(|o| o.access_token.clone())
                .unwrap_or_default(),
            String::new(),
        ),
        _ => (None, None, String::new(), String::new()),
    };
    let _ = c.tipo;
    c.painel1.set_visible(ui, um.is_some());
    c.painel2.set_visible(ui, dois.is_some());
    c.rotulo1.set_text(ui, um.unwrap_or(""));
    c.rotulo2.set_text(ui, dois.unwrap_or(""));
    c.campo1.set_text(ui, valor1);
    // Token é segredo: fica mascarado como a senha
    c.campo1.set_password(ui, matches!(a.tipo.as_str(), "bearer" | "oauth2"));
    c.campo2.set_text(ui, valor2);
    c.onde.set_visible(ui, a.tipo == "apikey");
    c.onde.set_item_index(
        ui,
        if a.api_key_in.as_deref() == Some("query") {
            1
        } else {
            0
        },
    );
    c.dica.set_text(ui, dica);
}

// Grava o campo 1 ou 2 da auth no lugar certo do tipo; diz se mudou
pub(super) fn campo_auth(auth: &mut Auth, campo: u8, valor: &str) -> bool {
    let novo = Some(valor.to_string());
    match (auth.tipo.as_str(), campo) {
        ("bearer", 1) => troca(&mut auth.token, novo),
        ("basic", 1) => troca(&mut auth.username, novo),
        ("basic", 2) => troca(&mut auth.password, novo),
        ("apikey", 1) => troca(&mut auth.api_key_key, novo),
        ("apikey", 2) => troca(&mut auth.api_key_value, novo),
        ("oauth2", 1) => {
            let config = auth.oauth2_config.get_or_insert_with(OAuth2::default);
            troca(&mut config.access_token, valor.to_string())
        }
        _ => false,
    }
}

// O tipo de auth do índice do combo
pub(super) fn tipo_auth(indice: i64) -> &'static str {
    usize::try_from(indice)
        .ok()
        .and_then(|i| AUTH.get(i))
        .copied()
        .unwrap_or("inherit")
}

// Troca o valor se for diferente; diz se trocou
pub(super) fn troca<T: PartialEq>(campo: &mut T, novo: T) -> bool {
    if *campo == novo {
        return false;
    }
    *campo = novo;
    true
}

// A primeira requisição da coleção (em profundidade)
pub(super) fn primeira_requisicao(nos: &[No]) -> Option<String> {
    nos.iter().find_map(|n| {
        if n.tipo == "request" {
            Some(n.id.clone())
        } else {
            n.children.as_deref().and_then(primeira_requisicao)
        }
    })
}

// Quantas requisições há dentro do nó
pub(super) fn contar_requisicoes(no: &No) -> usize {
    usize::from(no.tipo == "request")
        + no.children
            .iter()
            .flatten()
            .map(contar_requisicoes)
            .sum::<usize>()
}

// O nome do ambiente (vazio aparece como "(sem nome)")
pub(super) fn nome_ambiente(a: &Ambiente) -> String {
    if a.name.trim().is_empty() {
        "(sem nome)".into()
    } else {
        a.name.clone()
    }
}

// Uma linha da conversa do WebSocket: "→ 10:09:24  texto"
// Quantas requisições há dentro do nó (pastas incluídas)
pub(super) fn contar(no: &No) -> usize {
    usize::from(no.tipo == "request")
        + no.children
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .map(contar)
            .sum::<usize>()
}

pub(super) fn linha_ws(m: &modelo::MensagemWs) -> String {
    let hora = chrono::DateTime::from_timestamp_millis(m.timestamp)
        .map(|d| {
            d.with_timezone(&chrono::Local)
                .format("%H:%M:%S")
                .to_string()
        })
        .unwrap_or_default();
    let seta = match m.tipo.as_str() {
        "sent" => "→",
        "received" => "←",
        "error" => "✖",
        _ => "•",
    };
    format!("{seta} {hora}  {}", m.text)
}

// Uma linha do histórico: "201  POST  Criar — 18/12 10:09"
pub(super) fn linha_historico(h: &Historico) -> String {
    let quando = chrono::DateTime::parse_from_rfc3339(&h.timestamp)
        .map(|d| {
            d.with_timezone(&chrono::Local)
                .format("%d/%m %H:%M")
                .to_string()
        })
        .unwrap_or_default();
    let status = if h.status == 0 {
        "erro".to_string()
    } else {
        h.status.to_string()
    };
    format!(
        "{status}  {}  {} — {quando}",
        h.method,
        if h.request_name.is_empty() {
            &h.url
        } else {
            &h.request_name
        }
    )
}

// O nome do tipo de auth para mostrar
pub(super) fn nome_auth(tipo: &str) -> &'static str {
    match tipo {
        "bearer" => "Bearer token",
        "basic" => "Basic",
        "apikey" => "API Key",
        "oauth2" => "OAuth 2",
        _ => "nenhuma",
    }
}
// #endregion
