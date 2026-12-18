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
        ui.poster().post(|ui| {
            let (Some(lista), Some(gerar)) = (
                ui.find_path("frmSenha.memSenhas"),
                ui.find_path("frmSenha.btnGerar"),
            ) else {
                return;
            };
            let vazia =
                matches!(ui.get_prop(lista, "text"), Ok(PropValue::String(t)) if t.is_empty());
            if vazia {
                ui.click(gerar);
            }
        });
    }
    // #endregion
}
