//! O tipo do `sender` de cada handler bate com a classe do componente no form. Um handler que
//! declara `Memo` para um `CodeEditor` compila, mas o evento não chega (o bug do Diff no QA).

use std::path::Path;

// #region Teste
// Cada on_* dos forms tem o sender com a classe do componente que o dispara
#[test]
fn senders_batem_com_os_componentes() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut erros = Vec::new();
    for form in arquivos(&raiz.join("forms")) {
        let json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&form).unwrap()).unwrap();
        let relativo = form
            .strip_prefix(raiz.join("forms"))
            .unwrap()
            .with_extension("rs");
        let Ok(codigo) = std::fs::read_to_string(raiz.join("rust/src/forms").join(&relativo))
        else {
            continue;
        };
        let mut eventos = Vec::new();
        coletar(&json["root"], &mut eventos);
        for (classe, handler) in eventos {
            let Some(inicio) = codigo.find(&format!("pub fn {handler}(")) else {
                continue;
            };
            let assinatura = &codigo[inicio
                ..codigo[inicio..]
                    .find('{')
                    .map_or(codigo.len(), |f| inicio + f)];
            if let Some(pos) = assinatura.find("sender: crate::generated::") {
                let tipo: String = assinatura[pos + 26..]
                    .chars()
                    .take_while(|c| c.is_alphanumeric())
                    .collect();
                if tipo != classe {
                    erros.push(format!(
                        "{}: {handler} declara {tipo}, o componente é {classe}",
                        relativo.display()
                    ));
                }
            }
        }
    }
    assert!(erros.is_empty(), "{}", erros.join("\n"));
}
// #endregion

// #region Auxiliares
// Os .json de uma pasta, com as subpastas
fn arquivos(pasta: &Path) -> Vec<std::path::PathBuf> {
    let mut lista = Vec::new();
    for entrada in std::fs::read_dir(pasta).unwrap().flatten() {
        let caminho = entrada.path();
        if caminho.is_dir() {
            lista.extend(arquivos(&caminho));
        } else if caminho.extension().is_some_and(|e| e == "json") {
            lista.push(caminho);
        }
    }
    lista
}

// (classe, handler) de cada evento ligado nos filhos
fn coletar(no: &serde_json::Value, saida: &mut Vec<(String, String)>) {
    for filho in no["children"].as_array().into_iter().flatten() {
        let classe = filho["class"].as_str().unwrap_or("").to_string();
        for (chave, valor) in filho.as_object().into_iter().flatten() {
            if chave.starts_with("on_")
                && let Some(h) = valor.as_str()
            {
                saida.push((classe.clone(), h.to_string()));
            }
        }
        coletar(filho, saida);
    }
}
// #endregion
