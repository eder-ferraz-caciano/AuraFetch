//! Tela Diff: compara os dois textos a cada tecla.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmDiff;
use crate::modulos::texto::diff;

// #region Estado
/// A tela não guarda estado: tudo vem dos campos.
#[derive(Default)]
pub struct Data {}
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmDiff {
    // #region Comparação
    // Qualquer um dos dois textos mudou: compara de novo
    pub fn memTexto_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::CodeEditor,
        _value: String,
    ) {
        self.comparar(ui);
    }

    // Ligar ou desligar o "ignorar espaços" compara de novo
    pub fn chkEspacos_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::CheckBox,
        _value: bool,
    ) {
        self.comparar(ui);
    }

    // Copia o diff
    pub fn btnCopiar_click(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Button,
    ) -> Result<(), String> {
        let texto = self.memDiferenca.text(ui);
        self.clpArea.copy_text(ui, &texto)?;
        crate::compartilhado::avisos::copiado(ui, &texto);
        Ok(())
    }
    // #endregion

    // #region Auxiliares
    // Compara e mostra o diff e o resumo
    fn comparar(&self, ui: &mut Ui) {
        let resultado = diff::comparar(
            &self.memAntigo.text(ui),
            &self.memNovo.text(ui),
            self.chkEspacos.checked(ui),
        );
        self.lblResumo.set_text(ui, diff::resumo(&resultado));
        self.memDiferenca.set_text(ui, resultado.texto);
    }
    // #endregion

    // Copiar só fica ativo quando há resultado
    pub fn memDiferenca_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Memo,
        value: String,
    ) {
        // Textos iguais: não há diferença para copiar
        let iguais = self.lblResumo.text(ui).starts_with("Textos iguais");
        self.btnCopiar
            .set_enabled(ui, !value.trim().is_empty() && !iguais);
    }
}
