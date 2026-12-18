//! Tela Senha: gera senhas com os grupos escolhidos e mostra a força pela entropia.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmSenha;
use crate::modulos::geradores::senha::{self, Grupos};

// #region Estado
/// A tela não guarda estado: tudo vem dos campos.
#[derive(Default)]
pub struct Data {}
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmSenha {
    // #region Abertura
    // Ao abrir a aba já há senhas prontas (só na primeira vez: depois ficam as que estavam)
    pub fn frmSenha_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        if self.memSenhas.text(ui).is_empty() {
            self.regenerar(ui);
        }
    }
    // #endregion

    // #region Opções
    // Um grupo de caracteres mudou: atualiza a força
    pub fn opcao_change(&mut self, ui: &mut Ui, _sender: crate::generated::CheckBox, _value: bool) {
        self.regenerar(ui);
    }

    // O tamanho mudou: atualiza a força
    pub fn nbxTamanho_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::NumberBox,
        _value: f64,
    ) {
        self.regenerar(ui);
    }

    // Opção nova: as senhas na tela são refeitas com ela (quando há grupo marcado)
    fn regenerar(&mut self, ui: &mut Ui) {
        self.mostrar_forca(ui);
        if self.btnGerar.enabled(ui) {
            let _ = self.btnGerar_click(ui, self.btnGerar);
        }
    }
    // #endregion

    // #region Geração
    // Gera as senhas
    pub fn btnGerar_click(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Button,
    ) -> Result<(), String> {
        let quantidade = self.nbxQuantidade.value(ui).max(1.0) as usize;
        let senhas = match senha::gerar(self.grupos(ui), self.tamanho(ui), quantidade) {
            Ok(senhas) => senhas,
            Err(erro) => {
                // Senha velha não fica na tela com opções que não a geraram; o aviso vai para a
                // tela (devolver Err escrevia também no stderr)
                self.memSenhas.set_text(ui, "");
                self.btnCopiar.set_enabled(ui, false);
                crate::compartilhado::avisos::erro(ui, "Senha", &erro);
                return Ok(());
            }
        };
        self.memSenhas.set_text(ui, senhas.join("\n"));
        self.btnCopiar.set_enabled(ui, true);
        self.mostrar_forca(ui);
        Ok(())
    }

    // Copia as senhas
    pub fn btnCopiar_click(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Button,
    ) -> Result<(), String> {
        let texto = self.memSenhas.text(ui);
        self.clpArea.copy_text(ui, &texto)?;
        crate::compartilhado::avisos::copiado(ui, &texto);
        Ok(())
    }
    // #endregion

    // #region Auxiliares
    // Os grupos ligados nas caixas
    fn grupos(&self, ui: &Ui) -> Grupos {
        Grupos {
            minusculas: self.chkMinusculas.checked(ui),
            maiusculas: self.chkMaiusculas.checked(ui),
            numeros: self.chkNumeros.checked(ui),
            simbolos: self.chkSimbolos.checked(ui),
            sem_ambiguos: self.chkSemAmbiguos.checked(ui),
        }
    }

    // O tamanho pedido
    fn tamanho(&self, ui: &Ui) -> usize {
        self.nbxTamanho.value(ui).max(4.0) as usize
    }

    // Escreve a entropia e a força
    fn mostrar_forca(&self, ui: &mut Ui) {
        let grupos = self.grupos(ui);
        if !(grupos.minusculas || grupos.maiusculas || grupos.numeros || grupos.simbolos) {
            self.lblForca
                .set_text(ui, "✖ Marque ao menos um grupo de caracteres.");
            self.memSenhas.set_text(ui, "");
            self.btnCopiar.set_enabled(ui, false);
            self.btnGerar.set_enabled(ui, false);
            return;
        }
        self.btnGerar.set_enabled(ui, true);
        let (bits, rotulo) = senha::forca(grupos, self.tamanho(ui));
        self.lblForca
            .set_text(ui, format!("{bits} bits — {rotulo}"));
    }
    // #endregion
}
