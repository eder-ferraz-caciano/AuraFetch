//! HTTP, ambientes e pastas: a variável do ambiente ativo entra na URL, a auth e os headers
//! da pasta chegam às requisições que herdam, o envio vai para o histórico e para o console.
//! (Arquivo separado do http.rs: cada binário de teste tem a sua pasta de dados.)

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
        let json = serde_json::json!({ "linha": linha, "auth": auth, "corpo": corpo, "cabecalhos": cabecalhos }).to_string();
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

// #region Teste
// Ambiente + pasta: {{base_url}} do ambiente, bearer e header herdados da pasta
#[test]
fn ambiente_e_pasta_valem_no_envio() {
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
    let (porta, servidor) = servidor();

    // O workspace (primeira linha da árvore): o ambiente "Padrão" aponta para o servidor
    let arvore = h.ui.absolute_rect(f.trvColecao.id()).expect("árvore");
    h.click_at(arvore.x + 80.0, arvore.y + 16.0);
    h.settle();
    assert_eq!(texto(&h, f.edtNome.id()), "Meu workspace");
    assert_eq!(
        h.ui.get_prop(f.pnlWorkspace.id(), "visible").unwrap(),
        PropValue::Bool(true)
    );
    let variaveis = texto(&h, f.memVariaveisAmbiente.id());
    assert!(variaveis.starts_with("base_url = "), "{variaveis}");
    digitar(
        &mut h,
        f.memVariaveisAmbiente.id(),
        &format!("base_url = http://127.0.0.1:{porta}\nsegredo = s3"),
    );
    assert_eq!(
        h.ui.get_prop(f.cmbAmbiente.id(), "item_index").unwrap(),
        PropValue::Int(1)
    );

    // Uma pasta nova com bearer {{segredo}} e um header
    assert!(h.ui.click(f.btnNovaPasta.id()));
    h.settle();
    assert_eq!(
        h.ui.get_prop(f.pnlPasta.id(), "visible").unwrap(),
        PropValue::Bool(true)
    );
    f.cmbAuthPasta.set_item_index(&mut h.ui, 2);
    h.settle();
    digitar(&mut h, f.edtAuthPasta1.id(), "{{segredo}}");
    digitar(&mut h, f.memHeadersPasta.id(), "X-Pasta: sim");

    // Uma requisição dentro dela, herdando a auth
    assert!(h.ui.click(f.btnNovaRequisicao.id()));
    h.settle();
    assert_eq!(
        h.ui.get_prop(f.pnlRequisicao.id(), "visible").unwrap(),
        PropValue::Bool(true)
    );
    assert_eq!(
        h.ui.get_prop(f.cmbAuth.id(), "item_index").unwrap(),
        PropValue::Int(0)
    );
    assert!(
        texto(&h, f.lblAuthHerdada.id()).contains("Bearer"),
        "{}",
        texto(&h, f.lblAuthHerdada.id())
    );
    digitar(&mut h, f.edtUrl.id(), "{{base_url}}/pasta");
    assert!(h.ui.click(f.btnEnviar.id()));
    let inicio = Instant::now();
    while !texto(&h, f.lblStatus.id()).starts_with('✔')
        && inicio.elapsed() < Duration::from_secs(10)
    {
        h.advance(0.05);
        std::thread::sleep(Duration::from_millis(20));
    }
    servidor.join().unwrap();
    let corpo: serde_json::Value =
        serde_json::from_str(&texto(&h, f.memResposta.id())).expect("json");
    assert_eq!(corpo["linha"], "GET /pasta HTTP/1.1");
    assert_eq!(corpo["auth"], "Bearer s3");
    assert!(
        corpo["cabecalhos"]
            .as_str()
            .unwrap_or("")
            .contains("x-pasta: sim"),
        "{corpo}"
    );

    // Console com o envio e o ambiente; histórico do workspace com a linha
    let console = texto(&h, f.memConsole.id());
    assert!(
        console.contains("Ambiente: Padrão")
            && console.contains(&format!("▶ GET http://127.0.0.1:{porta}/pasta")),
        "{console}"
    );
    assert!(console.contains("◀ ✔ 201 Created"), "{console}");
    h.click_at(arvore.x + 80.0, arvore.y + 16.0);
    h.settle();
    let itens = match h.ui.get_prop(f.lstHistorico.id(), "items").unwrap() {
        PropValue::String(t) => t,
        outro => panic!("{outro:?}"),
    };
    assert!(itens.starts_with("201  GET  Nova requisição"), "{itens}");

    if let Ok(etapa) = std::env::var("AURAFETCH_FOTOS") {
        let pasta = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../docs/design/desktop")
            .join(etapa);
        std::fs::create_dir_all(&pasta).unwrap();
        h.save_png(pasta.join("http-workspace.png")).unwrap();
    }
    let arquivo =
        aura_fetch::modulos::http::armazenamento::arquivo_padrao().expect("pasta de dados");
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}
// #endregion

