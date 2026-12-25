//! QA r3: o MCP de QA ganha qa_captura (PNG da janela ou de um componente) e qa_avisos (os
//! toasts, que o MCP não lia).

use aura_fetch::generated::FrmPrincipal;
use aylis::prelude::EventArgs;
use aylis::prelude::handles::Handle;

// #region Teste
// A captura grava um PNG de verdade; caminho relativo é recusado; o aviso aparece na lista
#[test]
fn captura_e_avisos() {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1100.0, 700.0);
    h.settle();
    let _ = h.render_rgba();
    let p = FrmPrincipal::components(&h.ui).expect("principal");
    let destino = std::env::temp_dir().join(format!("af-qa-captura-{}.png", std::process::id()));
    let args =
        EventArgs::Text(serde_json::json!({ "caminho": destino.to_string_lossy() }).to_string());
    h.ui.fire(p.mcpQaCaptura.id(), "on_execute", &args);
    h.settle();
    let png = std::fs::read(&destino).expect("gravou o PNG");
    assert_eq!(&png[1..4], b"PNG");
    let largura = u32::from_be_bytes([png[16], png[17], png[18], png[19]]);
    assert!(largura >= 1000, "a janela inteira: {largura} px");
    std::fs::remove_file(&destino).ok();
    let ruim = EventArgs::Text(r#"{"caminho":"relativo.png"}"#.into());
    h.ui.fire(p.mcpQaCaptura.id(), "on_execute", &ruim);
    h.settle();
    assert!(!std::path::Path::new("relativo.png").exists());

    aura_fetch::compartilhado::avisos::erro(&mut h.ui, "Importar", "arquivo vazio");
    let lista = aura_fetch::compartilhado::avisos::recentes(5);
    assert_eq!(lista[0].0, "Importar");
    assert_eq!(lista[0].1, "arquivo vazio");
    assert_eq!(lista[0].2, "erro");
}
// #endregion
