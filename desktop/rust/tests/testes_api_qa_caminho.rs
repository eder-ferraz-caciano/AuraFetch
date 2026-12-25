//! Modo QA na tela Testes de API (Ctrl+0): o campo de caminho aparece e Abrir pasta,
//! Importar e Exportar usam o caminho dele em vez do diálogo nativo.

use aura_fetch::generated::FrmTestesApi;
use aylis::prelude::handles::Handle;
use aylis::prelude::{Key, KeyEvent, Modifiers, PropValue};

// #region Teste
// Abre a pasta, importa uma coleção e exporta o relatório só pelo campo de QA
#[test]
fn abre_importa_e_exporta_por_caminho_no_modo_qa() {
    let dir = std::env::temp_dir().join(format!("af-qa-testes-api-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(dir.join("suites")).unwrap();
    std::fs::write(
        dir.join("suites/a.yaml"),
        "nome: A\ncasos:\n  - nome: Um\n    pedido: { url: \"http://127.0.0.1:1/x\" }\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("colecao.json"),
        r#"{"info":{"name":"Col","schema":"https://schema.getpostman.com/json/collection/v2.1.0/collection.json"},"item":[{"name":"Ping","request":{"method":"GET","url":"http://x/ping"}}]}"#,
    )
    .unwrap();
    // SAFETY: este binário de teste tem um só teste
    unsafe {
        std::env::set_var("AURAFETCH_QA_TOKEN", "qa-teste-0123456789abcdef");
        std::env::set_var("AURAFETCH_DADOS", dir.join("dados"));
        let porta = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        std::env::set_var("AURAFETCH_QA_PORTA", porta.to_string());
    }
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1280.0, 800.0);
    h.settle();
    h.press_with(KeyEvent {
        key: Key::Char('0'),
        modifiers: Modifiers {
            ctrl: true,
            ..Default::default()
        },
        ..Default::default()
    });
    h.settle();
    h.advance(0.3);
    let _ = h.render_rgba();
    let f = FrmTestesApi::components(&h.ui).expect("tela");
    assert_eq!(
        h.ui.get_prop(f.edtQaCaminho.id(), "visible").unwrap(),
        PropValue::Bool(true)
    );
    let digitar = |h: &mut aylis::headless::Headless, c: &std::path::Path| {
        h.ui.set_prop(f.edtQaCaminho.id(), "text", c.to_string_lossy().to_string())
            .unwrap();
    };
    digitar(&mut h, &dir.join("suites"));
    assert!(h.ui.click(f.btnAbrirPasta.id()));
    h.settle();
    assert!(f.btnRodarTudo.enabled(&h.ui), "a pasta abriu sem diálogo");

    digitar(&mut h, &dir.join("colecao.json"));
    assert!(h.ui.click(f.btnImportar.id()));
    h.settle();
    let suites: Vec<_> = std::fs::read_dir(dir.join("suites"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    assert!(suites.len() == 2, "importou sem diálogo: {suites:?}");

    // Roda (conexão recusada) e exporta o JUnit pelo campo
    h.ui.click(f.btnRodarTudo.id());
    let inicio = std::time::Instant::now();
    while f.btnCancelar.enabled(&h.ui) || !f.lblResumo.text(&h.ui).contains("casos") {
        h.advance(0.1);
        std::thread::sleep(std::time::Duration::from_millis(20));
        assert!(inicio.elapsed().as_secs() < 15, "a execução não terminou");
    }
    let junit = dir.join("r.xml");
    digitar(&mut h, &junit);
    assert!(h.ui.click(f.btnExportar.id()));
    h.settle();
    let xml = std::fs::read_to_string(&junit).expect("exportou sem diálogo");
    assert!(xml.contains("<testsuites"), "{xml}");

    // QA r7: exportar por cima de um relatório existente pergunta; Cancelar não grava,
    // Sobrescrever grava
    std::fs::write(&junit, "ANTIGO").unwrap();
    digitar(&mut h, &junit);
    h.ui.click(f.btnExportar.id());
    h.settle();
    assert!(
        f.pnlSujo.visible(&h.ui) && f.lblSujo.text(&h.ui).contains("já existe"),
        "{}",
        f.lblSujo.text(&h.ui)
    );
    h.ui.click(f.btnSujoCancelar.id());
    h.settle();
    assert_eq!(std::fs::read_to_string(&junit).unwrap(), "ANTIGO");
    h.ui.click(f.btnExportar.id());
    h.settle();
    h.ui.click(f.btnSujoSalvar.id());
    h.settle();
    assert!(
        std::fs::read_to_string(&junit)
            .unwrap()
            .contains("<testsuites")
    );

    // Caminho relativo é recusado (não grava na pasta de trabalho)
    digitar(&mut h, std::path::Path::new("relativo.xml"));
    h.ui.click(f.btnExportar.id());
    h.settle();
    assert!(!std::path::Path::new("relativo.xml").exists());
    std::fs::remove_dir_all(&dir).ok();
}
// #endregion
