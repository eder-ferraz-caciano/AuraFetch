//! Cookies do workspace (como um navegador): o `Set-Cookie` das respostas fica guardado e
//! volta no header `Cookie` das requisições seguintes ao mesmo site (domínio, caminho,
//! Secure e validade, pela RFC 6265, sem a lista de sufixos públicos).

use serde::{Deserialize, Serialize};

// #region Tipos
/// Um cookie guardado.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Cookie {
    pub nome: String,
    pub valor: String,
    /// O domínio, sem ponto no começo e em minúsculas.
    pub dominio: String,
    /// Sem `Domain=`: só o host exato recebe.
    pub host_only: bool,
    pub caminho: String,
    /// Validade em segundos Unix; `None` é cookie de sessão (até fechar o app).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expira: Option<i64>,
    pub seguro: bool,
    pub http_only: bool,
}

/// O pote de cookies de um workspace.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pote {
    pub cookies: Vec<Cookie>,
}

/// Mais cookies guardados por workspace (os mais antigos saem).
pub const LIMITE: usize = 300;
// #endregion

// #region Pote
impl Pote {
    // Guarda os Set-Cookie de uma resposta de `url` (no momento `agora`)
    pub fn guardar(&mut self, url: &str, set_cookies: &[String], agora: i64) {
        let Ok(u) = url::Url::parse(url) else {
            return;
        };
        let Some(host) = u.host_str().map(str::to_ascii_lowercase) else {
            return;
        };
        for linha in set_cookies {
            let Some(c) = ler(linha, &host, u.path(), agora) else {
                continue;
            };
            self.cookies.retain(|x| {
                !(x.nome == c.nome && x.dominio == c.dominio && x.caminho == c.caminho)
            });
            // Expirado (Max-Age=0 ou data passada) só apaga
            if c.expira.is_none_or(|e| e > agora) {
                self.cookies.push(c);
            }
        }
        if self.cookies.len() > LIMITE {
            let sobra = self.cookies.len() - LIMITE;
            self.cookies.drain(..sobra);
        }
    }

    // O valor do header Cookie para `url` (None: nenhum cookie vale)
    pub fn cabecalho(&self, url: &str, agora: i64) -> Option<String> {
        let u = url::Url::parse(url).ok()?;
        let host = u.host_str()?.to_ascii_lowercase();
        let https = u.scheme() == "https";
        let local = host == "localhost" || host == "127.0.0.1" || host == "[::1]";
        let mut validos: Vec<&Cookie> = self
            .cookies
            .iter()
            .filter(|c| c.expira.is_none_or(|e| e > agora))
            .filter(|c| !c.seguro || https || local)
            .filter(|c| {
                if c.host_only {
                    host == c.dominio
                } else {
                    host == c.dominio || host.ends_with(&format!(".{}", c.dominio))
                }
            })
            .filter(|c| caminho_casa(u.path(), &c.caminho))
            .collect();
        if validos.is_empty() {
            return None;
        }
        // Caminho mais longo primeiro (RFC 6265 §5.4)
        validos.sort_by_key(|c| std::cmp::Reverse(c.caminho.len()));
        Some(
            validos
                .iter()
                .map(|c| format!("{}={}", c.nome, c.valor))
                .collect::<Vec<_>>()
                .join("; "),
        )
    }

    // Tira os expirados e os de sessão (ao abrir o app)
    pub fn limpar_sessao(&mut self, agora: i64) {
        self.cookies.retain(|c| c.expira.is_some_and(|e| e > agora));
    }
}

// Agora em segundos Unix
pub fn agora() -> i64 {
    chrono::Utc::now().timestamp()
}

