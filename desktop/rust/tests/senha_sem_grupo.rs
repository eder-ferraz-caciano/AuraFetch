//! Senha sem nenhum grupo marcado: a tela avisa e o handler não devolve erro (devolver Err
//! fazia o Aylis escrever "aylis: Escolha ao menos um tipo…" no stderr, QA r15).

use aura_fetch::generated::*;
use aylis::prelude::handles::Handle;
use aylis::prelude::{Key, KeyEvent, Modifiers, PropValue};

// #region Teste
#[test]
fn sem_grupo_avisa_sem_erro() {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1280.0, 800.0);
    h.settle();
    h.press_with(KeyEvent {
        key: Key::Char('6'),
        modifiers: Modifiers {
            ctrl: true,
            ..Default::default()
        },
        ..Default::default()
    });
    h.settle();
    h.advance(0.3);
    let _ = h.render_rgba();
    let abas = h.ui.find_path("frmGeradores.tabFerramentas").expect("abas");
    h.ui.set_prop(abas, "tab_index", 1i64).unwrap();
    h.settle();
    h.advance(0.3);
    let _ = h.render_rgba();
    let f = FrmSenha::components(&h.ui).expect("senha");
    for chk in [
        f.chkMinusculas.id(),
        f.chkMaiusculas.id(),
        f.chkNumeros.id(),
        f.chkSimbolos.id(),
    ] {
        h.ui.set_prop(chk, "checked", false).unwrap();
        h.settle();
    }
    let resultado = std::rc::Rc::new(std::cell::RefCell::new(None));
    let guarda = resultado.clone();
    h.ui.with_form::<FrmSenha>(f.form.id(), move |form, ui| {
        *guarda.borrow_mut() = Some(form.btnGerar_click(ui, form.btnGerar));
    });
    assert_eq!(*resultado.borrow(), Some(Ok(())));
    h.settle();
    assert_eq!(
        h.ui.get_prop(f.memSenhas.id(), "text").unwrap(),
        PropValue::String(String::new())
    );
}
// #endregion
