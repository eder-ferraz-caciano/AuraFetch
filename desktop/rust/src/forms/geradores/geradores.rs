//! Os eventos do form frmGeradores: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmGeradores;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmGeradores {
    // #region Abas
    // A aba Senha abre com senhas prontas: gera se a lista ainda está vazia (o on_show do
    // form dentro do quadro não chega ao trocar de aba)
    pub fn abaSenha_show(&mut self, ui: &mut Ui, _sender: crate::generated::TabItem) {
        gerar_se_vazio(ui, "frmSenha.memSenhas", "frmSenha.btnGerar");
    }

    // A ferramenta abriu: a aba UUID (a primeira, que não recebe o on_show de aba) já mostra
    // uma lista
    pub fn frmGeradores_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        gerar_se_vazio(ui, "frmUuid.memUuids", "frmUuid.btnGerar");
    }

    // A aba UUID também abre com a lista pronta
    pub fn abaUuid_show(&mut self, ui: &mut Ui, _sender: crate::generated::TabItem) {
        gerar_se_vazio(ui, "frmUuid.memUuids", "frmUuid.btnGerar");
    }
    // #endregion
}

// #region Auxiliares
// Clica no Gerar da aba se a lista dela está vazia (depois, para não mexer no form no meio
// do evento)
fn gerar_se_vazio(ui: &mut Ui, lista: &'static str, botao: &'static str) {
    ui.poster().post(move |ui| {
        let (Some(lista), Some(gerar)) = (ui.find_path(lista), ui.find_path(botao)) else {
            return;
        };
        let vazia = matches!(ui.get_prop(lista, "text"), Ok(PropValue::String(t)) if t.is_empty());
        if vazia {
            ui.click(gerar);
        }
    });
}
// #endregion
