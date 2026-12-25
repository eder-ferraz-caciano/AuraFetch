//! HTTP, excluir e confirmar: o botão e a tecla Delete pedem confirmação numa barra da
//! própria tela (sem diálogo do sistema); Cancelar mantém; Excluir tira da árvore e do arquivo.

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

// #endregion

// #region Teste
// Excluir pelo botão e pelo Delete, desistir e confirmar
#[test]
fn excluir_com_confirmacao_na_tela() {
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
    let visivel = |h: &Headless| {
        h.ui.get_prop(f.pnlConfirma.id(), "visible").unwrap() == PropValue::Bool(true)
    };
    assert_eq!(texto(&h, f.edtNome.id()), "Exemplo: buscar um todo");

    // Botão: pede; Cancelar desiste
    assert!(h.ui.click(f.btnExcluir.id()));
    h.settle();
    assert!(visivel(&h));
    assert!(
        texto(&h, f.lblConfirma.id())
            .starts_with("Excluir a requisição \"Exemplo: buscar um todo\"?")
    );
    assert!(h.ui.click(f.btnConfirmaNao.id()));
    h.settle();
    assert!(!visivel(&h));
    assert_eq!(texto(&h, f.edtNome.id()), "Exemplo: buscar um todo");

    // Delete na árvore: pede; Excluir tira e abre o workspace
    assert!(h.ui.set_focus(f.trvColecao.id()));
    h.press(Key::Delete);
    h.settle();
    assert!(visivel(&h));
    assert!(h.ui.click(f.btnConfirmaSim.id()));
    h.settle();
    assert!(!visivel(&h));
    assert_eq!(texto(&h, f.edtNome.id()), "Meu workspace");
    let arquivo =
        aura_fetch::modulos::http::armazenamento::arquivo_padrao().expect("pasta de dados");
    let banco = aura_fetch::modulos::http::armazenamento::carregar(&arquivo).unwrap();
    assert!(
        banco.collection[0].children.as_ref().unwrap().is_empty(),
        "a requisição saiu do arquivo"
    );

    // Limpar histórico também confirma
    assert!(h.ui.click(f.btnLimparHistorico.id()));
    h.settle();
    assert!(
        visivel(&h)
            || h.ui.get_prop(f.btnLimparHistorico.id(), "enabled").unwrap()
                == PropValue::Bool(false)
    );
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}
// #endregion
