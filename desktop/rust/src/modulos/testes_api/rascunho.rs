//! Rascunho de recuperação do editor de suítes: o texto não salvo vai para a pasta de dados a
//! cada mudança e sai quando é salvo ou descartado. Se o app morrer, a suíte reabre com ele.

use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

// #region Caminho
// O arquivo de rascunho de uma suíte (um por caminho de suíte, na pasta de dados)
fn arquivo(pasta_dados: &Path, suite: &Path) -> PathBuf {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    suite.hash(&mut h);
    pasta_dados
        .join("testes-api")
        .join("rascunhos")
        .join(format!("{:016x}.json", h.finish()))
}

// A pasta de dados do app (a mesma do histórico)
fn dados() -> Option<PathBuf> {
    crate::modulos::http::armazenamento::pasta_dados().ok()
}
// #endregion

// #region Gravar e ler
// Guarda o texto não salvo da suíte
pub fn gravar(suite: &Path, texto: &str) {
    if let Some(d) = dados() {
        gravar_em(&d, suite, texto);
    }
}

// Guarda numa pasta de dados escolhida (os testes usam uma temporária)
pub fn gravar_em(pasta_dados: &Path, suite: &Path, texto: &str) {
    let a = arquivo(pasta_dados, suite);
    if let Some(p) = a.parent() {
        std::fs::create_dir_all(p).ok();
    }
    let json = serde_json::json!({ "arquivo": suite.display().to_string(), "texto": texto });
    std::fs::write(a, json.to_string()).ok();
}

// O rascunho da suíte, se há um diferente do que está no disco
pub fn ler(suite: &Path, no_disco: &str) -> Option<String> {
    ler_em(&dados()?, suite, no_disco)
}

// Lê de uma pasta de dados escolhida
pub fn ler_em(pasta_dados: &Path, suite: &Path, no_disco: &str) -> Option<String> {
    let texto = std::fs::read_to_string(arquivo(pasta_dados, suite)).ok()?;
    let v: serde_json::Value = serde_json::from_str(&texto).ok()?;
    if v["arquivo"].as_str()? != suite.display().to_string() {
        return None;
    }
    let t = v["texto"].as_str()?.to_string();
    (t != no_disco).then_some(t)
}

// Apaga o rascunho (salvou ou descartou)
pub fn apagar(suite: &Path) {
    if let Some(d) = dados() {
        std::fs::remove_file(arquivo(&d, suite)).ok();
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // Grava, lê (só se difere do disco) e cada suíte tem o seu
    #[test]
    fn grava_e_le() {
        let d = std::env::temp_dir().join(format!("af-rascunho-{}", std::process::id()));
        let a = Path::new("/p/a.yaml");
        gravar_em(&d, a, "nome: A2");
        assert_eq!(ler_em(&d, a, "nome: A").as_deref(), Some("nome: A2"));
        assert_eq!(ler_em(&d, a, "nome: A2"), None);
        assert_eq!(ler_em(&d, Path::new("/p/b.yaml"), "x"), None);
        std::fs::remove_dir_all(&d).ok();
    }
}
// #endregion
