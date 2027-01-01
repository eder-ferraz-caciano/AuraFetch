//! RTSP em janela estreita (760×640): o combo das câmeras e o vídeo não ficam espremidos.

use aura_fetch::generated::*;
use aylis::prelude::handles::Handle;
use aylis::prelude::{Key, KeyEvent, Modifiers};

// #region Teste
#[test]
fn rtsp_em_760_nao_espreme() {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(760.0, 640.0);
    h.settle();
    h.press_with(KeyEvent {
        key: Key::Char('3'),
        modifiers: Modifiers {
            ctrl: true,
            ..Default::default()
        },
        ..Default::default()
    });
    h.settle();
    h.advance(0.3);
    let _ = h.render_rgba();
    let f = FrmRtsp::components(&h.ui).expect("rtsp");
    let combo = h.ui.absolute_rect(f.cmbSalvas.id()).expect("combo");
    // O vídeo ocupa a largura do corpo (o painel dele fica escondido até Ver ao vivo)
    let video = h.ui.absolute_rect(f.pnlCorpo.id()).expect("corpo");
    assert!(combo.width >= 150.0, "combo com {} px", combo.width);
    // 340, não 380: na janela mínima o painel lateral precisa de 280 px para as quatro abas
    // (Diag., Detecção, Alertas, PTZ) caberem inteiras (QA r3 da detecção: a PTZ sumia)
    assert!(video.width >= 340.0, "vídeo com {} px", video.width);
}
// #endregion
