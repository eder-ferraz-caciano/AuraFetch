//! Monta o app sem janela e confere que cada tela abre e que as ferramentas das abas
//! (forms dentro de Frames) são criadas com os componentes.

use aura_fetch::generated::*;

// #region Telas
// Cada tela de ferramenta e de categoria abre sem erro
#[test]
fn telas_abrem() {
    let mut app = aura_fetch::app_de_teste().expect("app");
    let ui = &mut app.ui;
    FrmDiagram::create(ui).expect("diagram");
    FrmIngest::create(ui).expect("ingest");
    FrmRtsp::create(ui).expect("rtsp");
    FrmRede::create(ui).expect("rede");
    FrmHttp::create(ui).expect("http");
    FrmBanco::create(ui).expect("banco");
    FrmFluxos::create(ui).expect("fluxos");
    FrmTexto::create(ui).expect("texto");
}

// A aba de Texto e dados traz a ferramenta Codificar montada no Frame
#[test]
fn abas_montam_ferramentas() {
    let mut app = aura_fetch::app_de_teste().expect("app");
    FrmTexto::create(&mut app.ui).expect("texto");
    assert!(
        FrmCodificar::components(&app.ui).is_some(),
        "o Frame não criou o frmCodificar"
    );
    assert!(
        FrmHash::components(&app.ui).is_some(),
        "o Frame não criou o frmHash"
    );
    assert!(
        FrmJsonYaml::components(&app.ui).is_some(),
        "o Frame não criou o frmJsonYaml"
    );
    assert!(
        FrmDiff::components(&app.ui).is_some(),
        "o Frame não criou o frmDiff"
    );
    assert!(
        FrmRegex::components(&app.ui).is_some(),
        "o Frame não criou o frmRegex"
    );
}
// #endregion

// A categoria Geradores monta as ferramentas dela
#[test]
fn geradores_montam() {
    let mut app = aura_fetch::app_de_teste().expect("app");
    FrmGeradores::create(&mut app.ui).expect("geradores");
    assert!(
        FrmUuid::components(&app.ui).is_some(),
        "o Frame não criou o frmUuid"
    );
    assert!(
        FrmSenha::components(&app.ui).is_some(),
        "o Frame não criou o frmSenha"
    );
    assert!(
        FrmCodigos::components(&app.ui).is_some(),
        "o Frame não criou o frmCodigos"
    );
}

// A categoria Validação monta as ferramentas dela
#[test]
fn validacao_monta() {
    let mut app = aura_fetch::app_de_teste().expect("app");
    FrmValidacao::create(&mut app.ui).expect("validacao");
    assert!(
        FrmDocumentos::components(&app.ui).is_some(),
        "o Frame não criou o frmDocumentos"
    );
    assert!(
        FrmJwt::components(&app.ui).is_some(),
        "o Frame não criou o frmJwt"
    );
}

// A categoria Etiquetas monta a ferramenta dela
#[test]
fn etiquetas_monta() {
    let mut app = aura_fetch::app_de_teste().expect("app");
    FrmEtiquetas::create(&mut app.ui).expect("etiquetas");
    assert!(
        FrmZplDpl::components(&app.ui).is_some(),
        "o Frame não criou o frmZplDpl"
    );
}