// Um cookie por linha, para a tela: "dominio  caminho  nome=valor  (validade)"
pub fn listar(pote: &Pote) -> String {
    if pote.cookies.is_empty() {
        return String::new();
    }
    pote.cookies
        .iter()
        .map(|c| {
            let validade = match c.expira {
                Some(e) => chrono::DateTime::from_timestamp(e, 0)
                    .map(|d| {
                        d.with_timezone(&chrono::Local)
                            .format("até %d/%m/%Y %H:%M")
                            .to_string()
                    })
                    .unwrap_or_default(),
                None => "sessão".into(),
            };
            let marcas = [(c.seguro, " Secure"), (c.http_only, " HttpOnly")]
                .iter()
                .filter(|(m, _)| *m)
                .map(|(_, t)| *t)
                .collect::<String>();
            format!(
                "{}  {}  {}={}  ({validade}{marcas})",
                c.dominio,
                c.caminho,
                c.nome,
                crate::compartilhado::texto::encurtar(&c.valor, 60)
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}
// #endregion

// #region Leitura
// Lê uma linha de Set-Cookie vinda de `host`/`caminho_req`; recusa domínio de outro site
fn ler(linha: &str, host: &str, caminho_req: &str, agora: i64) -> Option<Cookie> {
    let mut partes = linha.split(';');
    let (nome, valor) = partes.next()?.split_once('=')?;
    let nome = nome.trim();
    if nome.is_empty() || nome.chars().any(|c| c.is_control() || c == ' ') {
        return None;
    }
    let mut c = Cookie {
        nome: nome.to_string(),
        valor: valor.trim().trim_matches('"').to_string(),
        dominio: host.to_string(),
        host_only: true,
        caminho: caminho_padrao(caminho_req),
        ..Cookie::default()
    };
    let mut max_age = None;
    for atributo in partes {
        let (k, v) = atributo.split_once('=').unwrap_or((atributo, ""));
        let (k, v) = (k.trim().to_ascii_lowercase(), v.trim());
        match k.as_str() {
            "domain" if !v.is_empty() => {
                let d = v.trim_start_matches('.').to_ascii_lowercase();
                // Só o próprio host ou um domínio pai dele
                if host != d && !host.ends_with(&format!(".{d}")) {
                    return None;
                }
                c.dominio = d;
                c.host_only = false;
            }
            "path" if v.starts_with('/') => c.caminho = v.to_string(),
            "secure" => c.seguro = true,
            "httponly" => c.http_only = true,
            "max-age" => max_age = v.parse::<i64>().ok(),
            "expires" => {
                if let Ok(d) = chrono::DateTime::parse_from_rfc2822(&v.replace('-', " ")) {
                    c.expira.get_or_insert(d.timestamp());
                }
            }
            _ => {}
        }
    }
    // Max-Age vence Expires
    if let Some(s) = max_age {
        c.expira = Some(if s <= 0 { agora - 1 } else { agora + s });
    }
    Some(c)
}

// O caminho padrão: o diretório do caminho pedido ("/api/login" → "/api")
fn caminho_padrao(caminho: &str) -> String {
    match caminho.rfind('/') {
        Some(0) | None => "/".into(),
        Some(i) => caminho[..i].to_string(),
    }
}

// O caminho do pedido está sob o do cookie
fn caminho_casa(pedido: &str, cookie: &str) -> bool {
    pedido == cookie
        || (pedido.starts_with(cookie)
            && (cookie.ends_with('/') || pedido[cookie.len()..].starts_with('/')))
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    const T: i64 = 1_800_000_000;

    #[test]
    fn guarda_e_devolve_pelo_site() {
        let mut p = Pote::default();
        p.guardar(
            "http://127.0.0.1:8080/api/login",
            &["sessao=abc; Path=/; HttpOnly".into(), "tema=escuro".into()],
            T,
        );
        assert_eq!(
            p.cabecalho("http://127.0.0.1:8080/api/x", T).as_deref(),
            Some("tema=escuro; sessao=abc")
        );
        assert_eq!(
            p.cabecalho("http://127.0.0.1:8080/outro", T).as_deref(),
            Some("sessao=abc")
        );
        assert_eq!(p.cabecalho("http://exemplo.com/", T), None);
    }

    #[test]
    fn dominio_secure_e_validade() {
        let mut p = Pote::default();
        p.guardar(
            "https://api.exemplo.com/",
            &[
                "a=1; Domain=.exemplo.com; Secure".into(),
                "b=2; Max-Age=10".into(),
                "c=3; Domain=outro.com".into(),
            ],
            T,
        );
        assert_eq!(
            p.cabecalho("https://www.exemplo.com/", T).as_deref(),
            Some("a=1")
        );
        assert_eq!(p.cabecalho("http://www.exemplo.com/", T), None);
        assert_eq!(
            p.cabecalho("https://api.exemplo.com/", T + 20).as_deref(),
            Some("a=1")
        );
        // Max-Age=0 apaga
        p.guardar(
            "https://api.exemplo.com/",
            &["a=; Domain=exemplo.com; Max-Age=0".into()],
            T,
        );
        assert!(p.cookies.iter().all(|c| c.nome != "a"));
    }

    #[test]
    fn expires_e_sessao() {
        let mut p = Pote::default();
        p.guardar(
            "http://h/",
            &[
                "x=1; Expires=Wed, 21 Oct 2099 07:28:00 GMT".into(),
                "y=2".into(),
            ],
            T,
        );
        assert_eq!(p.cookies.len(), 2);
        p.limpar_sessao(T);
        assert_eq!(p.cookies.len(), 1);
        assert_eq!(p.cookies[0].nome, "x");
    }
}
// #endregion
