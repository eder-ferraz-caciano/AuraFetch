//! JSON ↔ YAML e Codificar: o "Copiar resultado" começa desligado e, sem resultado, não diz
//! "Copiado.".

use aura_fetch::generated::*;
use aylis::prelude::PropValue;
use aylis::prelude::handles::Handle;

// #region Teste
#[test]
fn copiar_desligado_sem_resultado() {
    let mut app = aura_fetch::app_de_teste().expect("app");
    FrmTexto::create(&mut app.ui).expect("texto");
    let mut h = app.headless();
    h.settle();
    let j = FrmJsonYaml::components(&h.ui).expect("jsonyaml");
    assert_eq!(
        h.ui.get_prop(j.btnCopiar.id(), "enabled").unwrap(),
        PropValue::Bool(false)
    );
    // Mesmo chamado direto (atalho, MCP), sem resultado não copia
    h.ui.with_form::<FrmJsonYaml>(j.form.id(), |form, ui| {
        let _ = form.btnCopiar_click(ui, form.btnCopiar);
    });
    h.settle();
    let info = match h.ui.get_prop(j.lblInfo.id(), "text").unwrap() {
        PropValue::String(t) => t,
        outro => panic!("{outro:?}"),
    };
    assert_eq!(info, "Nada para copiar: o resultado está vazio.");
    // Com resultado, liga
    j.memEntrada.set_text(&mut h.ui, "{\"a\": 1}");
    h.settle();
    assert_eq!(
        h.ui.get_prop(j.btnCopiar.id(), "enabled").unwrap(),
        PropValue::Bool(true)
    );
}
// #endregion
