//! A tela do Diagram pelo app sem janela: analisa o próprio código do AuraFetch (Rust), abre
//! uma pasta, filtra e confere o resumo (linguagens, mais usados, ciclos). Com
//! `AURAFETCH_PG_PRINT=<pasta>`, grava os prints.

use aura_fetch::generated::*;
use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use aylis::prelude::{Key, KeyEvent, Modifiers};

// #region Auxiliares
// O app sem janela na tela do Diagram (Ctrl+1)
fn abrir() -> Headless {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1440.0, 900.0);
    h.settle();
    h.press_with(KeyEvent { key: Key::Char('1'), modifiers: Modifiers { ctrl: true, ..Default::default() }, ..Default::default() });
    h.settle();
    h.advance(0.3);
    let _ = h.render_rgba();
    h.settle();
    h
}

// Grava o print quando pedido
fn print(h: &mut Headless, nome: &str) {
    if let Ok(pasta) = std::env::var("AURAFETCH_PG_PRINT") {
        h.save_png(format!("{pasta}/{nome}.png")).expect("print");
    }
}
// #endregion

// #region Testes
#[test]
fn analisa_o_proprio_codigo() {
    let mut h = abrir();
    let f = FrmDiagram::components(&h.ui).expect("diagram");
    let pasta = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    f.edtCaminho.set_text(&mut h.ui, pasta);
    assert!(h.ui.click(f.btnAbrirCaminho.id()));
    for _ in 0..400 {
        h.settle();
        if f.edtFiltro.enabled(&h.ui) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    h.advance(0.5);
    h.settle();
    let resumo = f.memDetalhes.text(&h.ui);
    assert!(resumo.contains("Linguagens: Rust"), "{resumo}");
    assert!(resumo.contains("Mais usados (fan-in)"));
    assert!(resumo.contains("Ciclos de dependência"));
    print(&mut h, "diagram-visao-geral");

    // Filtro na visão geral: só as pastas com "banco"
    f.edtFiltro.set_text(&mut h.ui, "banco");
    h.settle();
    assert!(f.lblDetalhes.text(&h.ui).starts_with("Filtro:"), "{}", f.lblDetalhes.text(&h.ui));
    print(&mut h, "diagram-filtro");
    f.edtFiltro.set_text(&mut h.ui, "");
    h.settle();
}
// #endregion
