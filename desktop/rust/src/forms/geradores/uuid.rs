//! Tela UUID: gera a quantidade pedida na versão e no formato escolhidos.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmUuid;
use crate::modulos::geradores::uuid::{self, Formato, VERSOES, Versao};

// #region Estado
/// A tela não guarda estado: tudo vem dos campos.
#[derive(Default)]
pub struct Data {}
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmUuid {
    // #region Geração
    // Gera a lista, um UUID por linha
    pub fn btnGerar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let indice = usize::try_from(self.cmbVersao.item_index(ui)).unwrap_or(0);
        let versao = VERSOES.get(indice).map_or(Versao::V4, |v| v.1);
        let quantidade = self.nbxQuantidade.value(ui).max(1.0) as usize;
        let formato = self.formato(ui);
        self.memUuids
            .set_text(ui, uuid::gerar(versao, quantidade, formato).join("\n"));
    }

    // Outra versão: gera de novo na versão escolhida
    pub fn cmbVersao_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        self.btnGerar_click(ui, self.btnGerar);
    }

    // Outra quantidade (digitada ou pelas setas): gera de novo
    pub fn nbxQuantidade_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::NumberBox,
        _value: f64,
    ) {
        self.btnGerar_click(ui, self.btnGerar);
    }

    // Maiúsculas ou sem hífens: reformata a lista que já está na tela
    pub fn formato_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::CheckBox,
        _value: bool,
    ) {
        let formato = self.formato(ui);
        let texto = self.memUuids.text(ui);
        let novo: Vec<String> = texto
            .lines()
            .map(|l| uuid::reformatar(l, formato))
            .collect();
        self.memUuids.set_text(ui, novo.join("\n"));
    }

    // O formato das caixas
    fn formato(&self, ui: &Ui) -> Formato {
        Formato {
            maiusculas: self.chkMaiusculas.checked(ui),
            sem_hifens: self.chkSemHifens.checked(ui),
        }
    }

    // Copia a lista inteira
    pub fn btnCopiar_click(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Button,
    ) -> Result<(), String> {
        let texto = self.memUuids.text(ui);
        self.clpArea.copy_text(ui, &texto)?;
        crate::compartilhado::avisos::copiado(ui, &texto);
        Ok(())
    }
    // #endregion
}
