//! Avisos rápidos (toasts) no canto da janela principal, usados por todas as ferramentas.

use aylis::prelude::*;

use crate::generated::FrmPrincipal;

// #region Avisos
// Aviso de sucesso que some em 2 s ("Copiado", "Salvo"...)
pub fn sucesso(ui: &mut Ui, titulo: &str, texto: &str) {
    mostrar(ui, titulo, texto, ToastKind::Success, 2000);
}

// Aviso de cópia para a área de transferência, com o tamanho do que foi copiado
pub fn copiado(ui: &mut Ui, texto: &str) {
    let linhas = texto.lines().count().max(1);
    let resumo = match linhas {
        1 => super::texto::plural(texto.chars().count(), "caractere", "caracteres"),
        n => format!("{n} linhas"),
    };
    sucesso(ui, "Copiado", &resumo);
}

// Aviso de erro que fica 5 s
pub fn erro(ui: &mut Ui, titulo: &str, texto: &str) {
    mostrar(ui, titulo, texto, ToastKind::Error, 5000);
}

// Empilha o aviso no ToastStack do frmPrincipal (sem a janela, não faz nada)
fn mostrar(ui: &mut Ui, titulo: &str, texto: &str, tipo: ToastKind, prazo_ms: i64) {
    if let Some(principal) = FrmPrincipal::components(ui) {
        let _ = principal.tstAvisos.show(ui, titulo, texto, tipo, prazo_ms);
    }
}
// #endregion
