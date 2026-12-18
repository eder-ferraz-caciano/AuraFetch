//! Os eventos do form frmPrincipal: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmPrincipal;

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmPrincipal {
    // #region Navegação
    // Mostra a ferramenta escolhida no trilho lateral
    pub fn navFerramentas_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::NavigationRail,
        value: i64,
    ) {
        if value >= 0 {
            self.pilhaFerramentas.set_tab_index(ui, value);
        }
    }
    // #endregion

    // O servidor de QA não ligou: registra no stderr (sem a variável, é o esperado)
    pub fn mcpQa_error(
        &mut self,
        _ui: &mut Ui,
        _sender: crate::generated::McpServer,
        value: String,
    ) {
        eprintln!("aurafetch-qa: {value}");
    }

    // Liga o servidor MCP de QA só quando a variável do token existe (uso de desenvolvimento)
    pub fn frmPrincipal_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        let tem_token = std::env::var("AURAFETCH_QA_TOKEN").is_ok_and(|t| !t.trim().is_empty());
        if tem_token {
            self.mcpQa.set_active(ui, true);
        }
    }

    // Contorno de travamento do Aylis 0.26: esvazia a fila de trabalhos de outras threads (MCP,
    // ui.background) caso um acorde tenha se perdido e deixado `wake_pending` preso. Fila vazia: nada.
    pub fn tmrFilaPosts_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        let rodados = ui.process_posted();
        if rodados > 0 && std::env::var_os("AURAFETCH_DEBUG_FILA").is_some() {
            eprintln!("aurafetch: o vigia rodou {rodados} trabalho(s) que estavam parados na fila");
        }
    }
}
