//! HTTP, script da pasta: roda no processo isolado, faz login por fetch num servidor local,
//! guarda o token no ambiente ativo e mostra os testes no Console.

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
// Script de login: fetch → setEnv → teste; o token aparece no ambiente do workspace
#[test]
fn script_da_pasta_guarda_token() {
    aura_fetch::modulos::http::script::usar_executavel(env!("CARGO_BIN_EXE_aura_fetch"));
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
        let (mut c, _) = ouvinte.accept().unwrap();
        let mut b = [0u8; 4096];
        let _ = c.read(&mut b);
        let corpo = "{\"token\":\"t-9\"}";
        write!(c, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{corpo}", corpo.len()).unwrap();
    });

    assert!(h.ui.click(f.btnNovaPasta.id()));
    h.settle();
    f.tabPasta.set_tab_index(&mut h.ui, 3);
    h.settle();
    digitar(
        &mut h,
        f.memScript.id(),
        &format!(
            "const r = await fetch('http://127.0.0.1:{porta}/login', {{ method: 'POST', body: '{{}}' }});\n\
             const d = await r.json();\n\
             aurafetch.setEnv('token', d.token);\n\
             pm.test('login ok', () => pm.expect(r.status).to.equal(200));\n\
             console.log('token novo:', d.token);"
        ),
    );
    assert!(h.ui.click(f.btnRodarScript.id()));
    esperar(&mut h, |h| {
        texto(h, f.lblScript.id()).starts_with('✔') || texto(h, f.lblScript.id()).starts_with('✖')
    });
    assert!(
        texto(&h, f.lblScript.id()).starts_with("✔ 1 teste passou em"),
        "{}",
        texto(&h, f.lblScript.id())
    );
    let console = texto(&h, f.memConsole.id());
    assert!(console.contains("✔ teste: login ok"), "{console}");
    assert!(console.contains("token novo: t-9"), "{console}");
    assert!(
        console.contains("Variável de ambiente 'token' salva"),
        "{console}"
    );
    assert!(texto(&h, f.memSaidaScript.id()).contains("token novo: t-9"));
    if let Ok(etapa) = std::env::var("AURAFETCH_FOTOS") {
        let pasta = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../docs/design/desktop")
            .join(etapa);
        std::fs::create_dir_all(&pasta).unwrap();
        h.save_png(pasta.join("http-script.png")).unwrap();
    }
    // Um erro de sintaxe aparece em português ao lado do botão
    digitar(&mut h, f.memScript.id(), "let = ;");
    assert!(h.ui.click(f.btnRodarScript.id()));
    esperar(&mut h, |h| texto(h, f.lblScript.id()).starts_with('✖'));
    assert!(
        texto(&h, f.lblScript.id()).starts_with("✖ Erro de sintaxe"),
        "{}",
        texto(&h, f.lblScript.id())
    );

    // O token está no ambiente ativo do workspace
    let arquivo = aura_fetch::modulos::http::armazenamento::arquivo_padrao();
    let banco = aura_fetch::modulos::http::armazenamento::carregar(&arquivo).unwrap();
    let ambiente = &banco.collection[0]
        .workspace_config
        .as_ref()
        .unwrap()
        .environments[0];
    assert!(
        ambiente
            .variables
            .iter()
            .any(|v| v.key == "token" && v.value == "t-9")
    );
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}
// #endregion
