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

// Aviso que pede atenção (uma confirmação pendente), fica 5 s
pub fn atencao(ui: &mut Ui, titulo: &str, texto: &str) {
    mostrar(ui, titulo, texto, ToastKind::Warning, 5000);
}

// Aviso de erro que fica 5 s
pub fn erro(ui: &mut Ui, titulo: &str, texto: &str) {
    mostrar(ui, titulo, texto, ToastKind::Error, 5000);
}

// Os últimos avisos (para a ferramenta qa_avisos do MCP de QA, que não lê o ToastStack)
static RECENTES: std::sync::Mutex<Vec<(String, String, &'static str, std::time::Instant)>> =
    std::sync::Mutex::new(Vec::new());

// Os avisos recentes, o mais novo primeiro: (título, texto, tipo, segundos atrás)
pub fn recentes(limite: usize) -> Vec<(String, String, &'static str, f64)> {
    RECENTES
        .lock()
        .map(|l| {
            l.iter()
                .rev()
                .take(limite)
                .map(|(t, x, k, quando)| (t.clone(), x.clone(), *k, quando.elapsed().as_secs_f64()))
                .collect()
        })
        .unwrap_or_default()
}

// Empilha o aviso no ToastStack do frmPrincipal (sem a janela, não faz nada)
fn mostrar(ui: &mut Ui, titulo: &str, texto: &str, tipo: ToastKind, prazo_ms: i64) {
    if let Ok(mut l) = RECENTES.lock() {
        let nome = match tipo {
            ToastKind::Success => "sucesso",
            ToastKind::Error => "erro",
            ToastKind::Warning => "atenção",
            _ => "aviso",
        };
        l.push((
            titulo.to_string(),
            texto.to_string(),
            nome,
            std::time::Instant::now(),
        ));
        let excesso = l.len().saturating_sub(50);
        l.drain(..excesso);
    }
    if let Some(principal) = FrmPrincipal::components(ui) {
        let _ = principal.tstAvisos.show(ui, titulo, texto, tipo, prazo_ms);
    }
}
// #endregion
