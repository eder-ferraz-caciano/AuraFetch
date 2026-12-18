//! Um erro (panic) num handler não pode deixar o app num estado ruim: depois dele, os atalhos
//! globais (Ctrl+K, Ctrl+1…8) e os cliques continuam funcionando.

use aura_fetch::generated::*;
use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use aylis::prelude::{Key, KeyEvent, Modifiers};

// #region Auxiliares
// Aperta uma tecla com o Ctrl
fn ctrl(h: &mut Headless, c: char) {
    h.press_with(KeyEvent {
        key: Key::Char(c),
        modifiers: Modifiers {
            ctrl: true,
            ..Default::default()
        },
        ..Default::default()
    });
    h.settle();
}

// Os atalhos do frmPrincipal ainda respondem: Ctrl+K abre e Esc fecha a paleta, Ctrl+7 navega
fn atalhos_respondem(h: &mut Headless, quando: &str) {
    let principal = FrmPrincipal::components(&h.ui).expect("principal");
    ctrl(h, 'k');
    assert!(
        principal.pnlPaleta.visible(&h.ui),
        "{quando}: Ctrl+K não abriu a paleta"
    );
    h.press(Key::Escape);
    h.settle();
    assert!(
        !principal.pnlPaleta.visible(&h.ui),
        "{quando}: Esc não fechou a paleta"
    );
    ctrl(h, '7');
    assert_eq!(
        principal.navFerramentas.item_index(&h.ui),
        6,
        "{quando}: Ctrl+7 não navegou"
    );
    ctrl(h, '1');
    assert_eq!(
        principal.navFerramentas.item_index(&h.ui),
        0,
        "{quando}: Ctrl+1 não navegou"
    );
}
// #endregion

// #region Testes
// Os códigos em lote (o caso do QA da rodada 4), e depois os atalhos
#[test]
fn atalhos_seguem_depois_dos_codigos() {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1280.0, 800.0);
    h.settle();
    ctrl(&mut h, '6');
    h.advance(0.3);
    let _ = h.render_rgba();
    let geradores = FrmGeradores::components(&h.ui).expect("geradores");
    geradores.tabFerramentas.set_tab_index(&mut h.ui, 2);
    h.advance(0.3);
    let _ = h.render_rgba();
    let codigos = FrmCodigos::components(&h.ui).expect("códigos");
    for lote in ["abc", "abc\n\nxyz", "", "123\n456"] {
        codigos.memLote.set_text(&mut h.ui, lote);
        h.settle();
    }
    atalhos_respondem(&mut h, "depois do lote de códigos");
}

// Um panic de verdade num handler (o gatilho de teste do frmPrincipal), e depois os atalhos
#[test]
fn atalhos_seguem_depois_de_um_panic() {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1280.0, 800.0);
    h.settle();
    let principal = FrmPrincipal::components(&h.ui).expect("principal");
    h.ui.click(principal.btnTema.id());
    h.settle();
    atalhos_respondem(&mut h, "antes do panic");
    aura_fetch::compartilhado::erros::provocar_panic_de_teste(&mut h.ui);
    h.advance(1.0);
    atalhos_respondem(&mut h, "depois do panic");
}
// #endregion
