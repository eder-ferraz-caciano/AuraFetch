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

// Espera a análise da pasta terminar (o filtro só liga com o projeto pronto)
fn analisar(h: &mut Headless, f: &FrmDiagramComponents, pasta: &str) {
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
}

// O grafo à mostra (um por lugar do histórico)
fn grafo_visivel(h: &Headless, f: &FrmDiagramComponents) -> aylis::prelude::ComponentId {
    let visiveis: Vec<_> = h
        .ui
        .children(f.pnlGrafos.id())
        .iter()
        .copied()
        .filter(|&id| h.ui.class_name(id) == Some("NodeGraph"))
        .filter(|&id| h.ui.get_prop(id, "visible").ok().and_then(|v| v.to_bool().ok()).unwrap_or(false))
        .collect();
    assert_eq!(visiveis.len(), 1, "um grafo visível por vez");
    visiveis[0]
}

// O zoom do grafo
fn zoom(h: &Headless, id: aylis::prelude::ComponentId) -> f32 {
    h.ui.get::<aylis::controls::NodeGraph>(id).expect("grafo").zoom()
}

// Clique num nó (o evento que o NodeGraph dispara)
fn clicar_no(h: &mut Headless, grafo: aylis::prelude::ComponentId, no: &str) {
    h.ui.fire(grafo, "on_node_click", &aylis::prelude::EventArgs::Text(no.into()));
    h.settle();
    h.advance(0.2);
    h.settle();
}

// Tecla com Alt
fn alt(h: &mut Headless, key: Key) {
    h.press_with(KeyEvent { key, modifiers: Modifiers { alt: true, ..Default::default() }, ..Default::default() });
    h.settle();
}

// #region Testes
#[test]
fn analisa_o_proprio_codigo() {
    let mut h = abrir();
    let f = FrmDiagram::components(&h.ui).expect("diagram");
    analisar(&mut h, &f, concat!(env!("CARGO_MANIFEST_DIR"), "/src"));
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
#[test]
fn desce_tres_niveis_e_volta_ate_a_raiz() {
    let mut h = abrir();
    let f = FrmDiagram::components(&h.ui).expect("diagram");
    analisar(&mut h, &f, concat!(env!("CARGO_MANIFEST_DIR"), "/src"));
    let raiz = grafo_visivel(&h, &f);
    assert_eq!(raiz, f.grfDiagrama.id());
    assert!(!f.btnVoltar.enabled(&h.ui) && !f.btnAvancar.enabled(&h.ui));

    // Zoom na raiz (roda do mouse sobre o grafo)
    let r = h.ui.absolute_rect(raiz).expect("área");
    let centro = aylis::prelude::PointF::new(r.x + r.width / 2.0, r.y + r.height / 2.0);
    let janela = h.form().expect("janela");
    let zoom_inicial = zoom(&h, raiz);
    for _ in 0..3 {
        h.ui.wheel(janela, aylis::prelude::WheelEvent { position: centro, delta: aylis::prelude::PointF::new(0.0, 120.0), ..Default::default() });
    }
    h.settle();
    let zoom_raiz = zoom(&h, raiz);
    assert!(zoom_raiz > zoom_inicial * 1.2, "a roda aproximou: {zoom_inicial} → {zoom_raiz}");

    // Desce: pasta › arquivo › outro arquivo
    clicar_no(&mut h, raiz, "pasta:modulos/diagram");
    let pasta = grafo_visivel(&h, &f);
    assert_ne!(pasta, raiz);
    assert_eq!(f.lblDetalhes.text(&h.ui), "Pasta");
    clicar_no(&mut h, pasta, "arquivo:modulos/diagram/grafo.rs");
    let arquivo = grafo_visivel(&h, &f);
    assert!(f.memDetalhes.text(&h.ui).starts_with("Arquivo: modulos/diagram/grafo.rs"));
    clicar_no(&mut h, arquivo, "arquivo:modulos/diagram/analise.rs");
    assert!(f.memDetalhes.text(&h.ui).starts_with("Arquivo: modulos/diagram/analise.rs"));
    assert!(f.btnVoltar.enabled(&h.ui) && !f.btnAvancar.enabled(&h.ui));
    // A trilha: src › modulos/diagram/ › analise.rs
    let trilha: Vec<String> = h.ui.children(f.pnlTrilha.id()).iter().filter(|&&id| h.ui.class_name(id) == Some("Button")).filter_map(|&id| h.ui.get_prop(id, "text").ok().and_then(|v| v.to_str().ok().map(|s| s.to_string()))).collect();
    assert_eq!(trilha, ["src", "modulos/diagram/", "analise.rs"]);
    print(&mut h, "diagram-nivel-3");

    // Volta: botão, Alt+← e o botão "voltar" do mouse
    assert!(h.ui.click(f.btnVoltar.id()));
    h.settle();
    assert_eq!(grafo_visivel(&h, &f), arquivo);
    alt(&mut h, Key::Left);
    assert_eq!(grafo_visivel(&h, &f), pasta);
    assert!(h.ui.navigate(janela, false));
    h.settle();
    assert_eq!(grafo_visivel(&h, &f), raiz);
    assert_eq!(zoom(&h, raiz), zoom_raiz, "o zoom da raiz voltou igual");
    assert!(f.memDetalhes.text(&h.ui).starts_with("Projeto: src"));
    assert!(!f.btnVoltar.enabled(&h.ui) && f.btnAvancar.enabled(&h.ui));
    print(&mut h, "diagram-de-volta");

    // Avança com Alt+→ (o mesmo grafo da pasta) e pula para a raiz pela trilha
    alt(&mut h, Key::Right);
    assert_eq!(grafo_visivel(&h, &f), pasta);
    h.press(Key::Backspace);
    h.settle();
    assert_eq!(grafo_visivel(&h, &f), raiz, "Backspace volta fora dos campos de texto");
}
// #endregion
