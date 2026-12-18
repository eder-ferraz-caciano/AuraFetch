//! Etiquetas: digitar o dado de um elemento caractere por caractere aplica todos (no QA r6, o
//! ^CI28 entrava na frente da lista na primeira tecla e as seguintes iam para outro elemento).

use aura_fetch::generated::*;
use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use aylis::prelude::{Key, KeyEvent, Modifiers};

// #region Auxiliares
// Abre as Etiquetas pelo Ctrl+8
fn abrir_etiquetas(h: &mut Headless) {
    h.press_with(KeyEvent {
        key: Key::Char('8'),
        modifiers: Modifiers {
            ctrl: true,
            ..Default::default()
        },
        ..Default::default()
    });
    h.settle();
    h.advance(0.3);
    let _ = h.render_rgba();
}

// O índice do primeiro item da lista que começa com `prefixo`
fn indice_do_item(h: &Headless, lista: aylis::prelude::ComponentId, prefixo: &str) -> i64 {
    let itens = match h.ui.get_prop(lista, "items").expect("items") {
        aylis::prelude::PropValue::String(texto) => texto,
        outro => panic!("items: {outro:?}"),
    };
    itens
        .split(';')
        .position(|l| l.starts_with(prefixo))
        .unwrap_or_else(|| panic!("sem {prefixo} em {itens}")) as i64
}
// #endregion

// #region Teste
// Cada tecla digitada no dado vai para o código, mesmo com o ^CI28 entrando na primeira
#[test]
fn digitar_o_dado_aplica_todas_as_teclas() {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1200.0, 800.0);
    h.settle();
    abrir_etiquetas(&mut h);
    let f = FrmZplDpl::components(&h.ui).expect("etiquetas");
    f.cmbLinguagem.set_item_index(&mut h.ui, 0);
    h.settle();
    h.ui.click(f.btnModelo.id());
    h.settle();
    let indice = indice_do_item(&h, f.lstElementos.id(), "Texto: NOME DO PRODUTO");
    f.lstElementos.set_item_index(&mut h.ui, indice);
    h.settle();
    assert!(h.ui.set_focus(f.edtDado.id()));
    // O cursor vai para o fim e cada letra é uma tecla separada
    h.press(Key::End);
    for letra in ["A", "B", "C"] {
        h.type_text(letra);
        h.settle();
    }
    let codigo = f.memCodigo.text(&h.ui);
    assert!(codigo.contains("^FDNOME DO PRODUTOABC^FS"), "{codigo}");
    assert_eq!(f.edtDado.text(&h.ui), "NOME DO PRODUTOABC");

    // Modelo de novo: nada escolhido e o campo vazio (o texto antigo não volta)
    h.ui.click(f.btnModelo.id());
    h.settle();
    assert_eq!(f.edtDado.text(&h.ui), "");
    f.lstElementos.set_item_index(&mut h.ui, indice);
    h.settle();
    assert_eq!(f.edtDado.text(&h.ui), "NOME DO PRODUTO");
}
// #endregion
