//! Runner declarativo na tela: passos da coleção, extração do token para o ambiente, uso no
//! passo seguinte, asserções, parar na primeira falha e exportar o relatório em JSON.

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

// #region Auxiliares do Runner
// Servidor: /login devolve o token; /me exige "Bearer t-9"
fn servidor() -> u16 {
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for c in ouvinte.incoming() {
            let Ok(mut c) = c else { break };
            std::thread::spawn(move || {
                let mut b = vec![0u8; 8192];
                let n = c.read(&mut b).unwrap_or(0);
                let pedido = String::from_utf8_lossy(&b[..n]).to_string();
                if pedido.starts_with("GET /lento") {
                    std::thread::sleep(std::time::Duration::from_secs(30));
                }
                let (status, corpo) = if pedido.starts_with("GET /erro") {
                    (
                        "500 Internal Server Error",
                        r#"{"erro": "quebrou"}"#.to_string(),
                    )
                } else if pedido.starts_with("POST /login") {
                    (
                        "200 OK",
                        r#"{"token": "t-9", "data": {"items": [{"id": 7}]}}"#.to_string(),
                    )
                } else if pedido
                    .to_ascii_lowercase()
                    .contains("authorization: bearer t-9")
                {
                    ("200 OK", r#"{"nome": "Ana Maria"}"#.to_string())
                } else {
                    ("401 Unauthorized", r#"{"erro": "sem token"}"#.to_string())
                };
                let _ = write!(
                    c,
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{corpo}",
                    corpo.len()
                );
            });
        }
    });
    porta
}

// Abre o workspace (topo da árvore) na aba Runner
fn abrir_workspace(h: &mut Headless, f: &FrmHttpComponents) {
    assert!(h.ui.set_focus(f.trvColecao.id()));
    for _ in 0..12 {
        h.press(Key::Up);
        h.settle();
    }
    assert_eq!(
        h.ui.get_prop(f.pnlWorkspace.id(), "visible").unwrap(),
        PropValue::Bool(true)
    );
    f.tabWorkspace.set_tab_index(&mut h.ui, 3);
    h.settle();
    h.advance(0.2);
    let _ = h.render_rgba();
}

// O texto de um CodeEditor/Memo
fn conteudo(h: &Headless, id: aylis::prelude::ComponentId) -> String {
    texto(h, id)
}
// #endregion

