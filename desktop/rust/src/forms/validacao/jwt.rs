//! Tela JWT: abre o token colado (cabeçalho, payload, datas), confere a assinatura com o
//! segredo e assina um token novo a partir do payload editado.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmJwt;
use crate::modulos::validacao::jwt::{self, ALGORITMOS};

// #region Estado
/// A tela não guarda estado: tudo vem dos campos.
#[derive(Default)]
pub struct Data {}
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmJwt {
    // #region Abrir e conferir
    // O token mudou: abre de novo
    pub fn memToken_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Memo,
        _value: String,
    ) {
        self.abrir(ui);
    }

    // O segredo mudou: confere de novo
    pub fn edtSegredo_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Edit,
        _value: String,
    ) {
        self.abrir(ui);
    }
    // #endregion

    // #region Assinar
    // Assina o payload editado e põe o token no campo de cima
    pub fn btnAssinar_click(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Button,
    ) -> Result<(), String> {
        let segredo = self.edtSegredo.text(ui);
        if segredo.is_empty() {
            return Err("Informe o segredo para assinar.".into());
        }
        let indice = usize::try_from(self.cmbAlgoritmo.item_index(ui)).unwrap_or(0);
        let algoritmo = ALGORITMOS.get(indice).copied().unwrap_or("HS256");
        let token = jwt::assinar(&self.memPayload.text(ui), algoritmo, &segredo)?;
        self.memToken.set_text(ui, token);
        self.abrir(ui);
        Ok(())
    }

    // Copia o token
    pub fn btnCopiar_click(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Button,
    ) -> Result<(), String> {
        let token = self.memToken.text(ui);
        self.clpArea.copy_text(ui, token.trim())?;
        Ok(())
    }
    // #endregion

    // #region Auxiliares
    // Abre o token, mostra as partes, as datas e a situação da assinatura
    fn abrir(&self, ui: &mut Ui) {
        let token = self.memToken.text(ui);
        if token.trim().is_empty() {
            self.lblSituacao.set_text(ui, "");
            return;
        }
        let aberto = match jwt::decodificar(&token) {
            Ok(aberto) => aberto,
            Err(erro) => {
                self.lblSituacao.set_text(ui, format!("✖ {erro}"));
                return;
            }
        };
        let agora = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64);
        self.memCabecalho.set_text(
            ui,
            serde_json::to_string_pretty(&aberto.cabecalho).unwrap_or_default(),
        );
        self.memPayload.set_text(
            ui,
            serde_json::to_string_pretty(&aberto.payload).unwrap_or_default(),
        );
        self.memDatas
            .set_text(ui, jwt::datas(&aberto.payload, agora));
        let segredo = self.edtSegredo.text(ui);
        let situacao = match (segredo.is_empty(), jwt::conferir(&token, &segredo)) {
            (true, _) => "Assinatura não conferida (informe o segredo)".to_string(),
            (false, Ok(true)) => "✔ Assinatura confere com o segredo".to_string(),
            (false, Ok(false)) => "✖ Assinatura NÃO confere com o segredo".to_string(),
            (false, Err(erro)) => format!("✖ {erro}"),
        };
        self.lblSituacao.set_text(ui, situacao);
    }
    // #endregion
}
