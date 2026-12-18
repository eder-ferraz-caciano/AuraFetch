//! Tela Cron: descreve a expressão e lista as próximas execuções ao digitar.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmCron;
use crate::modulos::validacao::cron::{self, ATALHOS};

// #region Estado
/// A tela não guarda estado: tudo vem dos campos.
#[derive(Default)]
pub struct Data {}
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmCron {
    // #region Expressão
    // Avalia a cada tecla
    pub fn edtExpressao_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Edit,
        _value: String,
    ) {
        self.avaliar(ui);
    }

    // Um atalho põe a expressão dele no campo
    pub fn cmbAtalhos_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        let indice = usize::try_from(self.cmbAtalhos.item_index(ui)).ok();
        if let Some((_, expressao)) = indice.and_then(|i| ATALHOS.get(i)) {
            self.edtExpressao.set_text(ui, *expressao);
            self.avaliar(ui);
        }
    }

    // Copia a expressão
    pub fn btnCopiar_click(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Button,
    ) -> Result<(), String> {
        let expressao = self.edtExpressao.text(ui);
        self.clpArea.copy_text(ui, expressao.trim())?;
        crate::compartilhado::avisos::copiado(ui, expressao.trim());
        Ok(())
    }
    // #endregion

    // #region Auxiliares
    // Descreve e calcula as próximas execuções (ou mostra o erro)
    fn avaliar(&self, ui: &mut Ui) {
        let expressao = self.edtExpressao.text(ui);
        if expressao.trim().is_empty() {
            self.lblDescricao.set_text(
                ui,
                "Digite os 5 campos (minuto hora dia mês dia-da-semana), como */15 9-17 * * 1-5, ou um atalho como @daily.",
            );
            self.memProximas.set_text(ui, "");
            return;
        }
        match cron::ler(&expressao) {
            Ok(lida) => {
                self.btnCopiar.set_enabled(ui, true);
                // Expressão válida que nunca roda (31 de fevereiro): o aviso vem na descrição
                let nunca = lida.proximas(chrono::Local::now(), 1).is_empty();
                let descricao = if nunca {
                    format!(
                        "⚠ Nunca executa: nenhuma data combina nos próximos 5 anos ({})",
                        lida.descrever()
                    )
                } else {
                    lida.descrever()
                };
                self.lblDescricao.set_text(ui, descricao);
                self.memProximas
                    .set_text(ui, cron::proximas_locais(&lida, 10));
            }
            Err(erro) => {
                self.btnCopiar.set_enabled(ui, false);
                // O @reboot é válido, só não tem horário: aviso, não erro
                let marca = if erro == cron::REBOOT { "ℹ" } else { "✖" };
                self.lblDescricao.set_text(ui, format!("{marca} {erro}"));
                self.memProximas.set_text(ui, "");
            }
        }
    }
    // #endregion
}
