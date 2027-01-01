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

// Aviso de atenção (deu certo, mas há o que conferir) que fica 5 s
pub fn atencao(ui: &mut Ui, titulo: &str, texto: &str) {
    mostrar(ui, titulo, texto, ToastKind::Warning, 5000);
}

// Aviso de atenção que fica 5 s (rascunho, suíte apagada por fora...)
pub fn aviso(ui: &mut Ui, titulo: &str, texto: &str) {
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
        // O timer tira a pilha do Tab quando o último aviso vencer
        principal.tmrAvisos.set_enabled(ui, true);
    }
}

// A pilha só fica na ordem do Tab com aviso na tela (QA r6: vazia, era uma parada invisível).
// Devolve se ainda há aviso
pub fn atualizar_foco(ui: &mut Ui) -> bool {
    let Some(principal) = FrmPrincipal::components(ui) else {
        return false;
    };
    let id = principal.tstAvisos.id;
    let agora = ui.time();
    let tem = ui
        .get::<ToastStack>(id)
        .is_some_and(|t| t.count_at(agora) > 0);
    if let Some(t) = ui.get_mut::<ToastStack>(id) {
        t.base.set_can_focus(tem);
    }
    if !tem && ui.focused(ui.root_of(principal.form.id)) == Some(id) {
        let raiz = ui.root_of(principal.form.id);
        ui.focus_next(raiz, true);
    }
    tem
}
// #endregion
