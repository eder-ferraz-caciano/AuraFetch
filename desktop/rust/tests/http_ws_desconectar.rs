//! WebSocket: Desconectar funciona em qualquer estado, inclusive preso em "Conectando…" (um
//! servidor que aceita o TCP e nunca responde ao handshake).

use std::net::TcpListener;
use std::time::{Duration, Instant};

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
// Conectar, ficar em "Conectando…" e Desconectar na hora
#[test]
fn desconectar_enquanto_conecta() {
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

    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let mut presos = Vec::new();
        for c in ouvinte.incoming().flatten() {
            presos.push(c);
        }
    });
    f.cmbMetodo.set_item_index(&mut h.ui, 5);
    h.settle();
    digitar(&mut h, f.edtUrl.id(), &format!("ws://127.0.0.1:{porta}/ws"));
    assert!(h.ui.click(f.btnEnviar.id()));
    h.settle();
    h.advance(0.3);
    h.settle();
    assert_eq!(texto(&h, f.lblStatus.id()), "Conectando…");
    assert_eq!(texto(&h, f.btnEnviar.id()), "Desconectar");
    let inicio = Instant::now();
    assert!(h.ui.click(f.btnEnviar.id()));
    h.settle();
    assert_eq!(texto(&h, f.lblStatus.id()), "Desconectado");
    assert_eq!(texto(&h, f.btnEnviar.id()), "Conectar");
    assert!(inicio.elapsed() < Duration::from_secs(2));
    let arquivo =
        aura_fetch::modulos::http::armazenamento::arquivo_padrao().expect("pasta de dados");
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}
// #endregion
