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

#[path = "../src/forms/rede/rede.rs"]
pub mod rede_rede;

#[path = "../src/forms/texto/texto.rs"]
pub mod texto_texto;

#[path = "../src/forms/texto/codificar.rs"]
pub mod texto_codificar;

#[path = "../src/forms/texto/hash.rs"]
pub mod texto_hash;

#[path = "../src/forms/texto/jsonyaml.rs"]
pub mod texto_jsonyaml;

#[path = "../src/forms/texto/diff.rs"]
pub mod texto_diff;

#[path = "../src/forms/texto/regex.rs"]
pub mod texto_regex;

#[path = "../src/forms/geradores/geradores.rs"]
pub mod geradores_geradores;

#[path = "../src/forms/geradores/uuid.rs"]
pub mod geradores_uuid;

#[path = "../src/forms/geradores/senha.rs"]
pub mod geradores_senha;

#[path = "../src/forms/geradores/codigos.rs"]
pub mod geradores_codigos;

#[path = "../src/forms/validacao/validacao.rs"]
pub mod validacao_validacao;

#[path = "../src/forms/validacao/documentos.rs"]
pub mod validacao_documentos;

#[path = "../src/forms/validacao/jwt.rs"]
pub mod validacao_jwt;

#[path = "../src/forms/validacao/cron.rs"]
pub mod validacao_cron;

#[path = "../src/forms/etiquetas/etiquetas.rs"]
pub mod etiquetas_etiquetas;

#[path = "../src/forms/http/http.rs"]
pub mod http_http;

#[path = "../src/forms/etiquetas/zpldpl.rs"]
pub mod etiquetas_zpldpl;

#[path = "../src/forms/banco/banco.rs"]
pub mod banco_banco;

#[path = "../src/forms/fluxos/fluxos.rs"]
pub mod fluxos_fluxos;

#[path = "../src/forms/testes_api/testes_api.rs"]
pub mod testes_api_testes_api;

