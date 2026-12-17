//! O que a IDE do Aylis refaz a cada "Gerar código" (não edite): o acesso tipado aos
//! componentes, a struct de cada form e o registro. O código dos forms é seu, em
//! `src/forms/`.

use aylis::prelude::Ui;

pub mod components;
pub use components::*;

#[path = "../src/forms/principal.rs"]
pub mod principal;

#[path = "../src/forms/diagram/diagram.rs"]
pub mod diagram_diagram;

#[path = "../src/forms/ingest/ingest.rs"]
pub mod ingest_ingest;

#[path = "../src/forms/rtsp/rtsp.rs"]
pub mod rtsp_rtsp;

/// Registra as classes dos forms (cada form aberto ganha a instância dele), os handlers e
/// as classes dos pacotes de código.
pub fn register(ui: &mut Ui) {
    ui.register_form_class("frmPrincipal", FrmPrincipal::bind);
    ui.register_handler("frmPrincipal.navFerramentas_change", aylis::prelude::instances::form_handler(FrmPrincipal::navFerramentas_change));
    ui.register_form_class("frmDiagram", FrmDiagram::bind);
    ui.register_handler("frmDiagram.dlgPasta_select", aylis::prelude::instances::form_handler(FrmDiagram::dlgPasta_select));
    ui.register_handler("frmDiagram.btnEscolher_click", aylis::prelude::instances::form_handler(FrmDiagram::btnEscolher_click));
    ui.register_handler("frmDiagram.btnVisaoGeral_click", aylis::prelude::instances::form_handler(FrmDiagram::btnVisaoGeral_click));
    ui.register_handler("frmDiagram.grfDiagrama_node_click", aylis::prelude::instances::form_handler(FrmDiagram::grfDiagrama_node_click));
    ui.register_form_class("frmIngest", FrmIngest::bind);
    ui.register_form_class("frmRtsp", FrmRtsp::bind);
}
