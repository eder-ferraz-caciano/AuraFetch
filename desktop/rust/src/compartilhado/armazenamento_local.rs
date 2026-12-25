//! O `LocalStorage` (câmeras salvas, tema, preferências) na pasta de dados do app quando
//! `AURAFETCH_DADOS` está definida: duas instâncias de QA com pastas diferentes não dividem
//! mais o `~/.config/aura_fetch/storage.json` (a última a gravar vencia).

use std::collections::BTreeMap;
use std::path::PathBuf;

use aylis::prelude::Ui;

// #region Tipos
/// Um `storage.json` numa pasta escolhida (mesmo formato do Aylis).
pub struct ArquivoLocal {
    caminho: PathBuf,
    valores: BTreeMap<String, String>,
}
// #endregion

// #region Armazenamento
impl ArquivoLocal {
    // Abre (ou começa vazio) o storage.json desta pasta
    pub fn na_pasta(pasta: PathBuf) -> ArquivoLocal {
        let caminho = pasta.join("storage.json");
        let valores = std::fs::read_to_string(&caminho)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        ArquivoLocal { caminho, valores }
    }

    // Grava o arquivo inteiro (temporário + rename: nunca pela metade)
    fn gravar(&self) -> Result<(), String> {
        if let Some(pasta) = self.caminho.parent() {
            std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
        }
        let texto = serde_json::to_string_pretty(&self.valores).map_err(|e| e.to_string())?;
        let temporario = self.caminho.with_extension("json.tmp");
        std::fs::write(&temporario, texto).map_err(|e| e.to_string())?;
        std::fs::rename(&temporario, &self.caminho).map_err(|e| e.to_string())
    }
}

impl aylis::core::platform::StorageService for ArquivoLocal {
    // Um valor guardado
    fn get(&self, chave: &str) -> Option<String> {
        self.valores.get(chave).cloned()
    }

    // Guarda e grava já
    fn set(&mut self, chave: &str, valor: &str) -> Result<(), String> {
        if self.valores.get(chave).map(String::as_str) == Some(valor) {
            return Ok(());
        }
        self.valores.insert(chave.into(), valor.into());
        self.gravar()
    }

    // Apaga e grava já
    fn remove(&mut self, chave: &str) -> Result<(), String> {
        if self.valores.remove(chave).is_none() {
            return Ok(());
        }
        self.gravar()
    }

    // As chaves, em ordem
    fn keys(&self) -> Vec<String> {
        self.valores.keys().cloned().collect()
    }

    // A pasta de dados do app (a mesma do storage.json)
    fn data_dir(&self) -> Option<PathBuf> {
        self.caminho.parent().map(PathBuf::from)
    }
}

// Com AURAFETCH_DADOS, o LocalStorage passa a morar nessa pasta (sem ela, o do Aylis fica)
pub fn instalar(ui: &mut Ui) {
    if let Some(pasta) = std::env::var_os("AURAFETCH_DADOS").filter(|v| !v.is_empty()) {
        ui.services_mut().storage = Some(Box::new(ArquivoLocal::na_pasta(PathBuf::from(pasta))));
    }
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;
    use aylis::core::platform::StorageService;

    // Grava na pasta dada, relê igual, e duas pastas não se misturam
    #[test]
    fn grava_na_pasta_e_nao_mistura() {
        let base = std::env::temp_dir().join(format!("af-sto-{}", std::process::id()));
        let (a, b) = (base.join("a"), base.join("b"));
        let mut um = ArquivoLocal::na_pasta(a.clone());
        um.set("rtsp.salvas", "rtsp://cam-a").unwrap();
        let mut dois = ArquivoLocal::na_pasta(b.clone());
        dois.set("rtsp.salvas", "rtsp://cam-b").unwrap();
        assert!(a.join("storage.json").is_file());
        assert_eq!(
            ArquivoLocal::na_pasta(a).get("rtsp.salvas").as_deref(),
            Some("rtsp://cam-a")
        );
        let mut relido = ArquivoLocal::na_pasta(b);
        assert_eq!(relido.get("rtsp.salvas").as_deref(), Some("rtsp://cam-b"));
        relido.remove("rtsp.salvas").unwrap();
        assert!(relido.keys().is_empty());
        std::fs::remove_dir_all(&base).ok();
    }
}
