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
/// Um rascunho lido: o texto e se o arquivo de origem mudou desde que o rascunho começou.
#[derive(Debug, Clone, PartialEq)]
pub struct Rascunho {
    pub texto: String,
    /// O disco não é mais o texto sobre o qual o rascunho foi escrito (git pull, outro editor).
    pub disco_mudou: bool,
}

// Impressão do texto de origem (FNV-1a de 64 bits; estável entre versões do Rust)
pub fn impressao(texto: &str) -> String {
    let normal = texto.replace("\r\n", "\n");
    let mut h: u64 = 0xcbf29ce484222325;
    for b in normal.trim_end_matches('\n').bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

// Guarda o texto não salvo da suíte e a impressão do arquivo sobre o qual foi escrito
pub fn gravar(suite: &Path, texto: &str, base: &str) {
    if let Some(d) = dados() {
        gravar_em(&d, suite, texto, base);
    }
}

// Guarda numa pasta de dados escolhida (os testes usam uma temporária). Só o dono lê: o
// rascunho pode ter segredo digitado e ainda não salvo (QA r6)
pub fn gravar_em(pasta_dados: &Path, suite: &Path, texto: &str, base: &str) {
    let a = arquivo(pasta_dados, suite);
    if let Some(p) = a.parent() {
        std::fs::create_dir_all(p).ok();
        restringir(p, 0o700);
    }
    let json = serde_json::json!({ "arquivo": suite.display().to_string(), "texto": texto, "base": impressao(base) });
    let mut op = std::fs::OpenOptions::new();
    op.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut op, 0o600);
    if let Ok(mut f) = op.open(&a) {
        use std::io::Write;
        f.write_all(json.to_string().as_bytes()).ok();
    }
    // Um rascunho de versão anterior (644) fica 600
    restringir(&a, 0o600);
}

// O rascunho da suíte, se há um diferente do que está no disco
pub fn ler(suite: &Path, no_disco: &str) -> Option<Rascunho> {
    ler_em(&dados()?, suite, no_disco)
}

// Lê de uma pasta de dados escolhida
pub fn ler_em(pasta_dados: &Path, suite: &Path, no_disco: &str) -> Option<Rascunho> {
    let texto = std::fs::read_to_string(arquivo(pasta_dados, suite)).ok()?;
    let v: serde_json::Value = serde_json::from_str(&texto).ok()?;
    if v["arquivo"].as_str()? != suite.display().to_string() {
        return None;
    }
    let t = v["texto"].as_str()?.to_string();
    if t == no_disco {
        return None;
    }
    // Rascunho sem a impressão (versão anterior): não dá para saber, trata como mudado
    let disco_mudou = v["base"].as_str() != Some(impressao(no_disco).as_str());
    Some(Rascunho {
        texto: t,
        disco_mudou,
    })
}

// As suítes da lista que têm rascunho (para avisar ao reabrir o app)
pub fn com_rascunho<'a>(suites: impl IntoIterator<Item = &'a Path>) -> Vec<PathBuf> {
    let Some(d) = dados() else { return Vec::new() };
    suites
        .into_iter()
        .filter(|s| arquivo(&d, s).exists())
        .map(Path::to_path_buf)
        .collect()
}

// Os rascunhos de suítes desta pasta cujo arquivo não existe mais (sumiu com o app fechado):
// (caminho de origem, texto), para oferecer recuperar ou descartar
pub fn orfaos(pasta: &Path) -> Vec<(PathBuf, String)> {
    dados().map(|d| orfaos_em(&d, pasta)).unwrap_or_default()
}

// Os órfãos numa pasta de dados escolhida
pub fn orfaos_em(pasta_dados: &Path, pasta: &Path) -> Vec<(PathBuf, String)> {
    let Ok(lista) = std::fs::read_dir(pasta_dados.join("testes-api").join("rascunhos")) else {
        return Vec::new();
    };
    let mut v: Vec<(PathBuf, String)> = lista
        .flatten()
        .filter_map(|e| {
            let j: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(e.path()).ok()?).ok()?;
            let origem = PathBuf::from(j["arquivo"].as_str()?);
            (origem.starts_with(pasta) && !origem.exists())
                .then(|| Some((origem, j["texto"].as_str()?.to_string())))?
        })
        .collect();
    v.sort();
    v
}

// Apaga o rascunho (salvou ou descartou)
pub fn apagar(suite: &Path) {
    if let Some(d) = dados() {
        std::fs::remove_file(arquivo(&d, suite)).ok();
    }
}

// Permissão só do dono (no Windows não se aplica)
fn restringir(_caminho: &Path, _modo: u32) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(_caminho, std::fs::Permissions::from_mode(_modo)).ok();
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
        gravar_em(&d, a, "nome: A2", "nome: A");
        let r = ler_em(&d, a, "nome: A").unwrap();
        assert_eq!((r.texto.as_str(), r.disco_mudou), ("nome: A2", false));
        assert_eq!(ler_em(&d, a, "nome: A2"), None);
        assert_eq!(ler_em(&d, Path::new("/p/b.yaml"), "x"), None);
        // QA r6: o disco mudou depois do rascunho (git pull com o app morto)
        assert!(ler_em(&d, a, "nome: EXTERNO").unwrap().disco_mudou);
        // QA r7: rascunho de um arquivo que não existe mais aparece como órfão da pasta
        assert_eq!(
            orfaos_em(&d, Path::new("/p")),
            vec![(a.to_path_buf(), "nome: A2".to_string())]
        );
        assert!(orfaos_em(&d, Path::new("/outra")).is_empty());
        // Só o dono lê (pode ter segredo digitado)
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let modo = std::fs::metadata(arquivo(&d, a))
                .unwrap()
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(modo, 0o600);
        }
        std::fs::remove_dir_all(&d).ok();
    }
}
// #endregion
