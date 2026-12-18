//! Tela Hash: os hashes do texto (com salt) a cada tecla, ou de um arquivo escolhido.

use aylis::prelude::handles::Handle;
#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmHash;
use crate::modulos::texto::hash;

// #region Estado
/// A tela não guarda estado: tudo vem dos campos.
#[derive(Default)]
pub struct Data {}
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmHash {
    // #region Texto
    // Recalcula a cada tecla no texto
    pub fn memTexto_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Memo,
        _value: String,
    ) {
        self.calcular_texto(ui);
    }

    // Recalcula ao mudar o salt
    pub fn edtSalt_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, _value: String) {
        self.calcular_texto(ui);
    }
    // #endregion

    // #region Arquivo
    // Abre o diálogo de arquivo
    pub fn btnArquivo_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.dlgArquivo.execute(ui);
    }

    // Calcula os hashes do arquivo em segundo plano
    pub fn dlgArquivo_select(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::OpenDialog,
        value: Vec<String>,
    ) {
        let Some(caminho) = value.into_iter().next() else {
            return;
        };
        let (memo, rotulo) = (self.memHashes, self.lblOrigem);
        rotulo.set_text(
            ui,
            format!("Lendo {}…", crate::compartilhado::texto::valor(&caminho)),
        );
        let arquivo = std::path::PathBuf::from(&caminho);
        ui.background(
            self.form.id(),
            move || hash::de_arquivo(&arquivo),
            move |ui, resultado| match resultado {
                Ok(hashes) => {
                    rotulo.set_text(
                        ui,
                        format!("Hashes de {}", crate::compartilhado::texto::valor(&caminho)),
                    );
                    memo.set_text(ui, hash::descrever(&hashes));
                }
                Err(erro) => rotulo.set_text(ui, format!("✖ {erro}")),
            },
        );
    }
    // #endregion

    // #region Auxiliares
    // Copia os hashes mostrados
    pub fn btnCopiar_click(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Button,
    ) -> Result<(), String> {
        let texto = self.memHashes.text(ui);
        self.clpArea.copy_text(ui, &texto)?;
        crate::compartilhado::avisos::copiado(ui, &texto);
        Ok(())
    }

    // Os hashes do texto e do salt
    fn calcular_texto(&self, ui: &mut Ui) {
        let hashes = hash::de_texto(&self.memTexto.text(ui), &self.edtSalt.text(ui));
        self.lblOrigem.set_text(ui, "Hashes do texto");
        self.memHashes.set_text(ui, hash::descrever(&hashes));
    }
    // #endregion

    // Copiar só fica ativo quando há resultado
    pub fn memHashes_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Memo,
        value: String,
    ) {
        self.btnCopiar.set_enabled(ui, !value.trim().is_empty());
    }
}
