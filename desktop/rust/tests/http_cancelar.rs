//! HTTP, envio em andamento: o Enviar vira Cancelar, um segundo clique cancela (não envia
//! outra requisição), a resposta atrasada é ignorada e o Enter na URL não cancela.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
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
// Avança o relógio até a condição valer (até 10 s)
fn esperar(h: &mut Headless, mut ok: impl FnMut(&Headless) -> bool) {
    let inicio = Instant::now();
    while !ok(h) && inicio.elapsed() < Duration::from_secs(10) {
        h.advance(0.1);
        std::thread::sleep(Duration::from_millis(20));
    }
}
// #endregion

// #region Teste
// Servidor lento (2 s) que conta as conexões
#[test]
fn enviar_vira_cancelar_e_nao_duplica() {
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
    let conexoes = Arc::new(AtomicUsize::new(0));
    let contador = conexoes.clone();
    std::thread::spawn(move || {
        for c in ouvinte.incoming() {
            let Ok(mut c) = c else { break };
            contador.fetch_add(1, Ordering::SeqCst);
            std::thread::spawn(move || {
                let mut b = [0u8; 2048];
                let _ = c.read(&mut b);
                std::thread::sleep(Duration::from_secs(2));
                let _ = write!(c, "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok");
            });
        }
    });
    digitar(
        &mut h,
        f.edtUrl.id(),
        &format!("http://127.0.0.1:{porta}/lento"),
    );

    // Primeiro clique envia; o botão vira Cancelar; Enter na URL não faz nada
    assert!(h.ui.click(f.btnEnviar.id()));
    h.settle();
    assert_eq!(texto(&h, f.btnEnviar.id()), "Cancelar");
    assert!(h.ui.set_focus(f.edtUrl.id()));
    h.press(Key::Enter);
    h.settle();
    assert_eq!(texto(&h, f.btnEnviar.id()), "Cancelar");
    // Com a máquina carregada, a conexão pode demorar: espera ela abrir antes de cancelar
    let inicio = Instant::now();
    while conexoes.load(Ordering::SeqCst) == 0 && inicio.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(20));
    }
    // Segundo clique cancela
    assert!(h.ui.click(f.btnEnviar.id()));
    h.settle();
    assert_eq!(texto(&h, f.btnEnviar.id()), "Enviar");
    assert_eq!(texto(&h, f.lblStatus.id()), "Cancelado.");
    // A resposta atrasada chega e é ignorada; só houve uma conexão
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_millis(2_600) {
        h.advance(0.1);
        std::thread::sleep(Duration::from_millis(20));
    }
    h.settle();
    assert_eq!(texto(&h, f.lblStatus.id()), "Cancelado.");
    assert_eq!(conexoes.load(Ordering::SeqCst), 1);
    // Depois de cancelar, Enviar envia de novo e mostra a resposta
    assert!(h.ui.click(f.btnEnviar.id()));
    esperar(&mut h, |h| texto(h, f.lblStatus.id()).starts_with('✔'));
    assert_eq!(texto(&h, f.btnEnviar.id()), "Enviar");
    assert_eq!(conexoes.load(Ordering::SeqCst), 2);
    let arquivo =
        aura_fetch::modulos::http::armazenamento::arquivo_padrao().expect("pasta de dados");
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}
// #endregion
