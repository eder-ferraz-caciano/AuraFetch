//! Tela JSON ↔ YAML: converte ao digitar e mostra o erro com linha e coluna.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmJsonYaml;
use crate::modulos::texto::json_yaml::{self, OPERACOES, Operacao};

// #region Estado
/// A tela não guarda estado: tudo vem dos campos.
#[derive(Default)]
pub struct Data {}
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmJsonYaml {
    // #region Conversão
    // Converte a cada tecla
    pub fn memEntrada_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::CodeEditor,
        _value: String,
    ) {
        self.converter(ui);
    }

    // Trocar a operação converte de novo
    pub fn cmbOperacao_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        self.converter(ui);
    }

    // Copia o resultado
    pub fn btnCopiar_click(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Button,
    ) -> Result<(), String> {
        let saida = self.memSaida.text(ui);
        self.clpArea.copy_text(ui, &saida)?;
        crate::compartilhado::avisos::copiado(ui, &saida);
        self.lblInfo.set_text(ui, "Copiado.");
        Ok(())
    }
    // #endregion

    // #region Auxiliares
    // Converte e mostra o resultado ou o erro
    fn converter(&self, ui: &mut Ui) {
        let indice = usize::try_from(self.cmbOperacao.item_index(ui)).unwrap_or(0);
        let operacao = OPERACOES
            .get(indice)
            .map_or(Operacao::JsonParaYaml, |o| o.1);
        match json_yaml::converter(&self.memEntrada.text(ui), operacao) {
            Ok(saida) => {
                self.lblInfo.set_text(ui, "✔ válido");
                self.memSaida.set_text(ui, saida);
            }
            Err(erro) => self.lblInfo.set_text(ui, format!("✖ {erro}")),
        }
    }
    // #endregion
}
