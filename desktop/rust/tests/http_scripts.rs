//! HTTP, scripts opcionais: ligar no workspace, inserir exemplos, o de antes muda a requisição,
//! o de depois grava a variável e os testes; erro no de antes não envia.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::{Duration, Instant};

use aura_fetch::generated::*;
use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use aylis::prelude::{Key, KeyEvent, Modifiers, PropValue};

// #region Auxiliares
// Servidor de um pedido: responde JSON com o que recebeu (linha, auth, corpo)
fn servidor() -> (u16, std::thread::JoinHandle<()>) {
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    let t = std::thread::spawn(move || {
        let (mut c, _) = ouvinte.accept().unwrap();
        c.set_read_timeout(Some(Duration::from_millis(500)))
            .unwrap();
        let mut recebido = Vec::new();
        let mut buf = [0u8; 4096];
        while let Ok(n) = c.read(&mut buf) {
            if n == 0 {
                break;
            }
            recebido.extend_from_slice(&buf[..n]);
            let texto = String::from_utf8_lossy(&recebido).to_string();
            if let Some(fim) = texto.find("\r\n\r\n") {
                let tamanho = texto
                    .lines()
                    .find_map(|l| {
                        l.to_ascii_lowercase()
                            .strip_prefix("content-length:")
                            .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                    })
                    .unwrap_or(0);
                if recebido.len() >= fim + 4 + tamanho {
                    break;
                }
            }
        }
        let texto = String::from_utf8_lossy(&recebido).to_string();
        let linha = texto.lines().next().unwrap_or("").to_string();
        let auth = texto
            .lines()
            .find_map(|l| {
                l.strip_prefix("authorization: ")
                    .or_else(|| l.strip_prefix("Authorization: "))
            })
            .unwrap_or("")
            .to_string();
        let corpo = texto
            .split_once("\r\n\r\n")
            .map(|(_, c)| c.to_string())
            .unwrap_or_default();
        let cabecalhos = texto
            .split_once("\r\n\r\n")
            .map(|(c, _)| c.to_ascii_lowercase())
            .unwrap_or_default();
        let json = serde_json::json!({ "id": 7, "linha": linha, "auth": auth, "corpo": corpo, "cabecalhos": cabecalhos }).to_string();
        write!(c, "HTTP/1.1 201 Created\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{json}", json.len()).unwrap();
    });
    (porta, t)
}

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

// Os testes deste arquivo dividem a pasta de dados: um de cada vez
static VEZ: std::sync::Mutex<()> = std::sync::Mutex::new(());

