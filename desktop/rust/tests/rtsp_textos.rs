//! RTSP: Remover pede confirmação e confirma; sem ONVIF, o PTZ diz por quê e não tem setas.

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
fn remover_confirma_e_ptz_sem_onvif() {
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
    // Um duplo clique não confirma
    assert!(h.ui.click(f.btnRemover.id()));
    h.settle();
    assert_eq!(texto(&h, f.btnRemover.id()), "Confirmar");
    std::thread::sleep(std::time::Duration::from_millis(600));
    // 2º clique: remove e diz que removeu
    assert!(h.ui.click(f.btnRemover.id()));
    h.settle();
    assert_eq!(texto(&h, f.btnRemover.id()), "Remover");
    assert!(
        texto(&h, f.memDiagnostico.id()).contains("removida das câmeras salvas"),
        "{}",
        texto(&h, f.memDiagnostico.id())
    );

    // Procurar numa câmera sem ONVIF: setas desligadas e a frase do porquê
    f.edtUrl.set_text(&mut h.ui, "rtsp://127.0.0.1:554/onvif1");
    h.settle();
    assert!(h.ui.click(f.btnDescobrir.id()));
    // A sondagem roda numa thread de verdade: espera em tempo real (até 20 s)
    for _ in 0..200 {
        std::thread::sleep(std::time::Duration::from_millis(100));
        h.advance(0.1);
        if texto(&h, f.lblPtzEstado.id()).contains("Sem PTZ na rede local") {
            break;
        }
    }
    assert!(
        texto(&h, f.lblPtzEstado.id()).contains("Sem PTZ na rede local"),
        "{}",
        texto(&h, f.lblPtzEstado.id())
    );
    assert!(!f.grdPtz.visible(&h.ui));
    assert!(!f.trkVelocidade.visible(&h.ui));
}
// #endregion
