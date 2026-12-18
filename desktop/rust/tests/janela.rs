//! Abertura da janela: o timer da janela principal avisa o vigia do Wayland no primeiro
//! tique (sem isso, o vigia reabriria o app pelo X11 depois de 5 s).

use aura_fetch::compartilhado::janela;

// #region Teste
// O primeiro tique do timer marca a janela como aberta
#[test]
fn timer_da_janela_avisa_o_vigia() {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1024.0, 700.0);
    h.settle();
    assert!(!janela::janela_viva());
    h.advance(0.5);
    h.settle();
    assert!(janela::janela_viva());
    assert!(
        ["wayland", "x11"].contains(&janela::backend()) || janela::backend().starts_with("nenhum")
    );
}
// #endregion
