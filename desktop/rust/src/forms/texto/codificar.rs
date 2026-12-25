//! Tela Codificar: converte o texto enquanto se digita, no formato e sentido escolhidos.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmCodificar;
use crate::modulos::texto::codificar::{self, FORMATOS, Formato};

// #region Estado
/// A tela não guarda estado: tudo vem dos campos.
#[derive(Default)]
pub struct Data {}
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmCodificar {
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

    // Trocar o formato converte de novo
    pub fn cmbFormato_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        self.converter(ui);
    }

    // Trocar o sentido converte de novo
    pub fn cmbSentido_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        self.converter(ui);
    }

    // Põe o resultado na entrada e troca o sentido
    pub fn btnInverter_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let saida = self.memSaida.text(ui);
        // Sem resultado (entrada vazia ou com erro): inverter apagaria a entrada
        if saida.is_empty() {
            if !self.memEntrada.text(ui).is_empty() {
                self.lblInfo.set_text(
                    ui,
                    "✖ Não há resultado para inverter: corrija a entrada primeiro.",
                );
            }
            return;
        }
        let sentido = if self.codificando(ui) { 1 } else { 0 };
        self.cmbSentido.set_item_index(ui, sentido);
        self.memEntrada.set_text(ui, saida);
        self.converter(ui);
    }

    // Copia o resultado
    pub fn btnCopiar_click(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Button,
    ) -> Result<(), String> {
        let saida = self.memSaida.text(ui);
        // Sem resultado não há o que copiar (e a tela não diz "Copiado.")
        if saida.trim().is_empty() {
            self.btnCopiar.set_enabled(ui, false);
            self.lblInfo.set_text(ui, "Nada para copiar: o resultado está vazio.");
            return Ok(());
        }
        self.clpArea.copy_text(ui, &saida)?;
        crate::compartilhado::avisos::copiado(ui, &saida);
        self.lblInfo.set_text(ui, "Copiado.");
        Ok(())
    }
    // #endregion

    // #region Auxiliares
    // Converte a entrada e mostra o resultado ou o erro
    fn converter(&self, ui: &mut Ui) {
        let entrada = self.memEntrada.text(ui);
        let formato = self.formato(ui);
        let resultado = if self.codificando(ui) {
            Ok(codificar::codificar(&entrada, formato))
        } else {
            codificar::decodificar(&entrada, formato)
        };
        match resultado {
            Ok(saida) => {
                self.lblInfo.set_text(
                    ui,
                    format!(
                        "{} → {}",
                        entrada.chars().count(),
                        crate::compartilhado::texto::plural(
                            saida.chars().count(),
                            "caractere",
                            "caracteres"
                        )
                    ),
                );
                self.memSaida.set_text(ui, saida);
            }
            Err(erro) => {
                self.lblInfo.set_text(ui, format!("✖ {erro}"));
                self.memSaida.set_text(ui, "");
            }
        }
    }

    // O formato escolhido no combo
    fn formato(&self, ui: &Ui) -> Formato {
        let indice = usize::try_from(self.cmbFormato.item_index(ui)).unwrap_or(0);
        FORMATOS.get(indice).map_or(Formato::Base64, |f| f.1)
    }

    // Se o sentido é codificar
    fn codificando(&self, ui: &Ui) -> bool {
        self.cmbSentido.item_index(ui) != 1
    }
    // #endregion

    // Copiar só fica ativo quando há resultado
    pub fn memSaida_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::CodeEditor,
        value: String,
    ) {
        self.btnCopiar.set_enabled(ui, !value.trim().is_empty());
    }
}
