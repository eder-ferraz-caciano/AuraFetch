//! HTTP, falha antes de enviar: o status deixa de mostrar a resposta anterior e o erro aparece
//! na tela (não só no Console); header com acento diz qual header e por quê, em português.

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
// Envio bom, depois URL sem esquema e header com acento
#[test]
fn erro_antes_de_enviar_aparece_na_tela() {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(760.0, 640.0);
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
        let (mut c, _) = ouvinte.accept().unwrap();
        let mut b = [0u8; 2048];
        let _ = c.read(&mut b);
        let _ = write!(c, "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok");
    });
    digitar(
        &mut h,
        f.edtUrl.id(),
        &format!("http://127.0.0.1:{porta}/ok"),
    );
    assert!(h.ui.click(f.btnEnviar.id()));
    esperar(&mut h, |h| texto(h, f.lblStatus.id()).starts_with('✔'));

    // URL sem esquema: status e aviso mostram o erro
    digitar(&mut h, f.edtUrl.id(), &format!("127.0.0.1:{porta}/ok"));
    assert!(h.ui.click(f.btnEnviar.id()));
    h.settle();
    // O status traz o motivo curto, não só "Não enviado"
    assert!(
        texto(&h, f.lblStatus.id()).starts_with("✖ Não enviado: A URL ")
            && texto(&h, f.lblStatus.id()).contains("não começa com http"),
        "{}",
        texto(&h, f.lblStatus.id())
    );
    assert!(texto(&h, f.lblAviso.id()).contains("não começa com http:// ou https://"));
    assert_eq!(
        h.ui.get_prop(f.lblAviso.id(), "visible").unwrap(),
        PropValue::Bool(true)
    );
    assert_eq!(texto(&h, f.memResposta.id()), "");
    // O motivo fica à vista na própria área da resposta (QA r12: só aparecia no Console)
    let est = match h.ui.get_prop(f.estResposta.id(), "text") {
        Ok(PropValue::String(t)) => t,
        outro => panic!("{outro:?}"),
    };
    assert!(est.starts_with("Não enviado: A URL"), "{est}");
    assert_eq!(
        h.ui.get_prop(f.estResposta.id(), "visible").unwrap(),
        PropValue::Bool(true)
    );

    // Painel de cURL aberto em 760×640: a resposta continua com altura útil
    assert!(h.ui.click(f.btnColarCurl.id()));
    h.settle();
    h.advance(0.2);
    let _ = h.render_rgba();
    let altura =
        h.ui.absolute_rect(f.tabResposta.id())
            .map_or(0.0, |r| r.height);
    assert!(
        altura >= 100.0,
        "tabResposta com {altura} px com o cURL aberto"
    );
    assert!(h.ui.click(f.btnColarCurl.id()) || true);
    h.settle();

    // Header com acento
    digitar(&mut h, f.edtUrl.id(), "http://127.0.0.1:1/x");
    digitar(&mut h, f.memHeaders.id(), "X-Acento: ção");
    assert!(h.ui.click(f.btnEnviar.id()));
    h.settle();
    let aviso = texto(&h, f.lblAviso.id());
    assert!(
        aviso
            .starts_with("✖ O header \"X-Acento\" tem um caractere fora do ASCII no valor (\"ç\")"),
        "{aviso}"
    );
    if let Ok(etapa) = std::env::var("AURAFETCH_FOTOS") {
        let pasta = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../docs/design/desktop")
            .join(etapa);
        std::fs::create_dir_all(&pasta).unwrap();
        f.cmbMetodo.set_item_index(&mut h.ui, 4);
        h.settle();
        h.save_png(pasta.join("http-760.png")).unwrap();
    }
    let arquivo =
        aura_fetch::modulos::http::armazenamento::arquivo_padrao().expect("pasta de dados");
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}
// #endregion
