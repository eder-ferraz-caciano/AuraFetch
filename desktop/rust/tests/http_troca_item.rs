//! Trocar de item: o WebSocket continua conectado e com as mensagens, o GET aberto não herda
//! o status do WS, e a resposta HTTP volta ao reabrir a requisição. Trocar durante o envio
//! não perde nada: a resposta fica guardada (e no histórico) para o item.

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
// WS conectado → abre outra requisição → envia GET → volta ao WS e ao GET
#[test]
fn trocar_de_item_mantem_ws_e_resposta() {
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

    // Eco de WebSocket que conta os "close" recebidos
    let fechou = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let marca = fechou.clone();
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta_ws = ouvinte.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let (s, _) = ouvinte.accept().unwrap();
        let mut ws = tungstenite::accept(s).unwrap();
        while let Ok(m) = ws.read() {
            if m.is_text() {
                let t = m.into_text().unwrap();
                ws.send(tungstenite::Message::text(format!("eco: {t}")))
                    .unwrap();
            } else if m.is_close() {
                marca.store(true, std::sync::atomic::Ordering::SeqCst);
                break;
            }
        }
    });
    // HTTP simples
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta_http = ouvinte.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for c in ouvinte.incoming() {
            let Ok(mut c) = c else { break };
            let mut b = [0u8; 4096];
            let _ = c.read(&mut b);
            let _ = write!(
                c,
                "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 5\r\n\r\nolá!"
            );
        }
    });

    // Requisição WS conectada, com uma mensagem
    assert!(h.ui.click(f.btnNovaRequisicao.id()));
    h.settle();
    digitar(&mut h, f.edtNome.id(), "Canal");
    f.cmbMetodo.set_item_index(&mut h.ui, 5);
    h.settle();
    assert_eq!(texto(&h, f.btnEnviar.id()), "Conectar");
    digitar(
        &mut h,
        f.edtUrl.id(),
        &format!("ws://127.0.0.1:{porta_ws}/c"),
    );
    assert!(h.ui.click(f.btnEnviar.id()));
    esperar(&mut h, |h| texto(h, f.lblStatus.id()) == "✔ Conectado");
    digitar(&mut h, f.edtWsMensagem.id(), "um");
    assert!(h.ui.click(f.btnWsEnviar.id()));
    esperar(&mut h, |h| texto(h, f.memResposta.id()).contains("eco: um"));

    // Outra requisição (GET): não herda o status do WS e envia normalmente
    assert!(h.ui.click(f.btnNovaRequisicao.id()));
    h.settle();
    digitar(&mut h, f.edtNome.id(), "Página");
    h.advance(0.5);
    assert!(
        !fechou.load(std::sync::atomic::Ordering::SeqCst),
        "trocar de item fechou o WS"
    );
    assert_ne!(texto(&h, f.lblStatus.id()), "Desconectado");
    assert_eq!(texto(&h, f.btnEnviar.id()), "Enviar");
    digitar(
        &mut h,
        f.edtUrl.id(),
        &format!("http://127.0.0.1:{porta_http}/p"),
    );
    assert!(h.ui.click(f.btnEnviar.id()));
    esperar(&mut h, |h| texto(h, f.lblStatus.id()).contains("200"));
    assert!(
        !fechou.load(std::sync::atomic::Ordering::SeqCst),
        "Enviar no GET fechou o WS"
    );

    // Volta ao WS (item de cima na árvore): continua conectado, com as mensagens
    assert!(h.ui.set_focus(f.trvColecao.id()));
    h.press(Key::Up);
    h.settle();
    assert_eq!(texto(&h, f.edtNome.id()), "Canal");
    assert_eq!(texto(&h, f.lblStatus.id()), "✔ Conectado");
    assert_eq!(texto(&h, f.btnEnviar.id()), "Desconectar");
    assert!(
        texto(&h, f.memResposta.id()).contains("eco: um"),
        "{}",
        texto(&h, f.memResposta.id())
    );
    digitar(&mut h, f.edtWsMensagem.id(), "dois");
    assert!(h.ui.click(f.btnWsEnviar.id()));
    esperar(&mut h, |h| {
        texto(h, f.memResposta.id()).contains("eco: dois")
    });

    // Volta ao GET: a resposta continua lá
    h.press(Key::Down);
    h.settle();
    assert_eq!(texto(&h, f.edtNome.id()), "Página");
    assert!(
        texto(&h, f.lblStatus.id()).contains("200"),
        "{}",
        texto(&h, f.lblStatus.id())
    );
    assert!(
        texto(&h, f.memResposta.id()).contains("olá!"),
        "{}",
        texto(&h, f.memResposta.id())
    );

    // Desconectar no WS fecha de verdade
    h.press(Key::Up);
    h.settle();
    assert!(h.ui.click(f.btnEnviar.id()));
    esperar(&mut h, |h| texto(h, f.lblStatus.id()) == "Desconectado");
    esperar(&mut h, |_| fechou.load(std::sync::atomic::Ordering::SeqCst));
    assert!(fechou.load(std::sync::atomic::Ordering::SeqCst));
    let arquivo =
        aura_fetch::modulos::http::armazenamento::arquivo_padrao().expect("pasta de dados");
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}
// #endregion

