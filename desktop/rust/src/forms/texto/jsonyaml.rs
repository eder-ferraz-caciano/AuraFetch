//! Tela JSON ↔ YAML: converte ao digitar e mostra o erro com linha e coluna.

use aylis::prelude::handles::Handle;
#[allow(unused_imports)]
use aylis::prelude::*;

use crate::compartilhado::realce::sintaxe_segura;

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
    // Converte e mostra o resultado ou o erro
    fn converter(&self, ui: &mut Ui) {
        let indice = usize::try_from(self.cmbOperacao.item_index(ui)).unwrap_or(0);
        let operacao = OPERACOES
            .get(indice)
            .map_or(Operacao::JsonParaYaml, |o| o.1);
        // O realce de cada lado segue a operação
        let (de, para) = match operacao {
            Operacao::JsonParaYaml => ("json", "yaml"),
            Operacao::YamlParaJson => ("yaml", "json"),
            _ => ("json", "json"),
        };
        let entrada = self.memEntrada.text(ui);
        sintaxe_segura(ui, self.memEntrada.id(), de, &entrada);
        if entrada.trim().is_empty() {
            self.lblInfo.set_text(
                ui,
                "Cole ou digite o texto à esquerda (ou use Abrir…): a conversão aparece à direita.",
            );
            self.memSaida.set_text(ui, "");
            self.btnCopiar.set_enabled(ui, false);
            return;
        }
        match json_yaml::converter(&entrada, operacao) {
            Ok(saida) => {
                sintaxe_segura(ui, self.memSaida.id(), para, &saida);
                let repetidas = if de == "yaml" {
                    json_yaml::chaves_repetidas_yaml(&entrada)
                } else {
                    json_yaml::chaves_repetidas_json(&entrada)
                };
                let info = if repetidas.is_empty() {
                    format!("✔ {} válido", de.to_uppercase())
                } else {
                    format!(
                        "⚠ {} válido, mas com chave repetida ({}): só o último valor foi mantido",
                        de.to_uppercase(),
                        repetidas.join(", ")
                    )
                };
                self.lblInfo.set_text(ui, info);
                self.memSaida.set_text(ui, saida);
                self.btnCopiar.set_enabled(ui, true);
            }
            Err(erro) => {
                // Sem saída velha (nem para copiar) com a entrada errada
                self.lblInfo.set_text(ui, format!("✖ {erro}"));
                self.memSaida.set_text(ui, "");
                self.btnCopiar.set_enabled(ui, false);
            }
        }
    }
    // #endregion

    // #region Tamanho
    // Entrada e saída dividem a largura meio a meio (o divisor fica entre elas)
    pub fn frmJsonYaml_resize(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        if let Some(r) = ui.absolute_rect(self.form.id()) {
            self.memSaida
                .set_width(ui, ((r.width as f64 - 30.0) / 2.0).round().max(140.0));
        }
    }
    // #endregion
}
