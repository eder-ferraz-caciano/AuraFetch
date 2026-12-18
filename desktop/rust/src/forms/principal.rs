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
/// Título e descrição de cada destino do trilho, na ordem dos itens.
const CABECALHOS: [(&str, &str); 8] = [
    (
        "Diagram",
        "Mapa da arquitetura de um projeto local: pastas, arquivos e dependências",
    ),
    (
        "Ingest",
        "Um texto único do projeto para colar num LLM, com o RESUMO.md",
    ),
    (
        "RTSP",
        "Câmeras IP: vídeo ao vivo, foto, MJPEG, PTZ (ONVIF e Yoosee) e zoom digital",
    ),
    ("Rede", "Ping, porta TCP, DNS e o seu IP público"),
    (
        "Texto e dados",
        "Codificar, hash, JSON ↔ YAML, diff e regex",
    ),
    ("Geradores", "UUID, senhas e QR Code / códigos de barras"),
    ("Validação", "CPF/CNPJ, JWT e expressões cron"),
    (
        "Etiquetas",
        "Editor e prévia de etiquetas ZPL e DPL, com impressão pela rede",
    ),
];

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
            self.mostrar_cabecalho(ui, value);
        }
    }

    // Título e descrição da ferramenta aberta no cabeçalho de cima
    fn mostrar_cabecalho(&self, ui: &mut Ui, indice: i64) {
        let (titulo, descricao) = usize::try_from(indice)
            .ok()
            .and_then(|i| CABECALHOS.get(i).copied())
            .unwrap_or(("", ""));
        self.lblTituloFerramenta.set_text(ui, titulo);
        self.lblDescricaoFerramenta.set_text(ui, descricao);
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
        self.mostrar_cabecalho(ui, self.navFerramentas.item_index(ui).max(0));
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