// Respostas grandes: só as 2 mais novas guardam o corpo; a antiga pede para enviar de novo
#[test]
fn respostas_grandes_antigas_nao_ficam_na_memoria() {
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
        let corpo = "x".repeat(2 * 1024 * 1024);
        for c in ouvinte.incoming() {
            let Ok(mut c) = c else { break };
            let mut b = [0u8; 4096];
            let _ = c.read(&mut b);
            let _ = write!(
                c,
                "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{corpo}",
                corpo.len()
            );
        }
    });
    for nome in ["G1", "G2", "G3"] {
        assert!(h.ui.click(f.btnNovaRequisicao.id()));
        h.settle();
        digitar(&mut h, f.edtNome.id(), nome);
        digitar(
            &mut h,
            f.edtUrl.id(),
            &format!("http://127.0.0.1:{porta}/{nome}"),
        );
        assert!(h.ui.click(f.btnEnviar.id()));
        esperar(&mut h, |h| texto(h, f.lblStatus.id()).contains("200"));
    }
    // G1 (a mais antiga) não guardou o corpo; G2 guardou
    assert!(h.ui.set_focus(f.trvColecao.id()));
    h.press(Key::Up);
    h.settle();
    assert_eq!(texto(&h, f.edtNome.id()), "G2");
    assert!(
        texto(&h, f.lblStatus.id()).contains("200"),
        "{}",
        texto(&h, f.lblStatus.id())
    );
    h.press(Key::Up);
    h.settle();
    assert_eq!(texto(&h, f.edtNome.id()), "G1");
    let status = texto(&h, f.lblStatus.id());
    assert!(
        status.starts_with("A resposta (2,0 MB) não ficou guardada, para economizar memória."),
        "{status}"
    );
    assert!(!status.contains('✖') && !status.ends_with(','), "{status}");
    let prop = |h: &Headless, n: &str| match h.ui.get_prop(f.estResposta.id(), n).unwrap() {
        PropValue::String(t) => t,
        outro => panic!("{outro:?}"),
    };
    assert_eq!(prop(&h, "title"), "Resposta não guardada");
    assert_eq!(prop(&h, "action"), "Enviar de novo");
    // O botão reenvia e a resposta volta
    h.ui.with_form::<FrmHttp>(f.form.id(), |form, ui| {
        form.estResposta_action(ui, form.estResposta)
    });
    esperar(&mut h, |h| texto(h, f.lblStatus.id()).contains("200"));
    let arquivo =
        aura_fetch::modulos::http::armazenamento::arquivo_padrao().expect("pasta de dados");
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}

// #region Durante o envio
// Trocar de item durante o envio: a requisição continua e a resposta volta (QA r12)
mod durante_o_envio {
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
        let arquivo =
            aura_fetch::modulos::http::armazenamento::arquivo_padrao().expect("pasta de dados");
        std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
    }
    // #endregion
}
// #endregion