// #region Teste
// Ligar, exemplo de antes (header) e de depois (extrair id), e o erro que não envia
#[test]
fn scripts_antes_e_depois() {
    let _vez = VEZ.lock().unwrap_or_else(|e| e.into_inner());
    aura_fetch::modulos::http::script::usar_executavel(env!("CARGO_BIN_EXE_aura_fetch"));
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1280.0, 800.0);
    h.settle();
    h.press_with(KeyEvent {
        key: Key::Char('9'),
        modifiers: Modifiers { ctrl: true, ..Default::default() },
        ..Default::default()
    });
    h.settle();
    h.advance(0.3);
    let _ = h.render_rgba();
    let f = FrmHttp::components(&h.ui).expect("http");
    let (porta, servidor) = servidor();
    let esperar = |h: &mut Headless, ate: &dyn Fn(&Headless) -> bool| {
        let inicio = Instant::now();
        while !ate(h) && inicio.elapsed() < Duration::from_secs(20) {
            h.advance(0.05);
            std::thread::sleep(Duration::from_millis(20));
        }
    };

    let arvore = h.ui.absolute_rect(f.trvColecao.id()).expect("árvore");
    h.click_at(arvore.x + 80.0, arvore.y + 16.0);
    h.settle();
    digitar(&mut h, f.memVariaveisAmbiente.id(), &format!("base_url = http://127.0.0.1:{porta}"));
    assert!(h.ui.click(f.btnNovaRequisicao.id()));
    h.settle();
    digitar(&mut h, f.edtUrl.id(), "{{base_url}}/criar");

    // Desligados: o botão liga, e o aviso diz o estado
    assert!(texto(&h, f.lblScriptsAviso.id()).starts_with("Desligados"));
    assert!(h.ui.click(f.btnLigarScripts.id()));
    h.settle();
    assert!(texto(&h, f.lblScriptsAviso.id()).starts_with("Ligados"));

    // Exemplos: header com a hora (antes) e extrair o id (depois)
    let itens = match h.ui.get_prop(f.cmbExemplo.id(), "items").unwrap() {
        PropValue::String(t) => t,
        outro => panic!("{outro:?}"),
    };
    let linhas: Vec<&str> = itens.split(['\n', ';']).collect();
    let pos = |nome: &str| linhas.iter().position(|l| l.starts_with(nome)).expect(nome) as i64;
    f.cmbExemplo.set_item_index(&mut h.ui, pos("Header com a hora"));
    h.settle();
    assert!(texto(&h, f.memPre.id()).contains("X-Request-Time"));
    f.cmbExemplo.set_item_index(&mut h.ui, pos("Extrair o id"));
    h.settle();
    assert!(texto(&h, f.memPos.id()).contains("pm.environment.set('id'"));
    assert_eq!(h.ui.get_prop(f.cmbExemplo.id(), "item_index").unwrap(), PropValue::Int(0));

    assert!(h.ui.click(f.btnEnviar.id()));
    esperar(&mut h, &|h| texto(h, f.lblTestes.id()).contains("Testes dos scripts"));
    servidor.join().unwrap();
    let corpo: serde_json::Value = serde_json::from_str(&texto(&h, f.memResposta.id())).expect("json");
    assert!(corpo["cabecalhos"].as_str().unwrap().contains("x-request-time: 20"), "{corpo}");
    assert!(texto(&h, f.lblTestes.id()).contains("1 de 1"), "{}", texto(&h, f.lblTestes.id()));
    let console = texto(&h, f.memConsole.id());
    assert!(console.contains("[requisição] ✔ Variável de ambiente 'id' salva"), "{console}");

    if let Ok(etapa) = std::env::var("AURAFETCH_FOTOS") {
        f.tabRequisicao.set_tab_index(&mut h.ui, 5);
        f.tabScriptsFase.set_tab_index(&mut h.ui, 1);
        h.settle();
        let pasta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/design/desktop").join(etapa);
        std::fs::create_dir_all(&pasta).unwrap();
        h.save_png(pasta.join("http-scripts.png")).unwrap();
    }

    // O id foi para o ambiente
    h.click_at(arvore.x + 80.0, arvore.y + 16.0);
    h.settle();
    assert!(texto(&h, f.memVariaveisAmbiente.id()).contains("id = 7"), "{}", texto(&h, f.memVariaveisAmbiente.id()));

    // Erro no script de antes: não envia e diz onde foi
    // (o primeiro clique depois de reabrir o workspace às vezes só fecha um popup no headless)
    for _ in 0..3 {
        h.click_at(arvore.x + 120.0, arvore.y + 76.0);
        h.settle();
        h.advance(0.6);
        if texto(&h, f.edtNome.id()) == "Nova requisição" {
            break;
        }
    }
    assert_eq!(texto(&h, f.edtNome.id()), "Nova requisição");
    digitar(&mut h, f.memPre.id(), "throw new Error('parei')");
    assert!(h.ui.click(f.btnEnviar.id()));
    esperar(&mut h, &|h| texto(h, f.lblStatus.id()).contains("parei") || texto(h, f.lblAviso.id()).contains("parei"));
    let visto = format!("{} | {}", texto(&h, f.lblStatus.id()), texto(&h, f.lblAviso.id()));
    assert!(visto.contains("Script da requisição: Erro: parei"), "{visto}");

    let arquivo = aura_fetch::modulos::http::armazenamento::arquivo_padrao().expect("pasta de dados");
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}

