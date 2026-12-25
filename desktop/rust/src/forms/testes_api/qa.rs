//! Modo QA da tela Testes de API: o campo de caminho troca os diálogos nativos (o MCP não os alcança).

#[allow(unused_imports)]
use super::*;

// #region Modo QA
// O app foi aberto para QA automatizado (build com a feature qa e AURAFETCH_QA_TOKEN)
pub(super) fn modo_qa() -> bool {
    cfg!(feature = "qa") && std::env::var("AURAFETCH_QA_TOKEN").is_ok_and(|t| !t.trim().is_empty())
}

impl FrmTestesApi {
    // None: abre o diálogo; Some(None): caminho recusado (já avisado); Some(Some(c)): usa c
    pub(super) fn caminho_qa(&mut self, ui: &mut Ui) -> Option<Option<String>> {
        if !modo_qa() {
            return None;
        }
        let caminho = self.edtQaCaminho.text(ui).trim().to_string();
        if caminho.is_empty() {
            return None;
        }
        if !std::path::Path::new(&caminho).is_absolute() {
            crate::compartilhado::avisos::erro(
                ui,
                "Testes de API",
                "O caminho de QA precisa ser absoluto (começar com /).",
            );
            return Some(None);
        }
        Some(Some(caminho))
    }
}
// #endregion
