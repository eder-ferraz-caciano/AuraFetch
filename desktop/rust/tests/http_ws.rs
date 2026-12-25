//! HTTP, WebSocket e GraphQL: conecta num eco local, envia e recebe, desconecta; e manda
//! uma query GraphQL com variáveis, que chega como JSON {query, variables}.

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
// WebSocket: conecta, envia, recebe o eco e desconecta; GraphQL vai como JSON
#[test]
fn websocket_e_graphql() {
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

    // Eco de WebSocket
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let (s, _) = ouvinte.accept().unwrap();
        let mut ws = tungstenite::accept(s).unwrap();
        while let Ok(m) = ws.read() {
            if m.is_text() {
                let t = m.into_text().unwrap();
                ws.send(tungstenite::Message::text(format!("eco: {t}")))
                    .unwrap();
            } else if m.is_close() {
                break;
            }
        }
    });
    f.cmbMetodo.set_item_index(&mut h.ui, 5);
    h.settle();
    assert_eq!(texto(&h, f.btnEnviar.id()), "Conectar");
    assert_eq!(
        h.ui.get_prop(f.pnlWs.id(), "visible").unwrap(),
        PropValue::Bool(true)
    );
    digitar(
        &mut h,
        f.edtUrl.id(),
        &format!("ws://127.0.0.1:{porta}/chat"),
    );
    assert!(h.ui.click(f.btnEnviar.id()));
    esperar(&mut h, |h| texto(h, f.lblStatus.id()) == "✔ Conectado");
    assert_eq!(texto(&h, f.btnEnviar.id()), "Desconectar");
    digitar(&mut h, f.edtWsMensagem.id(), "oi {{base_url}}");
    assert!(h.ui.click(f.btnWsEnviar.id()));
    esperar(&mut h, |h| texto(h, f.memResposta.id()).contains("eco: oi"));
    let conversa = texto(&h, f.memResposta.id());
    assert!(
        conversa.contains("→ ") && conversa.contains("oi https://jsonplaceholder.typicode.com"),
        "{conversa}"
    );
    assert!(
        conversa.contains("← ")
            && conversa.contains("eco: oi https://jsonplaceholder.typicode.com"),
        "{conversa}"
    );
    if let Ok(etapa) = std::env::var("AURAFETCH_FOTOS") {
        let pasta = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../docs/design/desktop")
            .join(etapa);
        std::fs::create_dir_all(&pasta).unwrap();
        h.save_png(pasta.join("http-websocket.png")).unwrap();
    }
    assert!(h.ui.click(f.btnEnviar.id()));
    esperar(&mut h, |h| texto(h, f.lblStatus.id()) == "Desconectado");
    assert_eq!(texto(&h, f.btnEnviar.id()), "Conectar");
    assert!(texto(&h, f.memConsole.id()).contains("✔ WebSocket conectado"));

    // GraphQL: POST com query e variáveis
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    let servidor = std::thread::spawn(move || {
        let (mut c, _) = ouvinte.accept().unwrap();
        c.set_read_timeout(Some(Duration::from_millis(300)))
            .unwrap();
        let mut tudo = Vec::new();
        let mut b = [0u8; 4096];
        while let Ok(n) = c.read(&mut b) {
            if n == 0 {
                break;
            }
            tudo.extend_from_slice(&b[..n]);
        }
        let corpo = String::from_utf8_lossy(&tudo)
            .split_once("\r\n\r\n")
            .map(|(_, c)| c.to_string())
            .unwrap_or_default();
        write!(c, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{corpo}", corpo.len()).unwrap();
    });
    f.cmbMetodo.set_item_index(&mut h.ui, 1);
    h.settle();
    assert_eq!(
        h.ui.get_prop(f.pnlWs.id(), "visible").unwrap(),
        PropValue::Bool(false)
    );
    digitar(
        &mut h,
        f.edtUrl.id(),
        &format!("http://127.0.0.1:{porta}/graphql"),
    );
    f.cmbCorpo.set_item_index(&mut h.ui, 5);
    h.settle();
    assert_eq!(
        h.ui.get_prop(f.pnlGraphqlVars.id(), "visible").unwrap(),
        PropValue::Bool(true)
    );
    digitar(
        &mut h,
        f.memCorpo.id(),
        "query($id: Int) { item(id: $id) { nome } }",
    );
    digitar(&mut h, f.memGraphqlVariaveis.id(), "{\"id\": 7}");
    assert!(h.ui.click(f.btnEnviar.id()));
    esperar(&mut h, |h| texto(h, f.lblStatus.id()).starts_with('✔'));
    servidor.join().unwrap();
    let enviado: serde_json::Value =
        serde_json::from_str(&texto(&h, f.memResposta.id())).expect("json");
    assert_eq!(
        enviado["query"],
        "query($id: Int) { item(id: $id) { nome } }"
    );
    assert_eq!(enviado["variables"]["id"], 7);

    let arquivo =
        aura_fetch::modulos::http::armazenamento::arquivo_padrao().expect("pasta de dados");
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}
// #endregion