// Servidor de várias conexões: /login (POST) devolve token; /lento demora 2 s; o resto ecoa
fn servidor_api() -> u16 {
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for c in ouvinte.incoming() {
            let Ok(mut c) = c else { break };
            std::thread::spawn(move || {
                c.set_read_timeout(Some(Duration::from_millis(300))).ok();
                let mut buf = [0u8; 8192];
                let n = c.read(&mut buf).unwrap_or(0);
                let texto = String::from_utf8_lossy(&buf[..n]).to_string();
                let linha = texto.lines().next().unwrap_or("").to_string();
                if linha.contains("/lento") {
                    std::thread::sleep(Duration::from_secs(2));
                }
                let corpo = if linha.starts_with("POST /login") {
                    r#"{"access_token":"tok-1","expires_in":60}"#.to_string()
                } else {
                    serde_json::json!({ "linha": linha, "cabecalhos": texto.to_ascii_lowercase() }).to_string()
                };
                let _ = write!(c, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}", corpo.len());
            });
        }
    });
    porta
}

// pm.sendRequest: em produção pergunta; depois envia pelo app, mascara o segredo e marca "via script"
#[test]
fn send_request_producao_segredo_e_prazo() {
    let _vez = VEZ.lock().unwrap_or_else(|e| e.into_inner());
    aura_fetch::modulos::http::script::usar_executavel(env!("CARGO_BIN_EXE_aura_fetch"));
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1280.0, 800.0);
    h.settle();
    h.press_with(KeyEvent {
        key: Key::Char('9'),
        modifiers: Modifiers { ctrl: true, ..Default::default() },
        ..Default::default()
    });
    h.settle();
    h.advance(0.3);
    let _ = h.render_rgba();
    let f = FrmHttp::components(&h.ui).expect("http");
    let porta = servidor_api();
    let esperar = |h: &mut Headless, ate: &dyn Fn(&Headless) -> bool| {
        let inicio = Instant::now();
        while !ate(h) && inicio.elapsed() < Duration::from_secs(20) {
            h.advance(0.05);
            std::thread::sleep(Duration::from_millis(20));
        }
    };

    // Ambiente "Padrão" vira produção, com um segredo
    let arvore = h.ui.absolute_rect(f.trvColecao.id()).expect("árvore");
    h.click_at(arvore.x + 80.0, arvore.y + 16.0);
    h.settle();
    digitar(&mut h, f.memVariaveisAmbiente.id(), &format!("base_url = http://127.0.0.1:{porta}\n!chave = SEGREDO-XYZ"));
    f.chkProducao.set_checked(&mut h.ui, true);
    h.settle();
    assert!(h.ui.click(f.btnNovaRequisicao.id()));
    h.settle();
    digitar(&mut h, f.edtUrl.id(), "{{base_url}}/eu");
    assert!(h.ui.click(f.btnLigarScripts.id()));
    h.settle();
    digitar(
        &mut h,
        f.memPre.id(),
        "const r = await pm.sendRequest({ url: '{{base_url}}/login?k={{chave}}', method: 'POST' });\npm.environment.set('token', r.json().access_token);\nconsole.log('chave usada: ' + pm.environment.get('chave'));",
    );

    // O POST do script em produção espera a confirmação
    assert!(h.ui.click(f.btnEnviar.id()));
    esperar(&mut h, &|h| h.ui.get_prop(f.pnlConfirma.id(), "visible").unwrap() == PropValue::Bool(true));
    let pergunta = texto(&h, f.lblConfirma.id());
    assert!(pergunta.contains("PRODUÇÃO") && pergunta.contains("POST"), "{pergunta}");
    assert!(!pergunta.contains("SEGREDO-XYZ"), "{pergunta}");
    assert!(h.ui.click(f.btnConfirmaSim.id()));
    esperar(&mut h, &|h| texto(h, f.lblStatus.id()).starts_with('✔'));
    let console = texto(&h, f.memConsole.id());
    assert!(console.contains("via script: POST"), "{console}");
    assert!(!console.contains("SEGREDO-XYZ"), "{console}");
    assert!(console.contains("chave usada: ••••") || console.contains("chave usada: ***") || !console.contains("chave usada: S"), "{console}");
    let itens = match h.ui.get_prop(f.lstHistorico.id(), "items") {
        Ok(PropValue::String(t)) => t,
        _ => String::new(),
    };
    let _ = itens;
    let arquivo = aura_fetch::modulos::http::armazenamento::arquivo_padrao().expect("pasta de dados");
    for _ in 0..40 {
        h.advance(0.1);
    }
    aura_fetch::modulos::http::armazenamento::esperar_gravacoes();
    let gravado = std::fs::read_to_string(&arquivo).unwrap_or_default();
    assert!(gravado.contains("(via script)"), "histórico sem a marca");
    assert!(!gravado.contains("SEGREDO-XYZ"), "segredo no arquivo");

    // Prazo: o envio do script herda o timeout da requisição (300 ms) e para em /lento
    f.cmbMetodo.set_item_index(&mut h.ui, 0);
    h.settle();
    f.chkProducao.set_checked(&mut h.ui, false);
    h.ui.set_prop(f.nbxTimeout.id(), "value", 300.0f64).ok();
    h.settle();
    digitar(&mut h, f.memPre.id(), "await pm.sendRequest('{{base_url}}/lento');");
    let antes = Instant::now();
    assert!(h.ui.click(f.btnEnviar.id()));
    esperar(&mut h, &|h| texto(h, f.lblStatus.id()).contains("pm.sendRequest") || texto(h, f.lblAviso.id()).contains("pm.sendRequest"));
    let visto = format!("{} | {}", texto(&h, f.lblStatus.id()), texto(&h, f.lblAviso.id()));
    assert!(visto.contains("Script da requisição: pm.sendRequest:"), "{visto}");
    assert!(antes.elapsed() < Duration::from_secs(10));
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}

