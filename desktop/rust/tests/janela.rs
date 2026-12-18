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

// Reaberto pelo X11: centraliza no monitor que tem tamanho; sem nenhum, vai para o canto
#[test]
fn ajuste_da_janela_reaberta() {
    use aylis::core::monitors::Monitor;
    use janela::Ajuste;
    let vazio = Monitor {
        primary: true,
        ..Default::default()
    };
    let bom = Monitor {
        width: 1920,
        height: 1080,
        ..Default::default()
    };
    let principal = Monitor {
        primary: true,
        width: 2560,
        height: 1440,
        ..Default::default()
    };
    assert_eq!(janela::ajuste(&[]), Ajuste::Canto);
    assert_eq!(janela::ajuste(&[vazio.clone()]), Ajuste::Canto);
    assert_eq!(
        janela::ajuste(&[vazio, bom.clone()]),
        Ajuste::Centralizar(1)
    );
    assert_eq!(janela::ajuste(&[bom, principal]), Ajuste::Centralizar(1));
}
// #endregion
