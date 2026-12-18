//! Tela Regex: mostra as ocorrências e a substituição a cada mudança.

use aylis::prelude::handles::Handle;
#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmRegex;
use crate::modulos::texto::regex::{self, Opcoes};

// #region Estado
/// A tela não guarda estado: tudo vem dos campos.
#[derive(Default)]
pub struct Data {}
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmRegex {
    // #region Mudanças
    // Padrão ou troca mudou
    pub fn campo_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, _value: String) {
        self.avaliar(ui);
    }

    // Uma flag mudou
    pub fn flag_change(&mut self, ui: &mut Ui, _sender: crate::generated::CheckBox, _value: bool) {
        self.avaliar(ui);
    }

    // O texto de teste mudou
    pub fn memTexto_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::CodeEditor,
        _value: String,
    ) {
        self.avaliar(ui);
    }
    // #endregion

    // #region Auxiliares
    // Testa o padrão e mostra ocorrências, total e substituição
    fn avaliar(&self, ui: &mut Ui) {
        let (padrao, texto, troca) = (
            self.edtPadrao.text(ui),
            self.memTexto.text(ui),
            self.edtTroca.text(ui),
        );
        let opcoes = Opcoes {
            global: self.chkGlobal.checked(ui),
            ignorar_caixa: self.chkCaixa.checked(ui),
            multilinha: self.chkMultilinha.checked(ui),
            ponto_pega_quebra: self.chkPonto.checked(ui),
        };
        match regex::testar(&padrao, &texto, opcoes) {
            Ok((total, lista)) => {
                self.lblTotal.set_text(
                    ui,
                    crate::compartilhado::texto::plural(total, "ocorrência", "ocorrências"),
                );
                self.memOcorrencias.set_text(ui, lista);
                let substituido = if padrao.is_empty() {
                    String::new()
                } else {
                    regex::substituir(&padrao, &texto, &troca, opcoes).unwrap_or_default()
                };
                self.memSubstituido.set_text(ui, substituido);
            }
            Err(erro) => {
                self.lblTotal.set_text(ui, format!("✖ {erro}"));
                self.memOcorrencias.set_text(ui, "");
                self.memSubstituido.set_text(ui, "");
            }
        }
    }
    // #endregion

    // #region Tamanho
    // As ocorrências e o resultado da troca dividem a largura meio a meio
    pub fn frmRegex_resize(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        if let Some(r) = ui.absolute_rect(self.form.id()) {
            self.memOcorrencias
                .set_width(ui, ((r.width as f64 - 24.0) / 2.0).round().max(140.0));
        }
    }
    // #endregion
}