// #region Teste
// Login → token no ambiente → Perfil com o token; depois uma falha para no primeiro passo
#[test]
fn runner_extrai_confere_e_exporta() {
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
    let porta = servidor();

    // Duas requisições novas: Login (POST) e Perfil (com o token no header)
    assert!(h.ui.click(f.btnNovaRequisicao.id()));
    h.settle();
    digitar(&mut h, f.edtNome.id(), "Login");
    f.cmbMetodo.set_item_index(&mut h.ui, 1);
    h.settle();
    digitar(
        &mut h,
        f.edtUrl.id(),
        &format!("http://127.0.0.1:{porta}/login"),
    );
    assert!(h.ui.click(f.btnNovaRequisicao.id()));
    h.settle();
    digitar(&mut h, f.edtNome.id(), "Perfil");
    digitar(
        &mut h,
        f.edtUrl.id(),
        &format!("http://127.0.0.1:{porta}/me"),
    );
    digitar(&mut h, f.memHeaders.id(), "Authorization: Bearer {{token}}");

    abrir_workspace(&mut h, &f);
    // O combo lista as requisições; escolher uma insere o passo
    assert!(
        h.ui.set_prop(f.cmbRunnerPasso.id(), "item_index", 2i64)
            .is_ok()
    );
    h.settle();
    assert!(
        conteudo(&h, f.memRunner.id()).contains("passo Login"),
        "{}",
        conteudo(&h, f.memRunner.id())
    );

    let plano = "repetir 2\nparar na falha\n\npasso Login\n  token = json $.token -> ambiente\n  primeiro = json data.items[0].id -> global\n  espera status = 200\n  espera json $.token = t-9\n  espera tempo < 5s\n\npasso Perfil\n  espera status = 200\n  espera json $.nome contém maria\n  espera json $.nome != x\n  espera header content-type contém json\n";
    digitar(&mut h, f.memRunner.id(), plano);
    assert!(
        texto(&h, f.lblRunner.id()).starts_with("✔ 2 passos, 2 vezes"),
        "{}",
        texto(&h, f.lblRunner.id())
    );
    assert!(h.ui.click(f.btnRodarRunner.id()));
    h.settle();
    esperar(&mut h, |h| {
        let t = texto(h, f.lblRunner.id());
        t.starts_with('✔') && t.contains("asserções") || t.starts_with('✖')
    });
    let resumo = texto(&h, f.lblRunner.id());
    assert!(
        resumo.starts_with("✔ 4 de 4 passos ok, 14 de 14 asserções ok"),
        "{resumo}\n{}",
        conteudo(&h, f.memRelatorio.id())
    );
    let relatorio = conteudo(&h, f.memRelatorio.id());
    assert!(relatorio.contains("✔ [2/2] Perfil  GET"), "{relatorio}");
    assert!(
        relatorio.contains("→ token = t-9 (ambiente "),
        "{relatorio}"
    );
    // O token ficou no ambiente ativo e o id nas globais
    assert!(
        conteudo(&h, f.memVariaveisAmbiente.id()).contains("token = t-9"),
        "{}",
        conteudo(&h, f.memVariaveisAmbiente.id())
    );
    assert!(
        conteudo(&h, f.memGlobais.id()).contains("primeiro = 7"),
        "{}",
        conteudo(&h, f.memGlobais.id())
    );

    assert_eq!(
        h.ui.get_prop(f.btnRelatorio.id(), "enabled").unwrap(),
        PropValue::Bool(true)
    );
    assert_eq!(texto(&h, f.btnRodarRunner.id()), "Rodar");
    // Exporta o relatório em JSON (0600)
    let destino =
        std::env::temp_dir().join(format!("aurafetch-runner-{}.json", std::process::id()));
    let caminho = destino.to_string_lossy().to_string();
    h.ui.with_form::<FrmHttp>(f.form.id(), move |form, ui| {
        form.dlgRelatorio_select(ui, form.dlgRelatorio, vec![caminho]);
    });
    h.settle();
    let json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&destino).unwrap()).unwrap();
    assert_eq!(json["passos_executados"], 4);
    assert_eq!(json["resultados"][1]["assercoes"][0]["passou"], true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&destino).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
    std::fs::remove_file(&destino).ok();

    // Falha: Perfil sem o token (variável apagada pelo definir) → para no primeiro passo que falha
    digitar(
        &mut h,
        f.memRunner.id(),
        "definir token = errado\npasso Perfil\n  espera status = 200\npasso Login\n  espera status = 200\n",
    );
    assert!(h.ui.click(f.btnRodarRunner.id()));
    h.settle();
    esperar(&mut h, |h| texto(h, f.lblRunner.id()).starts_with('✖'));
    let relatorio = conteudo(&h, f.memRelatorio.id());
    assert!(
        relatorio.contains("✖ espera status = 200 (veio 401)"),
        "{relatorio}"
    );
    assert!(
        !relatorio.contains("Login  POST"),
        "parou na primeira falha: {relatorio}"
    );

    // Texto com erro: não roda e diz a linha
    digitar(
        &mut h,
        f.memRunner.id(),
        "passo Ninguem\n  espera status = 200\n",
    );
    assert!(h.ui.click(f.btnRodarRunner.id()));
    h.settle();
    assert_eq!(
        h.ui.get_prop(f.btnRelatorio.id(), "enabled").unwrap(),
        PropValue::Bool(false)
    );
    assert!(
        conteudo(&h, f.memRelatorio.id()).contains("Linha 1: não achei a requisição \"Ninguem\""),
        "{}",
        conteudo(&h, f.memRelatorio.id())
    );
    if let Ok(etapa) = std::env::var("AURAFETCH_FOTOS") {
        let pasta = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../docs/design/desktop")
            .join(etapa);
        std::fs::create_dir_all(&pasta).unwrap();
        digitar(&mut h, f.memRunner.id(), plano);
        assert!(h.ui.click(f.btnRodarRunner.id()));
        h.settle();
        esperar(&mut h, |h| texto(h, f.lblRunner.id()).starts_with('✔'));
        h.save_png(pasta.join("runner.png")).unwrap();
    }

    // 500 sem "espera status": falha, com o motivo
    assert!(h.ui.click(f.btnNovaRequisicao.id()));
    h.settle();
    digitar(&mut h, f.edtNome.id(), "Quebra");
    digitar(
        &mut h,
        f.edtUrl.id(),
        &format!("http://127.0.0.1:{porta}/erro"),
    );
    abrir_workspace(&mut h, &f);
    digitar(
        &mut h,
        f.memRunner.id(),
        "continuar\npasso Quebra\npasso Login\n",
    );
    assert!(h.ui.click(f.btnRodarRunner.id()));
    h.settle();
    esperar(&mut h, |h| texto(h, f.lblRunner.id()).starts_with('✖'));
    let relatorio = conteudo(&h, f.memRelatorio.id());
    assert!(
        relatorio.contains("⚠ status 500 sem \"espera status\": conta como falha"),
        "{relatorio}"
    );
    assert!(
        texto(&h, f.lblRunner.id()).starts_with("✖ 1 de 2 passos ok"),
        "{}",
        texto(&h, f.lblRunner.id())
    );

    // Parar na falha diz quantos passos ficaram sem rodar
    digitar(
        &mut h,
        f.memRunner.id(),
        "repetir 2\npasso Quebra\npasso Login\n",
    );
    assert!(h.ui.click(f.btnRodarRunner.id()));
    h.settle();
    esperar(&mut h, |h| texto(h, f.lblRunner.id()).starts_with('✖'));
    assert!(
        texto(&h, f.lblRunner.id()).starts_with("✖ Parou na falha: 0 de 1 passos ok"),
        "{}",
        texto(&h, f.lblRunner.id())
    );
    assert!(
        texto(&h, f.lblRunner.id()).contains("(3 passos não rodaram)"),
        "{}",
        texto(&h, f.lblRunner.id())
    );

    // Com um Runner rodando no workspace, Rodar numa pasta diz por quê; clique duplo não para
    digitar(
        &mut h,
        f.memRunner.id(),
        "definir fixo = 1\nrepetir 6\nintervalo 200ms\npasso Login\n",
    );
    assert!(h.ui.click(f.btnRodarRunner.id()));
    assert!(h.ui.click(f.btnRodarRunner.id()));
    h.settle();
    // Espera o primeiro passo entrar no relatório (sem um tempo fixo, que oscilava)
    esperar(&mut h, |h| {
        texto(h, f.lblRunner.id()).starts_with("Rodando… ")
            && conteudo(h, f.memRelatorio.id()).contains("→ fixo = 1 (")
    });
    assert!(
        texto(&h, f.lblRunner.id()).starts_with("Rodando… "),
        "{}",
        texto(&h, f.lblRunner.id())
    );
    assert!(
        conteudo(&h, f.memRelatorio.id()).contains("→ fixo = 1 ("),
        "{}",
        conteudo(&h, f.memRelatorio.id())
    );
    assert!(h.ui.click(f.btnNovaPasta.id()));
    h.settle();
    f.tabPasta.set_tab_index(&mut h.ui, 3);
    h.settle();
    digitar(&mut h, f.memRunner.id(), "passo Login\n");
    assert!(h.ui.click(f.btnRodarRunner.id()));
    h.settle();
    assert!(
        texto(&h, f.lblRunner.id()).starts_with("Já há um Runner rodando em \"Meu workspace\""),
        "{}",
        texto(&h, f.lblRunner.id())
    );
    // O Relatório da pasta não exporta o do workspace
    let outro = std::env::temp_dir().join(format!("af-rel-outro-{}.json", std::process::id()));
    let caminho = outro.to_string_lossy().to_string();
    h.ui.with_form::<FrmHttp>(f.form.id(), move |form, ui| {
        form.dlgRelatorio_select(ui, form.dlgRelatorio, vec![caminho]);
    });
    h.settle();
    assert!(!outro.exists(), "exportou o relatório de outro Runner");
    assert!(texto(&h, f.lblColecaoAviso.id()).contains("Não há relatório desta pasta"));
    esperar(&mut h, |h| texto(h, f.memConsole.id()).contains("Runner: "));

    // Parar durante um passo lento: solta na hora e o relatório diz "Parado", não falha
    abrir_workspace(&mut h, &f);
    esperar(&mut h, |h| texto(h, f.lblRunner.id()).starts_with('✔'));
    assert!(h.ui.click(f.btnNovaRequisicao.id()));
    h.settle();
    digitar(&mut h, f.edtNome.id(), "Lento");
    digitar(
        &mut h,
        f.edtUrl.id(),
        &format!("http://127.0.0.1:{porta}/lento"),
    );
    abrir_workspace(&mut h, &f);
    digitar(
        &mut h,
        f.memRunner.id(),
        "passo Login\npasso Lento\npasso Perfil\n",
    );
    assert!(h.ui.click(f.btnRodarRunner.id()));
    h.settle();
    esperar(&mut h, |h| {
        conteudo(h, f.memRelatorio.id()).contains("Login  POST")
    });
    std::thread::sleep(std::time::Duration::from_millis(600));
    let inicio = std::time::Instant::now();
    assert!(h.ui.click(f.btnRodarRunner.id()));
    h.settle();
    esperar(&mut h, |h| texto(h, f.lblRunner.id()).starts_with('■'));
    assert!(
        inicio.elapsed() < std::time::Duration::from_secs(2),
        "Parar levou {:?}",
        inicio.elapsed()
    );
    let resumo = texto(&h, f.lblRunner.id());
    assert!(
        resumo.starts_with("■ Parado em Lento (passo interrompido): 1 de 1 passos ok")
            && resumo.contains("(2 passos não rodaram)"),
        "{resumo}"
    );
    assert!(
        !conteudo(&h, f.memRelatorio.id()).contains("Sem resposta"),
        "{}",
        conteudo(&h, f.memRelatorio.id())
    );
    assert_eq!(texto(&h, f.btnRodarRunner.id()), "Rodar");

    // 760×640: a barra não se sobrepõe e o resumo tem largura
    h.resize(760.0, 640.0);
    h.settle();
    let _ = h.render_rgba();
    let cmb = h.ui.absolute_rect(f.cmbRunnerPasso.id()).unwrap();
    let rel = h.ui.absolute_rect(f.btnRelatorio.id()).unwrap();
    let rotulo = h.ui.absolute_rect(f.lblRunner.id()).unwrap();
    assert!(
        cmb.x + cmb.width <= rel.x,
        "combo {cmb:?} cobre o Relatório {rel:?}"
    );
    assert!(rotulo.width > 200.0, "resumo com {} px", rotulo.width);
    let arquivo =
        aura_fetch::modulos::http::armazenamento::arquivo_padrao().expect("pasta de dados");
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}
// #endregion
