//! Sem a feature `qa` (o app publicado), a variável AURAFETCH_QA_TOKEN não liga o MCP de QA
//! nem o campo de caminho do HTTP.

use aura_fetch::generated::{FrmHttp, FrmPrincipal};
use aylis::prelude::handles::Handle;
use aylis::prelude::{Key, KeyEvent, Modifiers, PropValue};

// #region Teste
// Com o token no ambiente e sem a feature, nada de QA aparece
#[cfg(not(feature = "qa"))]
#[test]
fn token_sem_a_feature_nao_liga_o_qa() {
    // SAFETY: este binário de teste tem um só teste; nada lê o ambiente em paralelo aqui
    unsafe {
        std::env::set_var("AURAFETCH_QA_TOKEN", "qa-teste-0123456789abcdef");
    }
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1280.0, 800.0);
    h.settle();
    let p = FrmPrincipal::components(&h.ui).expect("principal");
    assert!(!p.mcpQa.active(&h.ui), "o MCP de QA ligou sem a feature qa");
    h.press_with(KeyEvent {
        key: Key::Char('9'),
        modifiers: Modifiers {
            ctrl: true,
            ..Default::default()
        },
        ..Default::default()
    });
    h.settle();
    h.advance(0.3);
    let _ = h.render_rgba();
    let f = FrmHttp::components(&h.ui).expect("http");
    assert_eq!(
        h.ui.get_prop(f.edtQaCaminho.id(), "visible").unwrap(),
        PropValue::Bool(false)
    );
}
// #endregion
