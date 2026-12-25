//! RTSP: Remover pede confirmação e confirma; trocar o PTZ limpa o erro do outro protocolo.

use aura_fetch::generated::*;
use aylis::prelude::PropValue;
use aylis::prelude::handles::Handle;

// #region Auxiliares
// O texto de um componente
fn texto(h: &aylis::headless::Headless, id: aylis::prelude::ComponentId) -> String {
    match h.ui.get_prop(id, "text").unwrap() {
        PropValue::String(t) => t,
        outro => panic!("{outro:?}"),
    }
}
// #endregion

// #region Teste
#[test]
fn remover_confirma_e_ptz_limpa_erro_velho() {
    let mut app = aura_fetch::app_de_teste().expect("app");
    FrmRtsp::create(&mut app.ui).expect("rtsp");
    let mut h = app.headless();
    h.resize(1280.0, 800.0);
    h.settle();
    let f = FrmRtsp::components(&h.ui).expect("rtsp");

    // Salva uma câmera e escolhe ela na lista
    f.edtUrl.set_text(&mut h.ui, "rtsp://192.0.2.10:554/onvif1");
    h.settle();
    assert!(h.ui.click(f.btnSalvar.id()));
    h.settle();
    f.cmbSalvas.set_item_index(&mut h.ui, 0);
    h.settle();

    // 1º clique: pergunta, não remove
    assert!(h.ui.click(f.btnRemover.id()));
    h.settle();
    assert_eq!(texto(&h, f.btnRemover.id()), "Confirmar");
    assert!(texto(&h, f.memDiagnostico.id()).starts_with("Remover "));
    // 2º clique: remove e diz que removeu
    assert!(h.ui.click(f.btnRemover.id()));
    h.settle();
    assert_eq!(texto(&h, f.btnRemover.id()), "Remover");
    assert!(
        texto(&h, f.memDiagnostico.id()).contains("removida das câmeras salvas"),
        "{}",
        texto(&h, f.memDiagnostico.id())
    );

    // Erro do ONVIF some ao trocar o PTZ para Yoosee
    f.memDiagnostico
        .set_text(&mut h.ui, "✖ Informe a porta ONVIF (ou use Descobrir).");
    f.cmbProtocoloPtz.set_item_index(&mut h.ui, 1);
    h.settle();
    assert!(
        texto(&h, f.memDiagnostico.id()).starts_with("PTZ Yoosee"),
        "{}",
        texto(&h, f.memDiagnostico.id())
    );
}
// #endregion
