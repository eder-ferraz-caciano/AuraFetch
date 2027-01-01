//! O sistema desliga logo depois de uma edição: a coleção já tem de estar no disco.

use aura_fetch::generated::*;
use aura_fetch::modulos::http::armazenamento;
use aylis::prelude::handles::Handle;
use aylis::prelude::{Key, KeyEvent, Modifiers};

#[test]
fn desligar_grava_a_ultima_edicao() {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1280.0, 800.0);
    h.settle();
    h.press_with(KeyEvent {
        key: Key::Char('9'),
        modifiers: Modifiers { ctrl: true, ..Default::default() },
        ..Default::default()
    });
    h.settle();
    h.advance(0.3);
    let _ = h.render_rgba();
    let f = FrmHttp::components(&h.ui).expect("http");
    assert!(h.ui.click(f.btnNovaRequisicao.id()));
    h.settle();
    h.ui.set_prop(f.edtNome.id(), "text", "Editada antes de desligar").unwrap();
    h.settle();
    let arquivo = armazenamento::arquivo_padrao().unwrap();
    let gravado = || std::fs::read_to_string(&arquivo).unwrap_or_default().contains("Editada antes de desligar");
    assert!(!gravado(), "ainda na pausa do timer");

    // Sem avançar o relógio: só o aviso do sistema grava
    h.ui.session_end();
    assert!(gravado(), "a edição se perderia");
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}
