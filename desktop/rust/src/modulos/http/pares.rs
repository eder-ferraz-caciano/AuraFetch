//! Os pares chave/valor editados como texto (o "bulk edit" do Postman): uma linha por par,
//! `#` ou `//` no começo desliga a linha. Query: `chave = valor`; path param: `:id = 7`;
//! headers: `Chave: valor`; form-data com arquivo: `campo = @/caminho/arquivo`.

use super::modelo::{ArquivoEscolhido, CampoForm, Par, Variavel, novo_id};

// #region Texto → pares
// Lê as linhas no separador dado (= ou :), reaproveitando os ids pela ordem
pub fn ler(texto: &str, separador: char, antigos: &[Par]) -> Vec<Par> {
    linhas(texto, separador)
        .into_iter()
        .enumerate()
        .map(|(i, (chave, valor, ligado))| Par {
            id: antigos.get(i).map_or_else(novo_id, |p| p.id.clone()),
            key: chave,
            value: valor,
            enabled: ligado,
        })
        .collect()
}

// Separa os params: linhas com ":" no começo são de caminho, as outras de query
pub fn ler_params(texto: &str, query: &[Par], caminho: &[Par]) -> (Vec<Par>, Vec<Par>) {
    let (mut q, mut c): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    for linha in texto.lines() {
        let sem = desligada(linha).map_or(linha.trim(), |l| l.trim());
        if sem.starts_with(':') {
            c.push(linha.replacen(':', "", 1));
        } else {
            q.push(linha.to_string());
        }
    }
    (
        ler(&q.join("\n"), '=', query),
        ler(&c.join("\n"), '=', caminho),
    )
}

// Campos de formulário: "@" no começo do valor é um arquivo
pub fn ler_form(texto: &str, antigos: &[CampoForm]) -> Vec<CampoForm> {
    linhas(texto, '=')
        .into_iter()
        .enumerate()
        .map(|(i, (chave, valor, ligado))| {
            let id = antigos.get(i).map_or_else(novo_id, |c| c.id.clone());
            match valor.strip_prefix('@') {
                Some(caminho) if !caminho.trim().is_empty() => {
                    let caminho = caminho.trim().to_string();
                    let nome = caminho.rsplit('/').next().unwrap_or(&caminho).to_string();
                    CampoForm {
                        id,
                        key: chave,
                        value: String::new(),
                        tipo: "file".into(),
                        enabled: ligado,
                        file_info: Some(ArquivoEscolhido {
                            name: nome,
                            path: caminho,
                        }),
                    }
                }
                _ => CampoForm {
                    id,
                    key: chave,
                    value: valor,
                    tipo: "text".into(),
                    enabled: ligado,
                    file_info: None,
                },
            }
        })
        .collect()
}
// #endregion

// #region Pares → texto
// Escreve os pares, um por linha
pub fn escrever(pares: &[Par], separador: &str) -> String {
    pares
        .iter()
        .map(|p| linha(&p.key, &p.value, separador, p.enabled, ""))
        .collect::<Vec<_>>()
        .join("\n")
}

// Escreve query e path params juntos (os de caminho com ":")
pub fn escrever_params(query: &[Par], caminho: &[Par]) -> String {
    let mut saida: Vec<String> = query
        .iter()
        .map(|p| linha(&p.key, &p.value, " = ", p.enabled, ""))
        .collect();
    saida.extend(
        caminho
            .iter()
            .map(|p| linha(&p.key, &p.value, " = ", p.enabled, ":")),
    );
    saida.join("\n")
}

// Escreve os campos de formulário (arquivo como @caminho)
pub fn escrever_form(campos: &[CampoForm]) -> String {
    campos
        .iter()
        .map(|c| {
            let valor = match (&c.tipo[..], &c.file_info) {
                ("file", Some(a)) => format!("@{}", a.path),
                _ => c.value.clone(),
            };
            linha(&c.key, &valor, " = ", c.enabled, "")
        })
        .collect::<Vec<_>>()
        .join("\n")
}
// #endregion

// #region Variáveis
// Lê variáveis "chave = valor" (linhas com # ficam de fora; "!chave" é secreta),
// reaproveitando os ids pela chave
pub fn ler_variaveis(texto: &str, antigas: &[Variavel]) -> Vec<Variavel> {
    linhas(texto, '=')
        .into_iter()
        .filter(|(chave, _, ligada)| *ligada && !chave.trim_start_matches('!').is_empty())
        .map(|(chave, valor, _)| {
            let (chave, secret) = match chave.strip_prefix('!') {
                Some(c) => (c.trim().to_string(), true),
                None => (chave, false),
            };
            Variavel {
                id: antigas
                    .iter()
                    .find(|v| v.key == chave)
                    .map_or_else(novo_id, |v| v.id.clone()),
                key: chave,
                value: valor,
                secret,
            }
        })
        .collect()
}

// Escreve as variáveis, uma por linha
pub fn escrever_variaveis(variaveis: &[Variavel]) -> String {
    variaveis
        .iter()
        .map(|v| {
            let chave = if v.secret {
                format!("!{}", v.key)
            } else {
                v.key.clone()
            };
            linha(&chave, &v.value, " = ", true, "")
        })
        .collect::<Vec<_>>()
        .join("\n")
}
// #endregion

