//! HTTP, importar e exportar: cURL colado vira requisição, a aba Código mostra o snippet,
//! o workspace exportado volta pelo importador, e um arquivo ruim dá erro em português.

use aura_fetch::generated::*;
use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use aylis::prelude::{Key, KeyEvent, Modifiers, PropValue};

// #region Auxiliares
// O texto de uma propriedade
fn texto(h: &Headless, id: aylis::prelude::ComponentId) -> String {
    match h.ui.get_prop(id, "text") {
        Ok(PropValue::String(t)) => t,
        outro => panic!("text: {outro:?}"),
    }
}

// Põe o texto e deixa os eventos de mudança rodarem
fn digitar(h: &mut Headless, id: aylis::prelude::ComponentId, valor: &str) {
    h.ui.set_prop(id, "text", valor).unwrap();
    h.settle();
}
// #endregion

// #region Teste
// Cola um cURL, vê o snippet em Python, exporta e importa o workspace de volta
#[test]
fn curl_codigo_exportar_e_importar() {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1280.0, 800.0);
    h.settle();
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

    // cURL ruim: o painel fica aberto com o erro
    assert!(h.ui.click(f.btnColarCurl.id()));
    h.settle();
    digitar(&mut h, f.memCurl.id(), "wget http://x");
    assert!(h.ui.click(f.btnCurlCriar.id()));
    h.settle();
    assert!(texto(&h, f.lblCurl.id()).starts_with("✖ O texto não começa com curl"));
    // cURL bom: requisição nova, aberta, com bearer e corpo
    digitar(
        &mut h,
        f.memCurl.id(),
        "curl 'http://h/v1/itens?a=1' -H 'Authorization: Bearer t' --data-raw '{\"n\":1}'",
    );
    assert!(h.ui.click(f.btnCurlCriar.id()));
    h.settle();
    assert_eq!(
        h.ui.get_prop(f.pnlCurl.id(), "visible").unwrap(),
        PropValue::Bool(false)
    );
    assert_eq!(texto(&h, f.edtNome.id()), "v1/itens");
    assert_eq!(texto(&h, f.edtUrl.id()), "http://h/v1/itens?a=1");
    assert_eq!(
        h.ui.get_prop(f.cmbAuth.id(), "item_index").unwrap(),
        PropValue::Int(2)
    );

    // Aba Código em Python
    f.tabResposta.set_tab_index(&mut h.ui, 3);
    h.settle();
    f.cmbCodigo.set_item_index(&mut h.ui, 2);
    h.settle();
    let codigo = texto(&h, f.memCodigoGerado.id());
    assert!(
        codigo.contains("url = \"http://h/v1/itens?a=1\""),
        "{codigo}"
    );
    assert!(
        codigo.contains("\"Authorization\": \"Bearer t\""),
        "{codigo}"
    );
    if let Ok(etapa) = std::env::var("AURAFETCH_FOTOS") {
        let pasta = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../docs/design/desktop")
            .join(etapa);
        std::fs::create_dir_all(&pasta).unwrap();
        h.save_png(pasta.join("http-codigo.png")).unwrap();
    }

    // Exportar e importar de volta: dois workspaces com o mesmo nome e ids diferentes
    let arquivo =
        aura_fetch::modulos::http::armazenamento::arquivo_padrao().expect("pasta de dados");
    let exportado = arquivo.with_file_name("exportado.json");
    let destino = exportado.to_string_lossy().to_string();
    h.ui.with_form::<FrmHttp>(f.form.id(), move |form, ui| {
        form.dlgExportar_select(ui, form.dlgExportar, vec![destino])
    });
    h.settle();
    let texto_exportado = std::fs::read_to_string(&exportado).expect("exportado");
    assert!(texto_exportado.contains("\"collection\"") && texto_exportado.contains("\"v1/itens\""));
    let origem = exportado.to_string_lossy().to_string();
    h.ui.with_form::<FrmHttp>(f.form.id(), move |form, ui| {
        form.importar_arquivo(ui, &origem)
    });
    h.settle();
    assert!(
        texto(&h, f.memConsole.id())
            .contains("1 workspace importado de AuraFetch (Meu workspace).")
    );
    assert_eq!(texto(&h, f.edtNome.id()), "Meu workspace (2)");

    // Arquivo ruim: erro em português no console
    let ruim = arquivo.with_file_name("ruim.json");
    std::fs::write(&ruim, "{ nada").unwrap();
    let origem = ruim.to_string_lossy().to_string();
    h.ui.with_form::<FrmHttp>(f.form.id(), move |form, ui| {
        form.importar_arquivo(ui, &origem)
    });
    h.settle();
    assert!(
        texto(&h, f.memConsole.id()).contains("✖ Não importou: O arquivo não é um JSON válido")
    );
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}
// #endregion