// Ambiente por requisição: escolher Produção mostra a faixa e o POST pede confirmação
#[test]
fn producao_por_requisicao_confirma() {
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
    let (porta, servidor) = servidor();
    let visivel = |h: &Headless, id| h.ui.get_prop(id, "visible").unwrap() == PropValue::Bool(true);

    // Workspace: "Padrão" segue ativo; um ambiente novo vira "Produção" com a base do servidor
    let arvore = h.ui.absolute_rect(f.trvColecao.id()).expect("árvore");
    h.click_at(arvore.x + 80.0, arvore.y + 16.0);
    h.settle();
    assert!(h.ui.click(f.btnNovoAmbiente.id()));
    h.settle();
    digitar(&mut h, f.edtNomeAmbiente.id(), "Produção");
    digitar(
        &mut h,
        f.memVariaveisAmbiente.id(),
        &format!("base_url = http://127.0.0.1:{porta}"),
    );
    f.chkProducao.set_checked(&mut h.ui, true);
    h.settle();

    // Requisição nova: herda o ativo (sem faixa); escolhida a Produção, a faixa aparece
    assert!(h.ui.click(f.btnNovaRequisicao.id()));
    h.settle();
    assert!(!visivel(&h, f.pnlFaixaProd.id()));
    let itens = match h.ui.get_prop(f.cmbAmbienteReq.id(), "items").unwrap() {
        PropValue::String(t) => t,
        outro => panic!("{outro:?}"),
    };
    assert!(itens.starts_with("Herdar (Padrão do workspace)"), "{itens}");
    assert!(itens.contains("Produção ● produção"), "{itens}");
    f.cmbAmbienteReq.set_item_index(&mut h.ui, 2);
    h.settle();
    assert!(visivel(&h, f.pnlFaixaProd.id()));

    // POST em produção: pergunta antes, e só envia depois do sim
    f.cmbMetodo.set_item_index(&mut h.ui, 1);
    h.settle();
    digitar(&mut h, f.edtUrl.id(), "{{base_url}}/prod");
    assert!(h.ui.click(f.btnEnviar.id()));
    h.settle();
    assert!(visivel(&h, f.pnlConfirma.id()));
    assert!(texto(&h, f.lblConfirma.id()).contains("PRODUÇÃO"));
    assert!(h.ui.click(f.btnConfirmaSim.id()));
    let inicio = Instant::now();
    while !texto(&h, f.lblStatus.id()).starts_with('✔')
        && inicio.elapsed() < Duration::from_secs(10)
    {
        h.advance(0.05);
        std::thread::sleep(Duration::from_millis(20));
    }
    servidor.join().unwrap();
    let corpo: serde_json::Value =
        serde_json::from_str(&texto(&h, f.memResposta.id())).expect("json");
    assert_eq!(corpo["linha"], "POST /prod HTTP/1.1");

    if let Ok(etapa) = std::env::var("AURAFETCH_FOTOS") {
        let pasta = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../docs/design/desktop")
            .join(etapa);
        std::fs::create_dir_all(&pasta).unwrap();
        h.save_png(pasta.join("http-producao.png")).unwrap();
    }

    // Herdar de novo: some a faixa
    f.cmbAmbienteReq.set_item_index(&mut h.ui, 0);
    h.settle();
    assert!(!visivel(&h, f.pnlFaixaProd.id()));
    let arquivo =
        aura_fetch::modulos::http::armazenamento::arquivo_padrao().expect("pasta de dados");
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}