// #region Auxiliares
// As linhas não vazias como (chave, valor, ligada)
fn linhas(texto: &str, separador: char) -> Vec<(String, String, bool)> {
    texto
        .lines()
        .filter_map(|bruta| {
            let (resto, ligada) = match desligada(bruta) {
                Some(r) => (r, false),
                None => (bruta, true),
            };
            let resto = resto.trim();
            if resto.is_empty() {
                return None;
            }
            let (chave, valor) = resto.split_once(separador).unwrap_or((resto, ""));
            Some((chave.trim().to_string(), valor.trim().to_string(), ligada))
        })
        .collect()
}

// O resto da linha quando ela começa com # ou //
fn desligada(linha: &str) -> Option<&str> {
    let t = linha.trim_start();
    t.strip_prefix("//").or_else(|| t.strip_prefix('#'))
}

// Uma linha "chave sep valor", com # quando desligada
fn linha(chave: &str, valor: &str, separador: &str, ligada: bool, prefixo: &str) -> String {
    let marca = if ligada { "" } else { "# " };
    if valor.is_empty() {
        format!("{marca}{prefixo}{chave}")
    } else {
        format!("{marca}{prefixo}{chave}{separador}{valor}")
    }
}
// #endregion

// #region Testes
// #region Path params da URL
// Os nomes de path param na URL (:id ou {id}, não {{var}}), só no caminho (a porta não conta)
pub fn path_params_da_url(url: &str) -> Vec<String> {
    let depois_do_host = match url.find("://") {
        Some(i) => url[i + 3..].find('/').map_or("", |j| &url[i + 3 + j..]),
        None => url,
    };
    let caminho = depois_do_host.split(['?', '#']).next().unwrap_or("");
    let mut nomes: Vec<String> = Vec::new();
    for trecho in caminho.split('/') {
        let nome = if let Some(n) = trecho.strip_prefix(':') {
            n
        } else if trecho.starts_with('{') && !trecho.starts_with("{{") && trecho.ends_with('}') {
            &trecho[1..trecho.len() - 1]
        } else {
            continue;
        };
        let valido = nome.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_')
            && nome.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-');
        if valido && !nomes.iter().any(|n| n == nome) {
            nomes.push(nome.to_string());
        }
    }
    nomes
}

// Acrescenta os path params novos da URL (vazios), sem mexer nos que já existem; diz se mudou
pub fn incluir_path_params(url: &str, params: &mut Vec<Par>) -> bool {
    let mut mudou = false;
    for nome in path_params_da_url(url) {
        if !params.iter().any(|p| p.key == nome) {
            params.push(Par {
                id: super::modelo::novo_id(),
                key: nome,
                value: String::new(),
                enabled: true,
            });
            mudou = true;
        }
    }
    mudou
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ida_e_volta() {
        let texto = "Accept: application/json\n# X-Off: 1\nAuthorization: Bearer a:b";
        let pares = ler(texto, ':', &[]);
        assert_eq!(pares.len(), 3);
        assert!(!pares[1].enabled);
        assert_eq!(pares[2].value, "Bearer a:b");
        assert_eq!(escrever(&pares, ": "), texto);
        let ids: Vec<String> = pares.iter().map(|p| p.id.clone()).collect();
        let de_novo = ler("Accept: x", ':', &pares);
        assert_eq!(de_novo[0].id, ids[0]);
    }

    #[test]
    fn params_e_form() {
        let (q, c) = ler_params("q = a b\n:id = 7\n// :off = 1", &[], &[]);
        assert_eq!((q.len(), c.len()), (1, 2));
        assert_eq!((c[0].key.as_str(), c[0].value.as_str()), ("id", "7"));
        assert!(!c[1].enabled);
        assert_eq!(escrever_params(&q, &c), "q = a b\n:id = 7\n# :off = 1");
        let f = ler_form("nome = Eder\nfoto = @/tmp/a b.png", &[]);
        assert_eq!(f[1].tipo, "file");
        assert_eq!(f[1].file_info.as_ref().unwrap().name, "a b.png");
        assert_eq!(escrever_form(&f), "nome = Eder\nfoto = @/tmp/a b.png");
        let v = ler_variaveis("base_url = http://x\n# fora = 1\ntoken = a=b", &[]);
        assert_eq!(v.len(), 2);
        assert_eq!(v[1].value, "a=b");
        assert_eq!(escrever_variaveis(&v), "base_url = http://x\ntoken = a=b");
    }

    // "!chave = valor" é secreta, e escrever devolve o "!"
    #[test]
    fn variavel_secreta_no_editor() {
        let v = ler_variaveis("base = http://h\n!token = abc\n! = x", &[]);
        assert_eq!(v.len(), 2);
        assert!(!v[0].secret && v[1].secret);
        assert_eq!((v[1].key.as_str(), v[1].value.as_str()), ("token", "abc"));
        assert_eq!(escrever_variaveis(&v), "base = http://h\n!token = abc");
    }
}
// #endregion

#[cfg(test)]
mod testes_path {
    use super::*;

    // :id e {id} no caminho viram params; porta, {{var}} e query não
    #[test]
    fn path_params_detectados() {
        assert_eq!(
            path_params_da_url("http://h:8080/users/:id/posts/{post_id}?x=:nao#:nem"),
            ["id", "post_id"]
        );
        assert!(path_params_da_url("{{base_url}}/a/{{x}}").is_empty());
        let mut p = vec![];
        assert!(incluir_path_params("{{base}}/u/:id", &mut p));
        p[0].value = "7".into();
        assert!(!incluir_path_params("{{base}}/u/:id", &mut p));
        assert_eq!(p[0].value, "7");
    }
}