// O Runner roda os scripts: o pm.test de depois conta como asserção do passo
#[test]
fn runner_roda_os_scripts() {
    let _vez = VEZ.lock().unwrap_or_else(|e| e.into_inner());
    aura_fetch::modulos::http::script::usar_executavel(env!("CARGO_BIN_EXE_aura_fetch"));
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1280.0, 800.0);
    h.settle();
    h.press_with(KeyEvent {
        key: Key::Char('9'),
        modifiers: Modifiers { ctrl: true, ..Default::default() },
        ..Default::default()
    });
    h.settle();
    h.advance(0.3);
    let _ = h.render_rgba();
    let f = FrmHttp::components(&h.ui).expect("http");
    let porta = servidor_api();
    assert!(h.ui.click(f.btnNovaRequisicao.id()));
    h.settle();
    digitar(&mut h, f.edtNome.id(), "Eco");
    digitar(&mut h, f.edtUrl.id(), &format!("http://127.0.0.1:{porta}/eco"));
    // A aba Testes da requisição também conta no Runner
    digitar(&mut h, f.memTestes.id(), "espera status = 500");
    assert!(h.ui.click(f.btnLigarScripts.id()));
    h.settle();
    digitar(&mut h, f.memPre.id(), "pm.request.headers.upsert({ key: 'X-Runner', value: 'sim' });");
    digitar(&mut h, f.memPos.id(), "pm.test('header chegou', () => pm.expect(pm.response.json().cabecalhos).to.include('x-runner: sim'));\npm.test('falha de propósito', () => pm.expect(1).to.equal(2));");
    let arvore = h.ui.absolute_rect(f.trvColecao.id()).expect("árvore");
    h.advance(1.0);
    h.click_at(arvore.x + 80.0, arvore.y + 16.0);
    h.settle();
    f.tabWorkspace.set_tab_index(&mut h.ui, 4);
    h.settle();
    digitar(&mut h, f.memRunner.id(), "passo Eco\n");
    assert!(h.ui.click(f.btnRodarRunner.id()));
    let inicio = Instant::now();
    while !(texto(&h, f.lblRunner.id()).starts_with('✔') || texto(&h, f.lblRunner.id()).starts_with('✖'))
        && inicio.elapsed() < Duration::from_secs(20)
    {
        h.advance(0.05);
        std::thread::sleep(Duration::from_millis(20));
    }
    let resumo = texto(&h, f.lblRunner.id());
    assert!(resumo.contains("1 de 3 asserções"), "{resumo}");
    let arquivo = aura_fetch::modulos::http::armazenamento::arquivo_padrao().expect("pasta de dados");
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}
