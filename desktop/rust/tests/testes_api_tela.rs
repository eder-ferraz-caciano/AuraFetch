//! A tela Testes de API sem janela: abre a pasta, mostra as suítes (a quebrada com aviso),
//! roda tudo contra um servidor local, mostra a falha com esperado × obtido, roda um caso só,
//! não salva YAML inválido e grava o histórico.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::time::{Duration, Instant};

use aura_fetch::generated::*;
use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use aylis::prelude::{EventArgs, TreeView};

// #region Auxiliares
// Servidor que responde 200 {"ok":true} em /saude e 409 em /cria, contando os pedidos
fn servidor() -> (u16, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    let contador = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let c2 = contador.clone();
    std::thread::spawn(move || {
        for conexao in ouvinte.incoming().flatten() {
            c2.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let mut leitor = BufReader::new(conexao.try_clone().unwrap());
            let mut primeira = String::new();
            leitor.read_line(&mut primeira).ok();
            let mut tamanho = 0usize;
            loop {
                let mut l = String::new();
                if leitor.read_line(&mut l).unwrap_or(0) == 0 || l == "\r\n" {
                    break;
                }
                if let Some(v) = l.to_ascii_lowercase().strip_prefix("content-length:") {
                    tamanho = v.trim().parse().unwrap_or(0);
                }
            }
            // Lê o corpo antes de fechar (fechar com dados não lidos derruba a conexão)
            let mut corpo_pedido = vec![0u8; tamanho];
            std::io::Read::read_exact(&mut leitor, &mut corpo_pedido).ok();
            let (status, corpo) = if primeira.contains("/saude") {
                (200, r#"{"ok":true}"#)
            } else {
                (409, r#"{"erro":"já existe"}"#)
            };
            let mut c = conexao;
            write!(c, "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}", corpo.len()).ok();
        }
    });
    (porta, contador)
}

// Avança o relógio até a condição valer (até 15 s)
fn esperar(h: &mut Headless, mut ok: impl FnMut(&Headless) -> bool) {
    let inicio = Instant::now();
    while !ok(h) && inicio.elapsed() < Duration::from_secs(15) {
        h.advance(0.1);
        std::thread::sleep(Duration::from_millis(20));
    }
}

// Os textos dos nós de primeiro nível e dos filhos de uma árvore
fn textos(h: &Headless, id: aylis::prelude::ComponentId) -> Vec<String> {
    let t = h.ui.get::<TreeView>(id).expect("árvore");
    t.nodes()
        .iter()
        .flat_map(|n| {
            std::iter::once(n.text.clone())
                .chain(n.children.iter().map(|c| format!("  {}", c.text)))
        })
        .collect()
}
// #endregion

// #region Teste
// Do abrir a pasta ao histórico, passando pela falha com o detalhe
#[test]
fn abre_roda_mostra_e_guarda() {
    let dir = std::env::temp_dir().join(format!("af-tela-testes-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(dir.join("suites")).unwrap();
    // SAFETY: este arquivo de teste roda num processo próprio e só este teste usa a variável
    unsafe { std::env::set_var("AURAFETCH_DADOS", dir.join("dados")) };
    let (porta, contador) = servidor();
    let suite = format!(
        "nome: Saúde\nambientes:\n  dev: {{ base: \"http://127.0.0.1:{porta}\" }}\n  homolog: {{ base: \"http://127.0.0.1:1\" }}\ncasos:\n  - nome: Responde\n    pedido: {{ url: \"{{{{base}}}}/saude\" }}\n    espera: {{ status: 200, json: [ {{ caminho: $.ok, igual: true }} ] }}\n  - nome: Cria\n    pedido: {{ metodo: POST, url: \"{{{{base}}}}/cria\", corpo: {{ a: 1 }} }}\n    espera: {{ status: 201 }}\n"
    );
    let arquivo = dir.join("suites/saude.yaml");
    std::fs::write(&arquivo, &suite).unwrap();
    std::fs::write(dir.join("suites/quebrada.yaml"), "casos: [ { nome: A ").unwrap();

    let mut app = aura_fetch::app_de_teste().expect("app");
    FrmTestesApi::create(&mut app.ui).expect("tela");
    let mut h = app.headless();
    h.resize(1280.0, 800.0);
    h.settle();
    let f = FrmTestesApi::components(&h.ui).expect("tela");
    assert!(
        f.estVazio.visible(&h.ui),
        "sem pasta, o estado vazio explica"
    );
    assert!(!f.btnRodarTudo.enabled(&h.ui));

    // Abre a pasta: as duas suítes, a quebrada com aviso; dev escolhido
    h.ui.fire(
        f.dlgPasta.id(),
        "on_select",
        &EventArgs::List(vec![dir.join("suites").display().to_string()]),
    );
    h.settle();
    let arvore = textos(&h, f.trvSuites.id());
    assert!(
        arvore.iter().any(|t| t.starts_with("⚠ quebrada.yaml")),
        "{arvore:?}"
    );
    assert!(
        arvore.contains(&"Saúde".to_string()) && arvore.contains(&"  Responde".to_string()),
        "{arvore:?}"
    );
    assert_eq!(
        f.cmbAmbiente.items(&h.ui),
        ["Sem ambiente", "dev", "homolog"]
    );
    assert_eq!(f.cmbAmbiente.item_index(&h.ui), 1, "dev vem escolhido");
    assert!(f.tabConteudo.visible(&h.ui) && f.btnRodarTudo.enabled(&h.ui));
    assert!(
        f.lblEditor.text(&h.ui).starts_with("✗"),
        "a primeira (quebrada) abre com o erro: {}",
        f.lblEditor.text(&h.ui)
    );

    // Roda tudo: 1 de 2, a falha aberta com esperado × obtido
    h.ui.click(f.btnRodarTudo.id());
    h.settle();
    esperar(&mut h, |h| {
        !f.btnCancelar.enabled(&h.ui) && f.lblResumo.text(&h.ui).contains("casos passaram")
    });
    let resumo = f.lblResumo.text(&h.ui);
    assert!(
        resumo.starts_with("✗ 1 de 2 casos passaram · 1 falharam"),
        "{resumo}"
    );
    assert!(resumo.ends_with("· dev"), "{resumo}");
    let detalhe = f.memDetalhe.text(&h.ui);
    assert!(
        detalhe.contains("✗ Cria")
            && detalhe.contains("esperado: 201")
            && detalhe.contains("obtido:   409"),
        "{detalhe}"
    );
    assert!(detalhe.contains("── Resposta ── 409"), "{detalhe}");
    assert_eq!(f.tabConteudo.tab_index(&h.ui), 1, "abre a aba do resultado");
    let suites = textos(&h, f.trvSuites.id());
    assert!(
        suites.contains(&"  ✓ Responde".to_string()) && suites.contains(&"  ✗ Cria".to_string()),
        "{suites:?}"
    );
    assert_eq!(f.lstHistorico.items(&h.ui).len(), 1);
    assert!(f.btnExportar.enabled(&h.ui));

    // Rodar só o caso "Responde": um pedido a mais, 1 de 1
    let antes = contador.load(std::sync::atomic::Ordering::SeqCst);
    let saude =
        h.ui.get::<TreeView>(f.trvSuites.id())
            .unwrap()
            .nodes()
            .iter()
            .position(|n| n.text.starts_with("Saúde"))
            .unwrap();
    h.ui.get_mut::<TreeView>(f.trvSuites.id())
        .unwrap()
        .set_selected_path(Some(vec![saude, 0]));
    h.ui.fire(
        f.trvSuites.id(),
        "on_change",
        &EventArgs::Text(String::new()),
    );
    h.settle();
    assert_eq!(f.btnRodarCaso.text(&h.ui), "Rodar \"Responde\"");
    h.ui.click(f.btnRodarCaso.id());
    h.settle();
    esperar(&mut h, |h| f.lblResumo.text(&h.ui).starts_with("✓"));
    assert!(
        f.lblResumo
            .text(&h.ui)
            .starts_with("✓ 1 de 1 casos passaram"),
        "{}",
        f.lblResumo.text(&h.ui)
    );
    assert_eq!(
        contador.load(std::sync::atomic::Ordering::SeqCst),
        antes + 1
    );
    assert_eq!(f.lstHistorico.items(&h.ui).len(), 2);

    // YAML inválido no editor: avisa e não grava
    f.memSuite.set_text(&mut h.ui, "casos: [ quebrado");
    h.settle();
    assert!(
        f.lblEditor.text(&h.ui).starts_with("✗") && f.lblEditor.text(&h.ui).contains("não salvo")
    );
    h.ui.click(f.btnSalvar.id());
    h.settle();
    assert_eq!(
        std::fs::read_to_string(&arquivo).unwrap(),
        suite,
        "o arquivo continua o mesmo"
    );
    std::fs::remove_dir_all(&dir).ok();
}
// #endregion
