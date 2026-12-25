//! Segredos, Testes de API: guarda no chaveiro do sistema o valor que a suíte lê com
//! `chaveiro:nome` (o valor nunca vai para o arquivo da suíte nem para o histórico).

#[allow(unused_imports)]
use super::*;

use crate::modulos::testes_api::variaveis;

impl FrmTestesApi {
    // #region Guardar
    // Guarda o segredo e apaga o valor da tela
    pub(super) fn guardar_segredo(&mut self, ui: &mut Ui) {
        let nome = self.edtSegredoNome.text(ui).trim().to_string();
        let valor = self.edtSegredoValor.text(ui);
        // O aviso fica no próprio painel (o toast some e pode ficar atrás de outra coisa)
        let aviso = if nome.is_empty() {
            Some(("✖ Falta o nome (ex.: manejo-dev).", self.edtSegredoNome.id()))
        } else if nome.contains(char::is_whitespace) {
            Some(("✖ O nome não pode ter espaços (ele vai na suíte como chaveiro:nome).", self.edtSegredoNome.id()))
        } else if valor.is_empty() {
            Some(("✖ Falta o valor.", self.edtSegredoValor.id()))
        } else {
            None
        };
        if let Some((texto, campo)) = aviso {
            self.lblSegredoAviso.set_text(ui, texto);
            ui.set_focus(campo);
            crate::compartilhado::avisos::erro(ui, "Segredo", texto.trim_start_matches("✖ "));
            return;
        }
        self.lblSegredoAviso.set_text(ui, "");
        match variaveis::guardar_segredo(&nome, &valor) {
            Ok(()) => {
                self.edtSegredoValor.set_text(ui, "");
                self.pnlSegredo.set_visible(ui, false);
                crate::compartilhado::avisos::sucesso(ui, "Guardado no chaveiro", &format!("Use chaveiro:{nome} na suíte."));
            }
            Err(e) => crate::compartilhado::avisos::erro(ui, "Segredo", &e),
        }
    }
    // #endregion
}
