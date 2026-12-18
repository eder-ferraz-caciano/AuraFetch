//! HTTP: trocar de item durante o envio não perde nada. A requisição continua, a resposta
//! fica guardada para ela (e no histórico) e aparece de novo ao voltar ao item (QA r12).

use std::io::{Read, Write};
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
// Envia em A, abre B no meio, volta para A
#[test]
fn trocar_de_item_nao_perde_o_envio() {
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
        for c in ouvinte.incoming() {
            let Ok(mut c) = c else { break };
            std::thread::spawn(move || {
                let mut b = [0u8; 2048];
                let _ = c.read(&mut b);
                std::thread::sleep(Duration::from_millis(800));
                let _ = write!(c, "HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\nresposta1");
            });
        }
    });
    digitar(
        &mut h,
        f.edtUrl.id(),
        &format!("http://127.0.0.1:{porta}/lento"),
    );
    assert!(h.ui.click(f.btnEnviar.id()));
    h.settle();
    assert_eq!(texto(&h, f.btnEnviar.id()), "Cancelar");

    // B: nova requisição, sem resposta e com Enviar; enviar avisa que A ainda está no ar
    assert!(h.ui.click(f.btnNovaRequisicao.id()));
    h.settle();
    assert_eq!(texto(&h, f.btnEnviar.id()), "Enviar");
    assert_eq!(texto(&h, f.lblStatus.id()), "Resposta");
    assert!(h.ui.click(f.btnEnviar.id()));
    h.settle();
    assert!(
        texto(&h, f.lblAviso.id()).contains("ainda está sendo enviada"),
        "{}",
        texto(&h, f.lblAviso.id())
    );

    // De volta a A: ainda esperando, com Cancelar; depois a resposta aparece
    assert!(h.ui.set_focus(f.trvColecao.id()));
    h.press(Key::Up);
    h.settle();
    assert_eq!(texto(&h, f.btnEnviar.id()), "Cancelar");
    assert_eq!(texto(&h, f.lblStatus.id()), "Enviando…");
    esperar(&mut h, |h| texto(h, f.lblStatus.id()).starts_with('✔'));
    assert_eq!(texto(&h, f.memResposta.id()), "resposta1");

    // B e A de novo: a resposta de A continua lá
    h.press(Key::Down);
    h.settle();
    assert_eq!(texto(&h, f.lblStatus.id()), "Resposta");
    h.press(Key::Up);
    h.settle();
    assert!(texto(&h, f.lblStatus.id()).starts_with('✔'));
    assert_eq!(texto(&h, f.memResposta.id()), "resposta1");
    let arquivo = aura_fetch::modulos::http::armazenamento::arquivo_padrao();
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}
// #endregion
