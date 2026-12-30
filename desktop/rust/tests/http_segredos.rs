//! Segredos do HTTP: o token digitado não vai para o workspace.json (fica no chaveiro; no
//! teste, num cofre em memória), o export sai sem ele e só o leva quando o usuário pede.

use aura_fetch::generated::*;
use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use aylis::prelude::{Key, KeyEvent, Modifiers, PropValue};

// #region Auxiliares
// Põe o texto e deixa os eventos de mudança rodarem
fn digitar(h: &mut Headless, id: aylis::prelude::ComponentId, valor: &str) {
    h.ui.set_prop(id, "text", valor).unwrap();
    h.settle();
}
// #endregion

// #region Teste
#[test]
fn token_fora_do_arquivo_e_do_export() {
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

    // Bearer com um token de verdade
    f.cmbAuth.set_item_index(&mut h.ui, 2);
    h.settle();
    digitar(&mut h, f.edtAuth1.id(), "tok-muito-secreto-123");
    h.ui.with_form::<FrmHttp>(f.form.id(), |form, ui| {
        form.tmrGravar_timer(ui, form.tmrGravar);
    });
    h.settle();

    // O arquivo da coleção não tem o token
    let arquivo =
        aura_fetch::modulos::http::armazenamento::arquivo_padrao().expect("pasta de dados");
    let gravado = { aura_fetch::modulos::http::armazenamento::esperar_gravacoes(); std::fs::read_to_string(&arquivo) }.expect("workspace.json");
    assert!(
        !gravado.contains("tok-muito-secreto-123"),
        "token no arquivo"
    );
    assert!(gravado.contains(aura_fetch::modulos::http::segredos::MARCA));

    // O export sai sem ele e oferece incluir
    let destino = std::env::temp_dir().join(format!("af-seg-{}.json", std::process::id()));
    let caminho = destino.to_string_lossy().to_string();
    let c = caminho.clone();
    h.ui.with_form::<FrmHttp>(f.form.id(), move |form, ui| {
        form.dlgExportar_select(ui, form.dlgExportar, vec![c]);
    });
    h.settle();
    let exportado = std::fs::read_to_string(&destino).unwrap();
    assert!(
        !exportado.contains("tok-muito-secreto-123"),
        "token no export"
    );
    assert_eq!(
        h.ui.get_prop(f.pnlConfirma.id(), "visible").unwrap(),
        PropValue::Bool(true)
    );
    // Pedido explícito: agora vai
    assert!(h.ui.click(f.btnConfirmaSim.id()));
    h.settle();
    let exportado = std::fs::read_to_string(&destino).unwrap();
    assert!(exportado.contains("tok-muito-secreto-123"));
    std::fs::remove_file(&destino).ok();
    std::fs::remove_file(&arquivo).ok();
}
// #endregion