/// Registra as classes dos forms (cada form aberto ganha a instância dele), os handlers e
/// as classes dos pacotes de código.
pub fn register(ui: &mut Ui) {
    ui.register_form_class("frmPrincipal", FrmPrincipal::bind);
    ui.register_handler("frmPrincipal.frmPrincipal_show", aylis::prelude::instances::form_handler(FrmPrincipal::frmPrincipal_show));
    ui.register_handler("frmPrincipal.frmPrincipal_close", aylis::prelude::instances::form_handler(FrmPrincipal::frmPrincipal_close));
    ui.register_handler("frmPrincipal.frmPrincipal_closeQuery", aylis::prelude::instances::form_handler(FrmPrincipal::frmPrincipal_closeQuery));
    ui.register_handler("frmPrincipal.frmPrincipal_keyDown", aylis::prelude::instances::form_handler(FrmPrincipal::frmPrincipal_keyDown));
    ui.register_handler("frmPrincipal.tmrJanela_timer", aylis::prelude::instances::form_handler(FrmPrincipal::tmrJanela_timer));
    ui.register_handler("frmPrincipal.tmrErros_timer", aylis::prelude::instances::form_handler(FrmPrincipal::tmrErros_timer));
    ui.register_handler("frmPrincipal.tmrAvisos_timer", aylis::prelude::instances::form_handler(FrmPrincipal::tmrAvisos_timer));
    ui.register_handler("frmPrincipal.mcpQa_result", aylis::prelude::instances::form_handler(FrmPrincipal::mcpQa_result));
    ui.register_handler("frmPrincipal.mcpQa_error", aylis::prelude::instances::form_handler(FrmPrincipal::mcpQa_error));
    ui.register_handler("frmPrincipal.mcpQaCaptura_execute", aylis::prelude::instances::form_handler(FrmPrincipal::mcpQaCaptura_execute));
    ui.register_handler("frmPrincipal.mcpQaAvisos_execute", aylis::prelude::instances::form_handler(FrmPrincipal::mcpQaAvisos_execute));
    ui.register_handler("frmPrincipal.mcpQaFoco_execute", aylis::prelude::instances::form_handler(FrmPrincipal::mcpQaFoco_execute));
    ui.register_handler("frmPrincipal.mcpQaNos_execute", aylis::prelude::instances::form_handler(FrmPrincipal::mcpQaNos_execute));
    ui.register_handler("frmPrincipal.mcpQaAbrirNo_execute", aylis::prelude::instances::form_handler(FrmPrincipal::mcpQaAbrirNo_execute));
    ui.register_handler("frmPrincipal.mcpQaFluxos_execute", aylis::prelude::instances::form_handler(FrmPrincipal::mcpQaFluxos_execute));
    ui.register_handler("frmPrincipal.navFerramentas_change", aylis::prelude::instances::form_handler(FrmPrincipal::navFerramentas_change));
    ui.register_handler("frmPrincipal.navFerramentas_enter", aylis::prelude::instances::form_handler(FrmPrincipal::navFerramentas_enter));
    ui.register_handler("frmPrincipal.btnTema_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnTema_click));
    ui.register_handler("frmPrincipal.cmdPaleta_select", aylis::prelude::instances::form_handler(FrmPrincipal::cmdPaleta_select));
    ui.register_handler("frmPrincipal.btnFecharAjuda_click", aylis::prelude::instances::form_handler(FrmPrincipal::btnFecharAjuda_click));
    ui.register_handler("frmPrincipal.evtAplicativo_session_end", aylis::prelude::instances::form_handler(FrmPrincipal::evtAplicativo_session_end));
    ui.register_form_class("frmDiagram", FrmDiagram::bind);
    ui.register_handler("frmDiagram.frmDiagram_keyDown", aylis::prelude::instances::form_handler(FrmDiagram::frmDiagram_keyDown));
    ui.register_handler("frmDiagram.frmDiagram_navigate", aylis::prelude::instances::form_handler(FrmDiagram::frmDiagram_navigate));
    ui.register_handler("frmDiagram.tmrProgresso_timer", aylis::prelude::instances::form_handler(FrmDiagram::tmrProgresso_timer));
    ui.register_handler("frmDiagram.dlgPasta_select", aylis::prelude::instances::form_handler(FrmDiagram::dlgPasta_select));
    ui.register_handler("frmDiagram.dlgExportar_select", aylis::prelude::instances::form_handler(FrmDiagram::dlgExportar_select));
    ui.register_handler("frmDiagram.btnEscolher_click", aylis::prelude::instances::form_handler(FrmDiagram::btnEscolher_click));
    ui.register_handler("frmDiagram.btnVoltar_click", aylis::prelude::instances::form_handler(FrmDiagram::btnVoltar_click));
    ui.register_handler("frmDiagram.btnAvancar_click", aylis::prelude::instances::form_handler(FrmDiagram::btnAvancar_click));
    ui.register_handler("frmDiagram.btnVisaoGeral_click", aylis::prelude::instances::form_handler(FrmDiagram::btnVisaoGeral_click));
    ui.register_handler("frmDiagram.edtFiltro_change", aylis::prelude::instances::form_handler(FrmDiagram::edtFiltro_change));
    ui.register_handler("frmDiagram.btnPng_click", aylis::prelude::instances::form_handler(FrmDiagram::btnPng_click));
    ui.register_handler("frmDiagram.btnSvg_click", aylis::prelude::instances::form_handler(FrmDiagram::btnSvg_click));
    ui.register_handler("frmDiagram.edtCaminho_keyDown", aylis::prelude::instances::form_handler(FrmDiagram::edtCaminho_keyDown));
    ui.register_handler("frmDiagram.btnAbrirCaminho_click", aylis::prelude::instances::form_handler(FrmDiagram::btnAbrirCaminho_click));
    ui.register_handler("frmDiagram.btnCancelar_click", aylis::prelude::instances::form_handler(FrmDiagram::btnCancelar_click));
    ui.register_handler("frmDiagram.estVazio_action", aylis::prelude::instances::form_handler(FrmDiagram::estVazio_action));
    ui.register_handler("frmDiagram.grfDiagrama_node_click", aylis::prelude::instances::form_handler(FrmDiagram::grfDiagrama_node_click));
    ui.register_handler("frmDiagram.estFiltroVazio_action", aylis::prelude::instances::form_handler(FrmDiagram::estFiltroVazio_action));
    ui.register_form_class("frmIngest", FrmIngest::bind);
    ui.register_handler("frmIngest.frmIngest_show", aylis::prelude::instances::form_handler(FrmIngest::frmIngest_show));
    ui.register_handler("frmIngest.tmrProgresso_timer", aylis::prelude::instances::form_handler(FrmIngest::tmrProgresso_timer));
    ui.register_handler("frmIngest.dlgPasta_select", aylis::prelude::instances::form_handler(FrmIngest::dlgPasta_select));
    ui.register_handler("frmIngest.dlgSalvarTexto_select", aylis::prelude::instances::form_handler(FrmIngest::dlgSalvarTexto_select));
    ui.register_handler("frmIngest.dlgSalvarResumo_select", aylis::prelude::instances::form_handler(FrmIngest::dlgSalvarResumo_select));
    ui.register_handler("frmIngest.btnEscolher_click", aylis::prelude::instances::form_handler(FrmIngest::btnEscolher_click));
    ui.register_handler("frmIngest.btnCopiar_click", aylis::prelude::instances::form_handler(FrmIngest::btnCopiar_click));
    ui.register_handler("frmIngest.btnSalvarTexto_click", aylis::prelude::instances::form_handler(FrmIngest::btnSalvarTexto_click));
    ui.register_handler("frmIngest.btnSalvarResumo_click", aylis::prelude::instances::form_handler(FrmIngest::btnSalvarResumo_click));
    ui.register_handler("frmIngest.edtCaminho_keyDown", aylis::prelude::instances::form_handler(FrmIngest::edtCaminho_keyDown));
    ui.register_handler("frmIngest.btnAbrirCaminho_click", aylis::prelude::instances::form_handler(FrmIngest::btnAbrirCaminho_click));
    ui.register_handler("frmIngest.btnCancelar_click", aylis::prelude::instances::form_handler(FrmIngest::btnCancelar_click));
    ui.register_handler("frmIngest.estVazio_action", aylis::prelude::instances::form_handler(FrmIngest::estVazio_action));
    ui.register_form_class("frmRtsp", FrmRtsp::bind);
    ui.register_handler("frmRtsp.frmRtsp_show", aylis::prelude::instances::form_handler(FrmRtsp::frmRtsp_show));
    ui.register_handler("frmRtsp.frmRtsp_resize", aylis::prelude::instances::form_handler(FrmRtsp::frmRtsp_resize));
    ui.register_handler("frmRtsp.tmrVigia_timer", aylis::prelude::instances::form_handler(FrmRtsp::tmrVigia_timer));
    ui.register_handler("frmRtsp.tmrAoVivo_timer", aylis::prelude::instances::form_handler(FrmRtsp::tmrAoVivo_timer));
    ui.register_handler("frmRtsp.dlgSalvarFoto_select", aylis::prelude::instances::form_handler(FrmRtsp::dlgSalvarFoto_select));
    ui.register_handler("frmRtsp.edtUrl_change", aylis::prelude::instances::form_handler(FrmRtsp::edtUrl_change));
    ui.register_handler("frmRtsp.edtUrl_keyDown", aylis::prelude::instances::form_handler(FrmRtsp::edtUrl_keyDown));
    ui.register_handler("frmRtsp.btnAoVivo_click", aylis::prelude::instances::form_handler(FrmRtsp::btnAoVivo_click));
    ui.register_handler("frmRtsp.btnTestar_click", aylis::prelude::instances::form_handler(FrmRtsp::btnTestar_click));
    ui.register_handler("frmRtsp.chkDetectar_change", aylis::prelude::instances::form_handler(FrmRtsp::chkDetectar_change));
    ui.register_handler("frmRtsp.filtroDeteccao_change", aylis::prelude::instances::form_handler(FrmRtsp::filtroDeteccao_change));
    ui.register_handler("frmRtsp.trkConfianca_change", aylis::prelude::instances::form_handler(FrmRtsp::trkConfianca_change));
    ui.register_handler("frmRtsp.btnZona_click", aylis::prelude::instances::form_handler(FrmRtsp::btnZona_click));
    ui.register_handler("frmRtsp.btnApagarZonas_click", aylis::prelude::instances::form_handler(FrmRtsp::btnApagarZonas_click));
    ui.register_handler("frmRtsp.btnAbrirEventos_click", aylis::prelude::instances::form_handler(FrmRtsp::btnAbrirEventos_click));
    ui.register_handler("frmRtsp.btnApagarAlertas_click", aylis::prelude::instances::form_handler(FrmRtsp::btnApagarAlertas_click));
    ui.register_handler("frmRtsp.lstAlertas_change", aylis::prelude::instances::form_handler(FrmRtsp::lstAlertas_change));
    ui.register_handler("frmRtsp.btnDescobrir_click", aylis::prelude::instances::form_handler(FrmRtsp::btnDescobrir_click));
    ui.register_handler("frmRtsp.btnPtz_pointer_down", aylis::prelude::instances::form_handler(FrmRtsp::btnPtz_pointer_down));
    ui.register_handler("frmRtsp.btnPtz_pointer_up", aylis::prelude::instances::form_handler(FrmRtsp::btnPtz_pointer_up));
    ui.register_handler("frmRtsp.btnPtzParar_click", aylis::prelude::instances::form_handler(FrmRtsp::btnPtzParar_click));
    ui.register_handler("frmRtsp.chkSom_change", aylis::prelude::instances::form_handler(FrmRtsp::chkSom_change));
    ui.register_handler("frmRtsp.cmbSalvas_change", aylis::prelude::instances::form_handler(FrmRtsp::cmbSalvas_change));
    ui.register_handler("frmRtsp.btnSalvar_click", aylis::prelude::instances::form_handler(FrmRtsp::btnSalvar_click));
    ui.register_handler("frmRtsp.btnRemover_click", aylis::prelude::instances::form_handler(FrmRtsp::btnRemover_click));
    ui.register_handler("frmRtsp.btnFoto_click", aylis::prelude::instances::form_handler(FrmRtsp::btnFoto_click));
    ui.register_handler("frmRtsp.btnMjpeg_click", aylis::prelude::instances::form_handler(FrmRtsp::btnMjpeg_click));
    ui.register_handler("frmRtsp.btnSalvarFoto_click", aylis::prelude::instances::form_handler(FrmRtsp::btnSalvarFoto_click));
    ui.register_handler("frmRtsp.trkZoom_change", aylis::prelude::instances::form_handler(FrmRtsp::trkZoom_change));
    ui.register_handler("frmRtsp.cmbQualidade_change", aylis::prelude::instances::form_handler(FrmRtsp::cmbQualidade_change));
    ui.register_handler("frmRtsp.btnFotoVideo_click", aylis::prelude::instances::form_handler(FrmRtsp::btnFotoVideo_click));
    ui.register_handler("frmRtsp.pnlVideo_resize", aylis::prelude::instances::form_handler(FrmRtsp::pnlVideo_resize));
    ui.register_handler("frmRtsp.vidCamera_ready", aylis::prelude::instances::form_handler(FrmRtsp::vidCamera_ready));
    ui.register_handler("frmRtsp.vidCamera_error", aylis::prelude::instances::form_handler(FrmRtsp::vidCamera_error));
    ui.register_handler("frmRtsp.vidCamera_pointer_down", aylis::prelude::instances::form_handler(FrmRtsp::vidCamera_pointer_down));
    ui.register_handler("frmRtsp.tmrDeteccao_timer", aylis::prelude::instances::form_handler(FrmRtsp::tmrDeteccao_timer));
    ui.register_handler("frmRtsp.tmrProgresso_timer", aylis::prelude::instances::form_handler(FrmRtsp::tmrProgresso_timer));
    ui.register_form_class("frmRede", FrmRede::bind);
    ui.register_handler("frmRede.frmRede_show", aylis::prelude::instances::form_handler(FrmRede::frmRede_show));
    ui.register_handler("frmRede.edtHost_keyDown", aylis::prelude::instances::form_handler(FrmRede::edtHost_keyDown));
    ui.register_handler("frmRede.btnPing_click", aylis::prelude::instances::form_handler(FrmRede::btnPing_click));
    ui.register_handler("frmRede.edtPorta_keyDown", aylis::prelude::instances::form_handler(FrmRede::edtPorta_keyDown));
    ui.register_handler("frmRede.btnPorta_click", aylis::prelude::instances::form_handler(FrmRede::btnPorta_click));
    ui.register_handler("frmRede.btnDns_click", aylis::prelude::instances::form_handler(FrmRede::btnDns_click));
    ui.register_handler("frmRede.btnMeuIp_click", aylis::prelude::instances::form_handler(FrmRede::btnMeuIp_click));
    ui.register_handler("frmRede.memResultado_change", aylis::prelude::instances::form_handler(FrmRede::memResultado_change));
    ui.register_form_class("frmTexto", FrmTexto::bind);
    ui.register_form_class("frmCodificar", FrmCodificar::bind);
    ui.register_handler("frmCodificar.cmbFormato_change", aylis::prelude::instances::form_handler(FrmCodificar::cmbFormato_change));
    ui.register_handler("frmCodificar.cmbSentido_change", aylis::prelude::instances::form_handler(FrmCodificar::cmbSentido_change));
    ui.register_handler("frmCodificar.btnInverter_click", aylis::prelude::instances::form_handler(FrmCodificar::btnInverter_click));
    ui.register_handler("frmCodificar.btnCopiar_click", aylis::prelude::instances::form_handler(FrmCodificar::btnCopiar_click));
    ui.register_handler("frmCodificar.memSaida_change", aylis::prelude::instances::form_handler(FrmCodificar::memSaida_change));
    ui.register_handler("frmCodificar.memEntrada_change", aylis::prelude::instances::form_handler(FrmCodificar::memEntrada_change));
    ui.register_form_class("frmHash", FrmHash::bind);
    ui.register_handler("frmHash.dlgArquivo_select", aylis::prelude::instances::form_handler(FrmHash::dlgArquivo_select));
    ui.register_handler("frmHash.edtSalt_change", aylis::prelude::instances::form_handler(FrmHash::edtSalt_change));
    ui.register_handler("frmHash.btnArquivo_click", aylis::prelude::instances::form_handler(FrmHash::btnArquivo_click));
    ui.register_handler("frmHash.btnCopiar_click", aylis::prelude::instances::form_handler(FrmHash::btnCopiar_click));
    ui.register_handler("frmHash.memHashes_change", aylis::prelude::instances::form_handler(FrmHash::memHashes_change));
    ui.register_handler("frmHash.memTexto_change", aylis::prelude::instances::form_handler(FrmHash::memTexto_change));
    ui.register_form_class("frmJsonYaml", FrmJsonYaml::bind);
    ui.register_handler("frmJsonYaml.frmJsonYaml_resize", aylis::prelude::instances::form_handler(FrmJsonYaml::frmJsonYaml_resize));
    ui.register_handler("frmJsonYaml.cmbOperacao_change", aylis::prelude::instances::form_handler(FrmJsonYaml::cmbOperacao_change));
    ui.register_handler("frmJsonYaml.btnCopiar_click", aylis::prelude::instances::form_handler(FrmJsonYaml::btnCopiar_click));
    ui.register_handler("frmJsonYaml.memEntrada_change", aylis::prelude::instances::form_handler(FrmJsonYaml::memEntrada_change));
    ui.register_form_class("frmDiff", FrmDiff::bind);
    ui.register_handler("frmDiff.frmDiff_resize", aylis::prelude::instances::form_handler(FrmDiff::frmDiff_resize));
    ui.register_handler("frmDiff.chkEspacos_change", aylis::prelude::instances::form_handler(FrmDiff::chkEspacos_change));
    ui.register_handler("frmDiff.btnCopiar_click", aylis::prelude::instances::form_handler(FrmDiff::btnCopiar_click));
    ui.register_handler("frmDiff.memTexto_change", aylis::prelude::instances::form_handler(FrmDiff::memTexto_change));
    ui.register_handler("frmDiff.memDiferenca_change", aylis::prelude::instances::form_handler(FrmDiff::memDiferenca_change));
    ui.register_form_class("frmRegex", FrmRegex::bind);
    ui.register_handler("frmRegex.frmRegex_resize", aylis::prelude::instances::form_handler(FrmRegex::frmRegex_resize));
    ui.register_handler("frmRegex.campo_change", aylis::prelude::instances::form_handler(FrmRegex::campo_change));
    ui.register_handler("frmRegex.flag_change", aylis::prelude::instances::form_handler(FrmRegex::flag_change));
    ui.register_handler("frmRegex.memTexto_change", aylis::prelude::instances::form_handler(FrmRegex::memTexto_change));
    ui.register_form_class("frmGeradores", FrmGeradores::bind);
    ui.register_handler("frmGeradores.frmGeradores_show", aylis::prelude::instances::form_handler(FrmGeradores::frmGeradores_show));
    ui.register_handler("frmGeradores.abaUuid_show", aylis::prelude::instances::form_handler(FrmGeradores::abaUuid_show));
    ui.register_handler("frmGeradores.abaSenha_show", aylis::prelude::instances::form_handler(FrmGeradores::abaSenha_show));
    ui.register_form_class("frmUuid", FrmUuid::bind);
    ui.register_handler("frmUuid.cmbVersao_change", aylis::prelude::instances::form_handler(FrmUuid::cmbVersao_change));
    ui.register_handler("frmUuid.nbxQuantidade_change", aylis::prelude::instances::form_handler(FrmUuid::nbxQuantidade_change));
    ui.register_handler("frmUuid.formato_change", aylis::prelude::instances::form_handler(FrmUuid::formato_change));
    ui.register_handler("frmUuid.btnGerar_click", aylis::prelude::instances::form_handler(FrmUuid::btnGerar_click));
    ui.register_handler("frmUuid.btnCopiar_click", aylis::prelude::instances::form_handler(FrmUuid::btnCopiar_click));
    ui.register_form_class("frmSenha", FrmSenha::bind);
    ui.register_handler("frmSenha.frmSenha_show", aylis::prelude::instances::form_handler(FrmSenha::frmSenha_show));
    ui.register_handler("frmSenha.opcao_change", aylis::prelude::instances::form_handler(FrmSenha::opcao_change));
    ui.register_handler("frmSenha.nbxTamanho_change", aylis::prelude::instances::form_handler(FrmSenha::nbxTamanho_change));
    ui.register_handler("frmSenha.btnGerar_click", aylis::prelude::instances::form_handler(FrmSenha::btnGerar_click));
    ui.register_handler("frmSenha.btnCopiar_click", aylis::prelude::instances::form_handler(FrmSenha::btnCopiar_click));
    ui.register_form_class("frmCodigos", FrmCodigos::bind);
    ui.register_handler("frmCodigos.dlgSalvar_select", aylis::prelude::instances::form_handler(FrmCodigos::dlgSalvar_select));
    ui.register_handler("frmCodigos.dlgPasta_select", aylis::prelude::instances::form_handler(FrmCodigos::dlgPasta_select));
    ui.register_handler("frmCodigos.cmbFormato_change", aylis::prelude::instances::form_handler(FrmCodigos::cmbFormato_change));
    ui.register_handler("frmCodigos.cmbCorrecao_change", aylis::prelude::instances::form_handler(FrmCodigos::cmbCorrecao_change));
    ui.register_handler("frmCodigos.btnSalvar_click", aylis::prelude::instances::form_handler(FrmCodigos::btnSalvar_click));
    ui.register_handler("frmCodigos.btnSalvarLote_click", aylis::prelude::instances::form_handler(FrmCodigos::btnSalvarLote_click));
    ui.register_handler("frmCodigos.memLote_change", aylis::prelude::instances::form_handler(FrmCodigos::memLote_change));
    ui.register_handler("frmCodigos.lstLinhas_change", aylis::prelude::instances::form_handler(FrmCodigos::lstLinhas_change));
    ui.register_form_class("frmValidacao", FrmValidacao::bind);
    ui.register_form_class("frmDocumentos", FrmDocumentos::bind);
    ui.register_handler("frmDocumentos.btnGerarCpf_click", aylis::prelude::instances::form_handler(FrmDocumentos::btnGerarCpf_click));
    ui.register_handler("frmDocumentos.btnGerarCnpj_click", aylis::prelude::instances::form_handler(FrmDocumentos::btnGerarCnpj_click));
    ui.register_handler("frmDocumentos.btnCopiar_click", aylis::prelude::instances::form_handler(FrmDocumentos::btnCopiar_click));
    ui.register_handler("frmDocumentos.memDocumentos_change", aylis::prelude::instances::form_handler(FrmDocumentos::memDocumentos_change));
    ui.register_handler("frmDocumentos.memResultado_change", aylis::prelude::instances::form_handler(FrmDocumentos::memResultado_change));
    ui.register_form_class("frmJwt", FrmJwt::bind);
    ui.register_handler("frmJwt.frmJwt_resize", aylis::prelude::instances::form_handler(FrmJwt::frmJwt_resize));
    ui.register_handler("frmJwt.memToken_change", aylis::prelude::instances::form_handler(FrmJwt::memToken_change));
    ui.register_handler("frmJwt.edtSegredo_change", aylis::prelude::instances::form_handler(FrmJwt::edtSegredo_change));
    ui.register_handler("frmJwt.btnAssinar_click", aylis::prelude::instances::form_handler(FrmJwt::btnAssinar_click));
    ui.register_handler("frmJwt.btnCopiar_click", aylis::prelude::instances::form_handler(FrmJwt::btnCopiar_click));
    ui.register_handler("frmJwt.memPayload_change", aylis::prelude::instances::form_handler(FrmJwt::memPayload_change));
    ui.register_form_class("frmCron", FrmCron::bind);
    ui.register_handler("frmCron.edtExpressao_change", aylis::prelude::instances::form_handler(FrmCron::edtExpressao_change));
    ui.register_handler("frmCron.cmbAtalhos_change", aylis::prelude::instances::form_handler(FrmCron::cmbAtalhos_change));
    ui.register_handler("frmCron.btnCopiar_click", aylis::prelude::instances::form_handler(FrmCron::btnCopiar_click));
    ui.register_form_class("frmEtiquetas", FrmEtiquetas::bind);
    ui.register_form_class("frmHttp", FrmHttp::bind);
    ui.register_handler("frmHttp.frmHttp_show", aylis::prelude::instances::form_handler(FrmHttp::frmHttp_show));
    ui.register_handler("frmHttp.frmHttp_resize", aylis::prelude::instances::form_handler(FrmHttp::frmHttp_resize));
    ui.register_handler("frmHttp.tmrWs_timer", aylis::prelude::instances::form_handler(FrmHttp::tmrWs_timer));
    ui.register_handler("frmHttp.dlgImportar_select", aylis::prelude::instances::form_handler(FrmHttp::dlgImportar_select));
    ui.register_handler("frmHttp.dlgExportar_select", aylis::prelude::instances::form_handler(FrmHttp::dlgExportar_select));
    ui.register_handler("frmHttp.tmrGravar_timer", aylis::prelude::instances::form_handler(FrmHttp::tmrGravar_timer));
    ui.register_handler("frmHttp.dlgArquivo_select", aylis::prelude::instances::form_handler(FrmHttp::dlgArquivo_select));
    ui.register_handler("frmHttp.dlgSalvarResposta_select", aylis::prelude::instances::form_handler(FrmHttp::dlgSalvarResposta_select));
    ui.register_handler("frmHttp.btnNovaRequisicao_click", aylis::prelude::instances::form_handler(FrmHttp::btnNovaRequisicao_click));
    ui.register_handler("frmHttp.btnNovaPasta_click", aylis::prelude::instances::form_handler(FrmHttp::btnNovaPasta_click));
    ui.register_handler("frmHttp.btnDuplicar_click", aylis::prelude::instances::form_handler(FrmHttp::btnDuplicar_click));
    ui.register_handler("frmHttp.btnExcluir_click", aylis::prelude::instances::form_handler(FrmHttp::btnExcluir_click));
    ui.register_handler("frmHttp.btnMenuItem_click", aylis::prelude::instances::form_handler(FrmHttp::btnMenuItem_click));
    ui.register_handler("frmHttp.btnColarCurl_click", aylis::prelude::instances::form_handler(FrmHttp::btnColarCurl_click));
    ui.register_handler("frmHttp.btnImportar_click", aylis::prelude::instances::form_handler(FrmHttp::btnImportar_click));
    ui.register_handler("frmHttp.btnExportar_click", aylis::prelude::instances::form_handler(FrmHttp::btnExportar_click));
    ui.register_handler("frmHttp.btnTemplateCrud_click", aylis::prelude::instances::form_handler(FrmHttp::btnTemplateCrud_click));
    ui.register_handler("frmHttp.cmbAmbiente_change", aylis::prelude::instances::form_handler(FrmHttp::cmbAmbiente_change));
    ui.register_handler("frmHttp.edtBusca_change", aylis::prelude::instances::form_handler(FrmHttp::edtBusca_change));
    ui.register_handler("frmHttp.edtRenomear_keyDown", aylis::prelude::instances::form_handler(FrmHttp::edtRenomear_keyDown));
    ui.register_handler("frmHttp.edtRenomear_exit", aylis::prelude::instances::form_handler(FrmHttp::edtRenomear_exit));
    ui.register_handler("frmHttp.trvColecao_change", aylis::prelude::instances::form_handler(FrmHttp::trvColecao_change));
    ui.register_handler("frmHttp.trvColecao_expand", aylis::prelude::instances::form_handler(FrmHttp::trvColecao_expand));
    ui.register_handler("frmHttp.trvColecao_collapse", aylis::prelude::instances::form_handler(FrmHttp::trvColecao_collapse));
    ui.register_handler("frmHttp.trvColecao_keyDown", aylis::prelude::instances::form_handler(FrmHttp::trvColecao_keyDown));
    ui.register_handler("frmHttp.trvColecao_pointerDown", aylis::prelude::instances::form_handler(FrmHttp::trvColecao_pointerDown));
    ui.register_handler("frmHttp.trvColecao_pointerMove", aylis::prelude::instances::form_handler(FrmHttp::trvColecao_pointerMove));
    ui.register_handler("frmHttp.trvColecao_pointerUp", aylis::prelude::instances::form_handler(FrmHttp::trvColecao_pointerUp));
    ui.register_handler("frmHttp.trvColecao_dblClick", aylis::prelude::instances::form_handler(FrmHttp::trvColecao_dblClick));
    ui.register_handler("frmHttp.btnConfirmaNao_click", aylis::prelude::instances::form_handler(FrmHttp::btnConfirmaNao_click));
    ui.register_handler("frmHttp.btnConfirma_keyDown", aylis::prelude::instances::form_handler(FrmHttp::btnConfirma_keyDown));
    ui.register_handler("frmHttp.btnConfirmaSim_click", aylis::prelude::instances::form_handler(FrmHttp::btnConfirmaSim_click));
    ui.register_handler("frmHttp.btnCurlFechar_click", aylis::prelude::instances::form_handler(FrmHttp::btnCurlFechar_click));
    ui.register_handler("frmHttp.btnCurlCriar_click", aylis::prelude::instances::form_handler(FrmHttp::btnCurlCriar_click));
    ui.register_handler("frmHttp.memCurl_keyDown", aylis::prelude::instances::form_handler(FrmHttp::memCurl_keyDown));
    ui.register_handler("frmHttp.cmbAmbienteReq_change", aylis::prelude::instances::form_handler(FrmHttp::cmbAmbienteReq_change));
    ui.register_handler("frmHttp.edtNome_change", aylis::prelude::instances::form_handler(FrmHttp::edtNome_change));
    ui.register_handler("frmHttp.cmbMetodo_change", aylis::prelude::instances::form_handler(FrmHttp::cmbMetodo_change));
    ui.register_handler("frmHttp.edtUrl_change", aylis::prelude::instances::form_handler(FrmHttp::edtUrl_change));
    ui.register_handler("frmHttp.edtUrl_keyDown", aylis::prelude::instances::form_handler(FrmHttp::edtUrl_keyDown));
    ui.register_handler("frmHttp.btnEnviar_click", aylis::prelude::instances::form_handler(FrmHttp::btnEnviar_click));
    ui.register_handler("frmHttp.memParams_change", aylis::prelude::instances::form_handler(FrmHttp::memParams_change));
    ui.register_handler("frmHttp.memParams_completeRequest", aylis::prelude::instances::form_handler(FrmHttp::memParams_completeRequest));
    ui.register_handler("frmHttp.memParams_suggest", aylis::prelude::instances::form_handler(FrmHttp::memParams_suggest));
    ui.register_handler("frmHttp.memHeaders_change", aylis::prelude::instances::form_handler(FrmHttp::memHeaders_change));
    ui.register_handler("frmHttp.memHeaders_completeRequest", aylis::prelude::instances::form_handler(FrmHttp::memHeaders_completeRequest));
    ui.register_handler("frmHttp.memHeaders_suggest", aylis::prelude::instances::form_handler(FrmHttp::memHeaders_suggest));
    ui.register_handler("frmHttp.cmbAuth_change", aylis::prelude::instances::form_handler(FrmHttp::cmbAuth_change));
    ui.register_handler("frmHttp.cmbApiKeyOnde_change", aylis::prelude::instances::form_handler(FrmHttp::cmbApiKeyOnde_change));
    ui.register_handler("frmHttp.edtAuth1_change", aylis::prelude::instances::form_handler(FrmHttp::edtAuth1_change));
    ui.register_handler("frmHttp.edtAuth2_change", aylis::prelude::instances::form_handler(FrmHttp::edtAuth2_change));
    ui.register_handler("frmHttp.edtOAuthUrl_change", aylis::prelude::instances::form_handler(FrmHttp::edtOAuthUrl_change));
    ui.register_handler("frmHttp.btnObterToken_click", aylis::prelude::instances::form_handler(FrmHttp::btnObterToken_click));
    ui.register_handler("frmHttp.edtOAuthId_change", aylis::prelude::instances::form_handler(FrmHttp::edtOAuthId_change));
    ui.register_handler("frmHttp.edtOAuthSegredo_change", aylis::prelude::instances::form_handler(FrmHttp::edtOAuthSegredo_change));
    ui.register_handler("frmHttp.edtOAuthEscopo_change", aylis::prelude::instances::form_handler(FrmHttp::edtOAuthEscopo_change));
    ui.register_handler("frmHttp.cmbCorpo_change", aylis::prelude::instances::form_handler(FrmHttp::cmbCorpo_change));
    ui.register_handler("frmHttp.btnArquivo_click", aylis::prelude::instances::form_handler(FrmHttp::btnArquivo_click));
    ui.register_handler("frmHttp.memGraphqlVariaveis_change", aylis::prelude::instances::form_handler(FrmHttp::memGraphqlVariaveis_change));
    ui.register_handler("frmHttp.memGraphqlVariaveis_completeRequest", aylis::prelude::instances::form_handler(FrmHttp::memGraphqlVariaveis_completeRequest));
    ui.register_handler("frmHttp.memGraphqlVariaveis_suggest", aylis::prelude::instances::form_handler(FrmHttp::memGraphqlVariaveis_suggest));
    ui.register_handler("frmHttp.memCorpo_change", aylis::prelude::instances::form_handler(FrmHttp::memCorpo_change));
    ui.register_handler("frmHttp.memCorpo_completeRequest", aylis::prelude::instances::form_handler(FrmHttp::memCorpo_completeRequest));
    ui.register_handler("frmHttp.memCorpo_suggest", aylis::prelude::instances::form_handler(FrmHttp::memCorpo_suggest));
    ui.register_handler("frmHttp.memTestes_change", aylis::prelude::instances::form_handler(FrmHttp::memTestes_change));
    ui.register_handler("frmHttp.memTestes_completeRequest", aylis::prelude::instances::form_handler(FrmHttp::memTestes_completeRequest));
    ui.register_handler("frmHttp.memTestes_suggest", aylis::prelude::instances::form_handler(FrmHttp::memTestes_suggest));
    ui.register_handler("frmHttp.cmbExemplo_change", aylis::prelude::instances::form_handler(FrmHttp::cmbExemplo_change));
    ui.register_handler("frmHttp.btnLigarScripts_click", aylis::prelude::instances::form_handler(FrmHttp::btnLigarScripts_click));
    ui.register_handler("frmHttp.memPre_change", aylis::prelude::instances::form_handler(FrmHttp::memPre_change));
    ui.register_handler("frmHttp.memPos_change", aylis::prelude::instances::form_handler(FrmHttp::memPos_change));
    ui.register_handler("frmHttp.nbxTimeout_change", aylis::prelude::instances::form_handler(FrmHttp::nbxTimeout_change));
    ui.register_handler("frmHttp.chkRedirecionar_change", aylis::prelude::instances::form_handler(FrmHttp::chkRedirecionar_change));
    ui.register_handler("frmHttp.nbxMaxRedir_change", aylis::prelude::instances::form_handler(FrmHttp::nbxMaxRedir_change));
    ui.register_handler("frmHttp.chkTlsInseguro_change", aylis::prelude::instances::form_handler(FrmHttp::chkTlsInseguro_change));
    ui.register_handler("frmHttp.chkCookies_change", aylis::prelude::instances::form_handler(FrmHttp::chkCookies_change));
    ui.register_handler("frmHttp.edtProxy_change", aylis::prelude::instances::form_handler(FrmHttp::edtProxy_change));
    ui.register_handler("frmHttp.btnRepetir_click", aylis::prelude::instances::form_handler(FrmHttp::btnRepetir_click));
    ui.register_handler("frmHttp.btnSalvarResposta_click", aylis::prelude::instances::form_handler(FrmHttp::btnSalvarResposta_click));
    ui.register_handler("frmHttp.btnCopiarResposta_click", aylis::prelude::instances::form_handler(FrmHttp::btnCopiarResposta_click));
    ui.register_handler("frmHttp.btnVirarTeste_click", aylis::prelude::instances::form_handler(FrmHttp::btnVirarTeste_click));
    ui.register_handler("frmHttp.btnBaixar_click", aylis::prelude::instances::form_handler(FrmHttp::btnBaixar_click));
    ui.register_handler("frmHttp.btnAbrirResposta_click", aylis::prelude::instances::form_handler(FrmHttp::btnAbrirResposta_click));
    ui.register_handler("frmHttp.cmbVisao_change", aylis::prelude::instances::form_handler(FrmHttp::cmbVisao_change));
    ui.register_handler("frmHttp.tabResposta_change", aylis::prelude::instances::form_handler(FrmHttp::tabResposta_change));
    ui.register_handler("frmHttp.estResposta_action", aylis::prelude::instances::form_handler(FrmHttp::estResposta_action));
    ui.register_handler("frmHttp.btnLimparConsole_click", aylis::prelude::instances::form_handler(FrmHttp::btnLimparConsole_click));
    ui.register_handler("frmHttp.btnCopiarConsole_click", aylis::prelude::instances::form_handler(FrmHttp::btnCopiarConsole_click));
    ui.register_handler("frmHttp.cmbCodigo_change", aylis::prelude::instances::form_handler(FrmHttp::cmbCodigo_change));
    ui.register_handler("frmHttp.btnCopiarCodigo_click", aylis::prelude::instances::form_handler(FrmHttp::btnCopiarCodigo_click));
    ui.register_handler("frmHttp.edtWsMensagem_keyDown", aylis::prelude::instances::form_handler(FrmHttp::edtWsMensagem_keyDown));
    ui.register_handler("frmHttp.btnWsLimpar_click", aylis::prelude::instances::form_handler(FrmHttp::btnWsLimpar_click));
    ui.register_handler("frmHttp.btnWsEnviar_click", aylis::prelude::instances::form_handler(FrmHttp::btnWsEnviar_click));
    ui.register_handler("frmHttp.cmbAmbientePasta_change", aylis::prelude::instances::form_handler(FrmHttp::cmbAmbientePasta_change));
    ui.register_handler("frmHttp.cmbAuthPasta_change", aylis::prelude::instances::form_handler(FrmHttp::cmbAuthPasta_change));
    ui.register_handler("frmHttp.cmbApiKeyOndePasta_change", aylis::prelude::instances::form_handler(FrmHttp::cmbApiKeyOndePasta_change));
    ui.register_handler("frmHttp.edtAuthPasta1_change", aylis::prelude::instances::form_handler(FrmHttp::edtAuthPasta1_change));
    ui.register_handler("frmHttp.edtAuthPasta2_change", aylis::prelude::instances::form_handler(FrmHttp::edtAuthPasta2_change));
    ui.register_handler("frmHttp.memHeadersPasta_change", aylis::prelude::instances::form_handler(FrmHttp::memHeadersPasta_change));
    ui.register_handler("frmHttp.memHeadersPasta_completeRequest", aylis::prelude::instances::form_handler(FrmHttp::memHeadersPasta_completeRequest));
    ui.register_handler("frmHttp.memHeadersPasta_suggest", aylis::prelude::instances::form_handler(FrmHttp::memHeadersPasta_suggest));
    ui.register_handler("frmHttp.cmbVarPastaAmbiente_change", aylis::prelude::instances::form_handler(FrmHttp::cmbVarPastaAmbiente_change));
    ui.register_handler("frmHttp.btnNovaVarPasta_click", aylis::prelude::instances::form_handler(FrmHttp::btnNovaVarPasta_click));
    ui.register_handler("frmHttp.btnExcluirVarPasta_click", aylis::prelude::instances::form_handler(FrmHttp::btnExcluirVarPasta_click));
    ui.register_handler("frmHttp.chkVarTextoPasta_change", aylis::prelude::instances::form_handler(FrmHttp::chkVarTextoPasta_change));
    ui.register_handler("frmHttp.memVariaveisPasta_change", aylis::prelude::instances::form_handler(FrmHttp::memVariaveisPasta_change));
    ui.register_handler("frmHttp.cmbExemploPasta_change", aylis::prelude::instances::form_handler(FrmHttp::cmbExemploPasta_change));
    ui.register_handler("frmHttp.memPrePasta_change", aylis::prelude::instances::form_handler(FrmHttp::memPrePasta_change));
    ui.register_handler("frmHttp.memPosPasta_change", aylis::prelude::instances::form_handler(FrmHttp::memPosPasta_change));
    ui.register_handler("frmHttp.btnRodarRunner_click", aylis::prelude::instances::form_handler(FrmHttp::btnRodarRunner_click));
    ui.register_handler("frmHttp.btnRelatorio_click", aylis::prelude::instances::form_handler(FrmHttp::btnRelatorio_click));
    ui.register_handler("frmHttp.cmbRunnerPasso_change", aylis::prelude::instances::form_handler(FrmHttp::cmbRunnerPasso_change));
    ui.register_handler("frmHttp.memRunner_change", aylis::prelude::instances::form_handler(FrmHttp::memRunner_change));
    ui.register_handler("frmHttp.memRunner_completeRequest", aylis::prelude::instances::form_handler(FrmHttp::memRunner_completeRequest));
    ui.register_handler("frmHttp.memRunner_suggest", aylis::prelude::instances::form_handler(FrmHttp::memRunner_suggest));
    ui.register_handler("frmHttp.cmbAmbienteEditar_change", aylis::prelude::instances::form_handler(FrmHttp::cmbAmbienteEditar_change));
    ui.register_handler("frmHttp.edtNomeAmbiente_change", aylis::prelude::instances::form_handler(FrmHttp::edtNomeAmbiente_change));
    ui.register_handler("frmHttp.btnNovoAmbiente_click", aylis::prelude::instances::form_handler(FrmHttp::btnNovoAmbiente_click));
    ui.register_handler("frmHttp.btnExcluirAmbiente_click", aylis::prelude::instances::form_handler(FrmHttp::btnExcluirAmbiente_click));
    ui.register_handler("frmHttp.chkProducao_change", aylis::prelude::instances::form_handler(FrmHttp::chkProducao_change));
    ui.register_handler("frmHttp.btnNovaVarAmbiente_click", aylis::prelude::instances::form_handler(FrmHttp::btnNovaVarAmbiente_click));
    ui.register_handler("frmHttp.btnExcluirVarAmbiente_click", aylis::prelude::instances::form_handler(FrmHttp::btnExcluirVarAmbiente_click));
    ui.register_handler("frmHttp.chkVarTextoAmbiente_change", aylis::prelude::instances::form_handler(FrmHttp::chkVarTextoAmbiente_change));
    ui.register_handler("frmHttp.memVariaveisAmbiente_change", aylis::prelude::instances::form_handler(FrmHttp::memVariaveisAmbiente_change));
    ui.register_handler("frmHttp.btnNovaVarGlobais_click", aylis::prelude::instances::form_handler(FrmHttp::btnNovaVarGlobais_click));
    ui.register_handler("frmHttp.btnExcluirVarGlobais_click", aylis::prelude::instances::form_handler(FrmHttp::btnExcluirVarGlobais_click));
    ui.register_handler("frmHttp.chkVarTextoGlobais_change", aylis::prelude::instances::form_handler(FrmHttp::chkVarTextoGlobais_change));
    ui.register_handler("frmHttp.memGlobais_change", aylis::prelude::instances::form_handler(FrmHttp::memGlobais_change));
    ui.register_handler("frmHttp.btnLimparHistorico_click", aylis::prelude::instances::form_handler(FrmHttp::btnLimparHistorico_click));
    ui.register_handler("frmHttp.lstHistorico_change", aylis::prelude::instances::form_handler(FrmHttp::lstHistorico_change));
    ui.register_handler("frmHttp.btnLimparCookies_click", aylis::prelude::instances::form_handler(FrmHttp::btnLimparCookies_click));
    ui.register_handler("frmHttp.chkMcp_change", aylis::prelude::instances::form_handler(FrmHttp::chkMcp_change));
    ui.register_handler("frmHttp.tmrRunner_timer", aylis::prelude::instances::form_handler(FrmHttp::tmrRunner_timer));
    ui.register_handler("frmHttp.dlgRelatorio_select", aylis::prelude::instances::form_handler(FrmHttp::dlgRelatorio_select));
    ui.register_handler("frmHttp.dlgBaixar_select", aylis::prelude::instances::form_handler(FrmHttp::dlgBaixar_select));
    ui.register_handler("frmHttp.tmrBaixar_timer", aylis::prelude::instances::form_handler(FrmHttp::tmrBaixar_timer));
    ui.register_handler("frmHttp.tmrRepetir_timer", aylis::prelude::instances::form_handler(FrmHttp::tmrRepetir_timer));
    ui.register_handler("frmHttp.mnuItem_popup", aylis::prelude::instances::form_handler(FrmHttp::mnuItem_popup));
    ui.register_handler("frmHttp.mniRenomear_click", aylis::prelude::instances::form_handler(FrmHttp::mniRenomear_click));
    ui.register_handler("frmHttp.mniDuplicar_click", aylis::prelude::instances::form_handler(FrmHttp::mniDuplicar_click));
    ui.register_handler("frmHttp.mniCopiarCurl_click", aylis::prelude::instances::form_handler(FrmHttp::mniCopiarCurl_click));
    ui.register_handler("frmHttp.mniMoverCima_click", aylis::prelude::instances::form_handler(FrmHttp::mniMoverCima_click));
    ui.register_handler("frmHttp.mniMoverBaixo_click", aylis::prelude::instances::form_handler(FrmHttp::mniMoverBaixo_click));
    ui.register_handler("frmHttp.mniMoverFora_click", aylis::prelude::instances::form_handler(FrmHttp::mniMoverFora_click));
    ui.register_handler("frmHttp.mniExcluir_click", aylis::prelude::instances::form_handler(FrmHttp::mniExcluir_click));
    ui.register_handler("frmHttp.cdsVarGlobais_afterPost", aylis::prelude::instances::form_handler(FrmHttp::cdsVarGlobais_afterPost));
    ui.register_handler("frmHttp.cdsVarGlobais_afterScroll", aylis::prelude::instances::form_handler(FrmHttp::cdsVarGlobais_afterScroll));
    ui.register_handler("frmHttp.cdsVarAmbiente_afterPost", aylis::prelude::instances::form_handler(FrmHttp::cdsVarAmbiente_afterPost));
    ui.register_handler("frmHttp.cdsVarAmbiente_afterScroll", aylis::prelude::instances::form_handler(FrmHttp::cdsVarAmbiente_afterScroll));
    ui.register_handler("frmHttp.cdsVarPasta_afterPost", aylis::prelude::instances::form_handler(FrmHttp::cdsVarPasta_afterPost));
    ui.register_handler("frmHttp.cdsVarPasta_afterScroll", aylis::prelude::instances::form_handler(FrmHttp::cdsVarPasta_afterScroll));
    ui.register_handler("frmHttp.tmrMcp_timer", aylis::prelude::instances::form_handler(FrmHttp::tmrMcp_timer));
    ui.register_form_class("frmZplDpl", FrmZplDpl::bind);
    ui.register_handler("frmZplDpl.frmZplDpl_resize", aylis::prelude::instances::form_handler(FrmZplDpl::frmZplDpl_resize));
    ui.register_handler("frmZplDpl.frmZplDpl_show", aylis::prelude::instances::form_handler(FrmZplDpl::frmZplDpl_show));
    ui.register_handler("frmZplDpl.cmbLinguagem_change", aylis::prelude::instances::form_handler(FrmZplDpl::cmbLinguagem_change));
    ui.register_handler("frmZplDpl.cmbTamanho_change", aylis::prelude::instances::form_handler(FrmZplDpl::cmbTamanho_change));
    ui.register_handler("frmZplDpl.btnModelo_click", aylis::prelude::instances::form_handler(FrmZplDpl::btnModelo_click));
    ui.register_handler("frmZplDpl.edtImpressora_keyDown", aylis::prelude::instances::form_handler(FrmZplDpl::edtImpressora_keyDown));
    ui.register_handler("frmZplDpl.btnImprimir_click", aylis::prelude::instances::form_handler(FrmZplDpl::btnImprimir_click));
    ui.register_handler("frmZplDpl.memCodigo_change", aylis::prelude::instances::form_handler(FrmZplDpl::memCodigo_change));
    ui.register_handler("frmZplDpl.lstElementos_change", aylis::prelude::instances::form_handler(FrmZplDpl::lstElementos_change));
    ui.register_handler("frmZplDpl.edtDado_change", aylis::prelude::instances::form_handler(FrmZplDpl::edtDado_change));
    ui.register_handler("frmZplDpl.btnEsquerda_click", aylis::prelude::instances::form_handler(FrmZplDpl::btnEsquerda_click));
    ui.register_handler("frmZplDpl.btnCima_click", aylis::prelude::instances::form_handler(FrmZplDpl::btnCima_click));
    ui.register_handler("frmZplDpl.btnBaixo_click", aylis::prelude::instances::form_handler(FrmZplDpl::btnBaixo_click));
    ui.register_handler("frmZplDpl.btnDireita_click", aylis::prelude::instances::form_handler(FrmZplDpl::btnDireita_click));
    ui.register_handler("frmZplDpl.btnLabelary_click", aylis::prelude::instances::form_handler(FrmZplDpl::btnLabelary_click));
    ui.register_form_class("frmBanco", FrmBanco::bind);
    ui.register_handler("frmBanco.frmBanco_show", aylis::prelude::instances::form_handler(FrmBanco::frmBanco_show));
    ui.register_handler("frmBanco.frmBanco_keyDown", aylis::prelude::instances::form_handler(FrmBanco::frmBanco_keyDown));
    ui.register_handler("frmBanco.dlgAbrir_select", aylis::prelude::instances::form_handler(FrmBanco::dlgAbrir_select));
    ui.register_handler("frmBanco.dlgImportar_select", aylis::prelude::instances::form_handler(FrmBanco::dlgImportar_select));
    ui.register_handler("frmBanco.dlgSqlite_select", aylis::prelude::instances::form_handler(FrmBanco::dlgSqlite_select));
    ui.register_handler("frmBanco.dlgExportar_select", aylis::prelude::instances::form_handler(FrmBanco::dlgExportar_select));
    ui.register_handler("frmBanco.tmrLeitura_timer", aylis::prelude::instances::form_handler(FrmBanco::tmrLeitura_timer));
    ui.register_handler("frmBanco.btnNovo_click", aylis::prelude::instances::form_handler(FrmBanco::btnNovo_click));
    ui.register_handler("frmBanco.btnDesfazer_click", aylis::prelude::instances::form_handler(FrmBanco::btnDesfazer_click));
    ui.register_handler("frmBanco.btnRefazer_click", aylis::prelude::instances::form_handler(FrmBanco::btnRefazer_click));
    ui.register_handler("frmBanco.btnAbrir_click", aylis::prelude::instances::form_handler(FrmBanco::btnAbrir_click));
    ui.register_handler("frmBanco.btnSalvar_click", aylis::prelude::instances::form_handler(FrmBanco::btnSalvar_click));
    ui.register_handler("frmBanco.btnImportarSql_click", aylis::prelude::instances::form_handler(FrmBanco::btnImportarSql_click));
    ui.register_handler("frmBanco.btnPng_click", aylis::prelude::instances::form_handler(FrmBanco::btnPng_click));
    ui.register_handler("frmBanco.btnSvg_click", aylis::prelude::instances::form_handler(FrmBanco::btnSvg_click));
    ui.register_handler("frmBanco.btnPdf_click", aylis::prelude::instances::form_handler(FrmBanco::btnPdf_click));
    ui.register_handler("frmBanco.btnExcel_click", aylis::prelude::instances::form_handler(FrmBanco::btnExcel_click));
    ui.register_handler("frmBanco.cmbTipo_change", aylis::prelude::instances::form_handler(FrmBanco::cmbTipo_change));
    ui.register_handler("frmBanco.controleConexao_enter", aylis::prelude::instances::form_handler(FrmBanco::controleConexao_enter));
    ui.register_handler("frmBanco.edtPorta_change", aylis::prelude::instances::form_handler(FrmBanco::edtPorta_change));
    ui.register_handler("frmBanco.btnEscolherSqlite_click", aylis::prelude::instances::form_handler(FrmBanco::btnEscolherSqlite_click));
    ui.register_handler("frmBanco.btnLer_click", aylis::prelude::instances::form_handler(FrmBanco::btnLer_click));
    ui.register_handler("frmBanco.btnCancelarLeitura_click", aylis::prelude::instances::form_handler(FrmBanco::btnCancelarLeitura_click));
    ui.register_handler("frmBanco.cmbSalvas_change", aylis::prelude::instances::form_handler(FrmBanco::cmbSalvas_change));
    ui.register_handler("frmBanco.btnEsquecer_click", aylis::prelude::instances::form_handler(FrmBanco::btnEsquecer_click));
    ui.register_handler("frmBanco.edtFiltro_change", aylis::prelude::instances::form_handler(FrmBanco::edtFiltro_change));
    ui.register_handler("frmBanco.cmbSchema_change", aylis::prelude::instances::form_handler(FrmBanco::cmbSchema_change));
    ui.register_handler("frmBanco.chkInferidas_change", aylis::prelude::instances::form_handler(FrmBanco::chkInferidas_change));
    ui.register_handler("frmBanco.chkPlural_change", aylis::prelude::instances::form_handler(FrmBanco::chkPlural_change));
    ui.register_handler("frmBanco.chkSchema_change", aylis::prelude::instances::form_handler(FrmBanco::chkSchema_change));
    ui.register_handler("frmBanco.btnSoFiltradas_click", aylis::prelude::instances::form_handler(FrmBanco::btnSoFiltradas_click));
    ui.register_handler("frmBanco.btnTodas_click", aylis::prelude::instances::form_handler(FrmBanco::btnTodas_click));
    ui.register_handler("frmBanco.btnOcultar_click", aylis::prelude::instances::form_handler(FrmBanco::btnOcultar_click));
    ui.register_handler("frmBanco.btnCompactar_click", aylis::prelude::instances::form_handler(FrmBanco::btnCompactar_click));
    ui.register_handler("frmBanco.lstTabelas_change", aylis::prelude::instances::form_handler(FrmBanco::lstTabelas_change));
    ui.register_handler("frmBanco.edtNomeTabela_keyDown", aylis::prelude::instances::form_handler(FrmBanco::edtNomeTabela_keyDown));
    ui.register_handler("frmBanco.btnVoltarAba_click", aylis::prelude::instances::form_handler(FrmBanco::btnVoltarAba_click));
    ui.register_handler("frmBanco.btnAplicar_click", aylis::prelude::instances::form_handler(FrmBanco::btnAplicar_click));
    ui.register_handler("frmBanco.btnNovaTabela_click", aylis::prelude::instances::form_handler(FrmBanco::btnNovaTabela_click));
    ui.register_handler("frmBanco.btnExcluirTabela_click", aylis::prelude::instances::form_handler(FrmBanco::btnExcluirTabela_click));
    ui.register_handler("frmBanco.btnDdl_click", aylis::prelude::instances::form_handler(FrmBanco::btnDdl_click));
    ui.register_handler("frmBanco.memColunas_keyDown", aylis::prelude::instances::form_handler(FrmBanco::memColunas_keyDown));
    ui.register_handler("frmBanco.btnMenos_click", aylis::prelude::instances::form_handler(FrmBanco::btnMenos_click));
    ui.register_handler("frmBanco.btnMais_click", aylis::prelude::instances::form_handler(FrmBanco::btnMais_click));
    ui.register_handler("frmBanco.btnEnquadrar_click", aylis::prelude::instances::form_handler(FrmBanco::btnEnquadrar_click));
    ui.register_handler("frmBanco.btnOrganizar_click", aylis::prelude::instances::form_handler(FrmBanco::btnOrganizar_click));
    ui.register_handler("frmBanco.edtBusca_change", aylis::prelude::instances::form_handler(FrmBanco::edtBusca_change));
    ui.register_handler("frmBanco.edtBusca_keyDown", aylis::prelude::instances::form_handler(FrmBanco::edtBusca_keyDown));
    ui.register_handler("frmBanco.estVazio_action", aylis::prelude::instances::form_handler(FrmBanco::estVazio_action));
    ui.register_handler("frmBanco.btnConfirmaNao_click", aylis::prelude::instances::form_handler(FrmBanco::btnConfirmaNao_click));
    ui.register_handler("frmBanco.btnConfirmaNao_keyDown", aylis::prelude::instances::form_handler(FrmBanco::btnConfirmaNao_keyDown));
    ui.register_handler("frmBanco.btnConfirmaSim_click", aylis::prelude::instances::form_handler(FrmBanco::btnConfirmaSim_click));
    ui.register_handler("frmBanco.btnConfirmaSim_keyDown", aylis::prelude::instances::form_handler(FrmBanco::btnConfirmaSim_keyDown));
    ui.register_form_class("frmFluxos", FrmFluxos::bind);
    ui.register_handler("frmFluxos.frmFluxos_show", aylis::prelude::instances::form_handler(FrmFluxos::frmFluxos_show));
    ui.register_handler("frmFluxos.frmFluxos_keyDown", aylis::prelude::instances::form_handler(FrmFluxos::frmFluxos_keyDown));
    ui.register_handler("frmFluxos.dlgJson_select", aylis::prelude::instances::form_handler(FrmFluxos::dlgJson_select));
    ui.register_handler("frmFluxos.tmrPasso_timer", aylis::prelude::instances::form_handler(FrmFluxos::tmrPasso_timer));
    ui.register_handler("frmFluxos.tmrAnim_timer", aylis::prelude::instances::form_handler(FrmFluxos::tmrAnim_timer));
    ui.register_handler("frmFluxos.cmbProjeto_change", aylis::prelude::instances::form_handler(FrmFluxos::cmbProjeto_change));
    ui.register_handler("frmFluxos.btnNovoProjeto_click", aylis::prelude::instances::form_handler(FrmFluxos::btnNovoProjeto_click));
    ui.register_handler("frmFluxos.btnRenomearProjeto_click", aylis::prelude::instances::form_handler(FrmFluxos::btnRenomearProjeto_click));
    ui.register_handler("frmFluxos.btnApagarProjeto_click", aylis::prelude::instances::form_handler(FrmFluxos::btnApagarProjeto_click));
    ui.register_handler("frmFluxos.cmbVisao_change", aylis::prelude::instances::form_handler(FrmFluxos::cmbVisao_change));
    ui.register_handler("frmFluxos.cmbArea_change", aylis::prelude::instances::form_handler(FrmFluxos::cmbArea_change));
    ui.register_handler("frmFluxos.btnOrganizar_click", aylis::prelude::instances::form_handler(FrmFluxos::btnOrganizar_click));
    ui.register_handler("frmFluxos.btnSalvarLayout_click", aylis::prelude::instances::form_handler(FrmFluxos::btnSalvarLayout_click));
    ui.register_handler("frmFluxos.btnEnquadrar_click", aylis::prelude::instances::form_handler(FrmFluxos::btnEnquadrar_click));
    ui.register_handler("frmFluxos.edtBusca_change", aylis::prelude::instances::form_handler(FrmFluxos::edtBusca_change));
    ui.register_handler("frmFluxos.edtBusca_keyDown", aylis::prelude::instances::form_handler(FrmFluxos::edtBusca_keyDown));
    ui.register_handler("frmFluxos.lstTabelas_change", aylis::prelude::instances::form_handler(FrmFluxos::lstTabelas_change));
    ui.register_handler("frmFluxos.btnEnviarArea_click", aylis::prelude::instances::form_handler(FrmFluxos::btnEnviarArea_click));
    ui.register_handler("frmFluxos.btnNovaArea_click", aylis::prelude::instances::form_handler(FrmFluxos::btnNovaArea_click));
    ui.register_handler("frmFluxos.btnSalvarArea_click", aylis::prelude::instances::form_handler(FrmFluxos::btnSalvarArea_click));
    ui.register_handler("frmFluxos.btnRecolherArea_click", aylis::prelude::instances::form_handler(FrmFluxos::btnRecolherArea_click));
    ui.register_handler("frmFluxos.btnApagarArea_click", aylis::prelude::instances::form_handler(FrmFluxos::btnApagarArea_click));
    ui.register_handler("frmFluxos.lstCampos_change", aylis::prelude::instances::form_handler(FrmFluxos::lstCampos_change));
    ui.register_handler("frmFluxos.btnNovaTabela_click", aylis::prelude::instances::form_handler(FrmFluxos::btnNovaTabela_click));
    ui.register_handler("frmFluxos.btnSalvarTabela_click", aylis::prelude::instances::form_handler(FrmFluxos::btnSalvarTabela_click));
    ui.register_handler("frmFluxos.btnApagarTabela_click", aylis::prelude::instances::form_handler(FrmFluxos::btnApagarTabela_click));
    ui.register_handler("frmFluxos.lstAcoes_change", aylis::prelude::instances::form_handler(FrmFluxos::lstAcoes_change));
    ui.register_handler("frmFluxos.btnAnterior_click", aylis::prelude::instances::form_handler(FrmFluxos::btnAnterior_click));
    ui.register_handler("frmFluxos.btnProximo_click", aylis::prelude::instances::form_handler(FrmFluxos::btnProximo_click));
    ui.register_handler("frmFluxos.btnTocar_click", aylis::prelude::instances::form_handler(FrmFluxos::btnTocar_click));
    ui.register_handler("frmFluxos.btnLimparPasso_click", aylis::prelude::instances::form_handler(FrmFluxos::btnLimparPasso_click));
    ui.register_handler("frmFluxos.btnNovaAcao_click", aylis::prelude::instances::form_handler(FrmFluxos::btnNovaAcao_click));
    ui.register_handler("frmFluxos.btnSalvarAcao_click", aylis::prelude::instances::form_handler(FrmFluxos::btnSalvarAcao_click));
    ui.register_handler("frmFluxos.btnApagarAcao_click", aylis::prelude::instances::form_handler(FrmFluxos::btnApagarAcao_click));
    ui.register_handler("frmFluxos.lstFluxos_change", aylis::prelude::instances::form_handler(FrmFluxos::lstFluxos_change));
    ui.register_handler("frmFluxos.btnNovoFluxo_click", aylis::prelude::instances::form_handler(FrmFluxos::btnNovoFluxo_click));
    ui.register_handler("frmFluxos.btnSalvarFluxo_click", aylis::prelude::instances::form_handler(FrmFluxos::btnSalvarFluxo_click));
    ui.register_handler("frmFluxos.btnApagarFluxo_click", aylis::prelude::instances::form_handler(FrmFluxos::btnApagarFluxo_click));
    ui.register_handler("frmFluxos.lstPropostas_change", aylis::prelude::instances::form_handler(FrmFluxos::lstPropostas_change));
    ui.register_handler("frmFluxos.cmbComparar_change", aylis::prelude::instances::form_handler(FrmFluxos::cmbComparar_change));
    ui.register_handler("frmFluxos.btnAceitar_click", aylis::prelude::instances::form_handler(FrmFluxos::btnAceitar_click));
    ui.register_handler("frmFluxos.btnRecusar_click", aylis::prelude::instances::form_handler(FrmFluxos::btnRecusar_click));
    ui.register_handler("frmFluxos.btnCriarProposta_click", aylis::prelude::instances::form_handler(FrmFluxos::btnCriarProposta_click));
    ui.register_handler("frmFluxos.cmbTipo_change", aylis::prelude::instances::form_handler(FrmFluxos::cmbTipo_change));
    ui.register_handler("frmFluxos.btnImportar_click", aylis::prelude::instances::form_handler(FrmFluxos::btnImportar_click));
    ui.register_handler("frmFluxos.btnExemplo_click", aylis::prelude::instances::form_handler(FrmFluxos::btnExemplo_click));
    ui.register_handler("frmFluxos.btnEscolherJson_click", aylis::prelude::instances::form_handler(FrmFluxos::btnEscolherJson_click));
    ui.register_handler("frmFluxos.btnImportarJson_click", aylis::prelude::instances::form_handler(FrmFluxos::btnImportarJson_click));
    ui.register_handler("frmFluxos.chkMcp_change", aylis::prelude::instances::form_handler(FrmFluxos::chkMcp_change));
    ui.register_handler("frmFluxos.btnAtualizarLog_click", aylis::prelude::instances::form_handler(FrmFluxos::btnAtualizarLog_click));
    ui.register_handler("frmFluxos.lstAuditoria_change", aylis::prelude::instances::form_handler(FrmFluxos::lstAuditoria_change));
    ui.register_form_class("frmTestesApi", FrmTestesApi::bind);
    ui.register_handler("frmTestesApi.frmTestesApi_show", aylis::prelude::instances::form_handler(FrmTestesApi::frmTestesApi_show));
    ui.register_handler("frmTestesApi.frmTestesApi_resize", aylis::prelude::instances::form_handler(FrmTestesApi::frmTestesApi_resize));
    ui.register_handler("frmTestesApi.frmTestesApi_keyDown", aylis::prelude::instances::form_handler(FrmTestesApi::frmTestesApi_keyDown));
    ui.register_handler("frmTestesApi.tmrDisco_timer", aylis::prelude::instances::form_handler(FrmTestesApi::tmrDisco_timer));
    ui.register_handler("frmTestesApi.tmrExecucao_timer", aylis::prelude::instances::form_handler(FrmTestesApi::tmrExecucao_timer));
    ui.register_handler("frmTestesApi.dlgPasta_select", aylis::prelude::instances::form_handler(FrmTestesApi::dlgPasta_select));
    ui.register_handler("frmTestesApi.dlgImportar_select", aylis::prelude::instances::form_handler(FrmTestesApi::dlgImportar_select));
    ui.register_handler("frmTestesApi.dlgRelatorio_select", aylis::prelude::instances::form_handler(FrmTestesApi::dlgRelatorio_select));
    ui.register_handler("frmTestesApi.btnAbrirPasta_click", aylis::prelude::instances::form_handler(FrmTestesApi::btnAbrirPasta_click));
    ui.register_handler("frmTestesApi.cmbAmbiente_change", aylis::prelude::instances::form_handler(FrmTestesApi::cmbAmbiente_change));
    ui.register_handler("frmTestesApi.btnRodarTudo_click", aylis::prelude::instances::form_handler(FrmTestesApi::btnRodarTudo_click));
    ui.register_handler("frmTestesApi.btnCancelar_click", aylis::prelude::instances::form_handler(FrmTestesApi::btnCancelar_click));
    ui.register_handler("frmTestesApi.btnSujoSalvar_click", aylis::prelude::instances::form_handler(FrmTestesApi::btnSujoSalvar_click));
    ui.register_handler("frmTestesApi.btnSujoDescartar_click", aylis::prelude::instances::form_handler(FrmTestesApi::btnSujoDescartar_click));
    ui.register_handler("frmTestesApi.btnSujoCancelar_click", aylis::prelude::instances::form_handler(FrmTestesApi::btnSujoCancelar_click));
    ui.register_handler("frmTestesApi.btnNovaSuite_click", aylis::prelude::instances::form_handler(FrmTestesApi::btnNovaSuite_click));
    ui.register_handler("frmTestesApi.btnImportar_click", aylis::prelude::instances::form_handler(FrmTestesApi::btnImportar_click));
    ui.register_handler("frmTestesApi.btnSegredo_click", aylis::prelude::instances::form_handler(FrmTestesApi::btnSegredo_click));
    ui.register_handler("frmTestesApi.edtSegredoValor_keyDown", aylis::prelude::instances::form_handler(FrmTestesApi::edtSegredoValor_keyDown));
    ui.register_handler("frmTestesApi.btnSegredoGuardar_click", aylis::prelude::instances::form_handler(FrmTestesApi::btnSegredoGuardar_click));
    ui.register_handler("frmTestesApi.btnSegredoFechar_click", aylis::prelude::instances::form_handler(FrmTestesApi::btnSegredoFechar_click));
    ui.register_handler("frmTestesApi.trvSuites_change", aylis::prelude::instances::form_handler(FrmTestesApi::trvSuites_change));
    ui.register_handler("frmTestesApi.pnlAcoesSuite_resize", aylis::prelude::instances::form_handler(FrmTestesApi::pnlAcoesSuite_resize));
    ui.register_handler("frmTestesApi.btnSalvar_click", aylis::prelude::instances::form_handler(FrmTestesApi::btnSalvar_click));
    ui.register_handler("frmTestesApi.btnRodarSuite_click", aylis::prelude::instances::form_handler(FrmTestesApi::btnRodarSuite_click));
    ui.register_handler("frmTestesApi.btnRodarCaso_click", aylis::prelude::instances::form_handler(FrmTestesApi::btnRodarCaso_click));
    ui.register_handler("frmTestesApi.memSuite_change", aylis::prelude::instances::form_handler(FrmTestesApi::memSuite_change));
    ui.register_handler("frmTestesApi.memSuite_keyDown", aylis::prelude::instances::form_handler(FrmTestesApi::memSuite_keyDown));
    ui.register_handler("frmTestesApi.btnExportar_click", aylis::prelude::instances::form_handler(FrmTestesApi::btnExportar_click));
    ui.register_handler("frmTestesApi.btnAceitarSnapshot_click", aylis::prelude::instances::form_handler(FrmTestesApi::btnAceitarSnapshot_click));
    ui.register_handler("frmTestesApi.btnCopiarResultado_click", aylis::prelude::instances::form_handler(FrmTestesApi::btnCopiarResultado_click));
    ui.register_handler("frmTestesApi.trvResultado_change", aylis::prelude::instances::form_handler(FrmTestesApi::trvResultado_change));
    ui.register_handler("frmTestesApi.lstHistorico_change", aylis::prelude::instances::form_handler(FrmTestesApi::lstHistorico_change));
}
