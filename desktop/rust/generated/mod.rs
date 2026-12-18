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
    ui.register_handler("frmIngest.dlgPasta_select", aylis::prelude::instances::form_handler(FrmIngest::dlgPasta_select));
    ui.register_handler("frmIngest.dlgSalvarTexto_select", aylis::prelude::instances::form_handler(FrmIngest::dlgSalvarTexto_select));
    ui.register_handler("frmIngest.dlgSalvarResumo_select", aylis::prelude::instances::form_handler(FrmIngest::dlgSalvarResumo_select));
    ui.register_handler("frmIngest.btnEscolher_click", aylis::prelude::instances::form_handler(FrmIngest::btnEscolher_click));
    ui.register_handler("frmIngest.btnCopiar_click", aylis::prelude::instances::form_handler(FrmIngest::btnCopiar_click));
    ui.register_handler("frmIngest.btnSalvarTexto_click", aylis::prelude::instances::form_handler(FrmIngest::btnSalvarTexto_click));
    ui.register_handler("frmIngest.btnSalvarResumo_click", aylis::prelude::instances::form_handler(FrmIngest::btnSalvarResumo_click));
    ui.register_form_class("frmRtsp", FrmRtsp::bind);
}
