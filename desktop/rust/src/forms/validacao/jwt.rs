//! Tela JWT: abre o token colado (cabeçalho, payload, datas), confere a assinatura com o
//! segredo e assina um token novo a partir do payload editado.

use aylis::prelude::handles::Handle;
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
    pub fn memToken_change(&mut self, ui: &mut Ui, _sender: crate::generated::Memo, value: String) {
        self.abrir(ui);
        self.btnCopiar.set_enabled(ui, !value.trim().is_empty());
    }

    // O payload foi editado: as datas seguem o texto, e a situação avisa que falta assinar
    pub fn memPayload_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::CodeEditor,
        value: String,
    ) {
        let Ok(aberto) = jwt::decodificar(&self.memToken.text(ui)) else {
            return;
        };
        let original = serde_json::to_string_pretty(&aberto.payload).unwrap_or_default();
        if value == original {
            return;
        }
        match serde_json::from_str::<serde_json::Value>(&value) {
            Ok(editado) => {
                self.memDatas.set_text(ui, jwt::datas(&editado, agora()));
                self.lblSituacao.set_text(
                    ui,
                    "✎ Payload editado: o token de cima ainda é o antigo. Clique em Assinar para gerar o novo.",
                );
            }
            Err(_) => {
                self.memDatas.set_text(ui, "");
                self.lblSituacao
                    .set_text(ui, "✖ O payload editado não é JSON válido.");
            }
        }
    }

    // O segredo mudou: só confere a assinatura de novo (o payload editado fica)
    pub fn edtSegredo_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Edit,
        _value: String,
    ) {
        self.conferir(ui);
    }
    // #endregion

    // #region Assinar
    // Assina o payload editado e põe o token no campo de cima
    pub fn btnAssinar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        // O erro vai para a situação, à vista (antes o Err do handler não aparecia)
        let segredo = self.edtSegredo.text(ui);
        let indice = usize::try_from(self.cmbAlgoritmo.item_index(ui)).unwrap_or(0);
        let algoritmo = ALGORITMOS.get(indice).copied().unwrap_or("HS256");
        let resultado = if segredo.is_empty() {
            Err("informe o segredo para assinar.".to_string())
        } else {
            jwt::assinar(&self.memPayload.text(ui), algoritmo, &segredo)
        };
        match resultado {
            Ok(token) => {
                self.memToken.set_text(ui, token);
                self.abrir(ui);
                self.lblSituacao
                    .set_text(ui, format!("✔ Token assinado com {algoritmo}"));
            }
            Err(erro) => self
                .lblSituacao
                .set_text(ui, format!("✖ Não assinou: {erro}")),
        }
    }

    // Copia o token
    pub fn btnCopiar_click(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Button,
    ) -> Result<(), String> {
        let token = self.memToken.text(ui);
        self.clpArea.copy_text(ui, token.trim())?;
        crate::compartilhado::avisos::copiado(ui, token.trim());
        Ok(())
    }
    // #endregion

    // #region Auxiliares
    // Abre o token e mostra as partes e as datas; vazio ou inválido limpa tudo
    fn abrir(&self, ui: &mut Ui) {
        let token = self.memToken.text(ui);
        let aberto = match jwt::decodificar(&token) {
            Ok(aberto) => aberto,
            Err(erro) => {
                for editor in [self.memCabecalho, self.memPayload] {
                    editor.set_text(ui, "");
                }
                self.memDatas.set_text(ui, "");
                let vazio = token.trim().is_empty();
                self.lblSituacao.set_text(
                    ui,
                    if vazio {
                        String::new()
                    } else {
                        format!("✖ {erro}")
                    },
                );
                return;
            }
        };
        let agora = agora();
        let bonito = |v: &serde_json::Value| serde_json::to_string_pretty(v).unwrap_or_default();
        let (cabecalho, payload) = (bonito(&aberto.cabecalho), bonito(&aberto.payload));
        crate::compartilhado::realce::sintaxe_segura(
            ui,
            self.memCabecalho.id(),
            "json",
            &cabecalho,
        );
        crate::compartilhado::realce::sintaxe_segura(ui, self.memPayload.id(), "json", &payload);
        self.memCabecalho.set_text(ui, cabecalho);
        self.memPayload.set_text(ui, payload);
        self.memDatas
            .set_text(ui, jwt::datas(&aberto.payload, agora));
        self.conferir(ui);
    }

    // Confere a assinatura do token com o segredo e mostra na situação
    fn conferir(&self, ui: &mut Ui) {
        let token = self.memToken.text(ui);
        if jwt::decodificar(&token).is_err() {
            return;
        }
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

    // #region Tamanho
    // As datas ficam com um terço da largura (entre 240 e 460 px) ao lado do cabeçalho
    pub fn frmJwt_resize(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        if let Some(r) = ui.absolute_rect(self.form.id()) {
            self.memDatas
                .set_width(ui, (r.width as f64 / 3.0).round().clamp(240.0, 460.0));
        }
    }
    // #endregion
}

// Agora em segundos desde 1970
fn agora() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}
