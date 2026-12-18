//! Tela CPF / CNPJ: valida as linhas ao digitar, gera documentos de teste e copia.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmDocumentos;
use crate::modulos::validacao::documentos;

// #region Estado
/// A tela não guarda estado: tudo vem dos campos.
#[derive(Default)]
pub struct Data {}
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmDocumentos {
    // #region Validação
    // Valida a cada tecla
    pub fn memDocumentos_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Memo,
        _value: String,
    ) {
        self.validar(ui);
    }

    // Valida as linhas e mostra o resultado
    fn validar(&self, ui: &mut Ui) {
        let resultado = documentos::validar_lote(&self.memDocumentos.text(ui));
        let validos = resultado.lines().filter(|l| l.starts_with('✔')).count();
        let total = resultado.lines().count();
        self.lblResumo.set_text(
            ui,
            format!(
                "{} de {total}",
                crate::compartilhado::texto::plural(validos, "válido", "válidos")
            ),
        );
        self.memResultado.set_text(ui, resultado);
    }

    // Copia o resultado
    pub fn btnCopiar_click(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Button,
    ) -> Result<(), String> {
        let texto = self.memResultado.text(ui);
        self.clpArea.copy_text(ui, &texto)?;
        crate::compartilhado::avisos::copiado(ui, &texto);
        Ok(())
    }
    // #endregion

    // #region Geração
    // Acrescenta um CPF de teste
    pub fn btnGerarCpf_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.acrescentar(ui, documentos::gerar_cpf());
    }

    // Acrescenta um CNPJ de teste
    pub fn btnGerarCnpj_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.acrescentar(ui, documentos::gerar_cnpj());
    }

    // Põe o documento numa linha nova da entrada
    fn acrescentar(&self, ui: &mut Ui, documento: String) {
        let atual = self.memDocumentos.text(ui);
        let novo = if atual.trim().is_empty() {
            documento
        } else {
            format!("{}\n{documento}", atual.trim_end())
        };
        self.memDocumentos.set_text(ui, novo);
        self.validar(ui);
    }
    // #endregion

    // Copiar só fica ativo quando há resultado
    pub fn memResultado_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Memo,
        value: String,
    ) {
        self.btnCopiar.set_enabled(ui, !value.trim().is_empty());
    }
}
