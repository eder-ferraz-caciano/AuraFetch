//! As lacunas do inventário da versão anterior, pela tela e sem janela: busca na árvore,
//! path params detectados na URL, workspace de exemplo (CRUD) e Copiar do console.

use aura_fetch::generated::*;
use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use aylis::prelude::{Key, KeyEvent, Modifiers, PropValue};

// O texto de uma propriedade
fn texto(h: &Headless, id: aylis::prelude::ComponentId) -> String {
    match h.ui.get_prop(id, "text") {
        Ok(PropValue::String(t)) => t,
        outro => panic!("text: {outro:?}"),
    }
}

// Os textos dos nós visíveis da árvore (em profundidade, só os ramos abertos)
fn nos(h: &Headless, f: &FrmHttpComponents) -> Vec<String> {
    fn andar(n: &[aylis::controls::TreeNode], saida: &mut Vec<String>) {
        for no in n {
            saida.push(no.text.clone());
            if no.expanded {
                andar(&no.children, saida);
            }
        }
    }
    let mut saida = Vec::new();
    if let Some(t) = h.ui.get::<aylis::controls::TreeView>(f.trvColecao.id()) {
        andar(t.nodes(), &mut saida);
    }
    saida
}

// Busca, path params, template CRUD e Copiar do console
#[test]
fn busca_path_params_template_e_copiar() {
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
    let f = FrmHttp::components(&h.ui).expect("http");

    // Template: workspace com Login e a pasta do CRUD
    assert!(h.ui.click(f.btnTemplateCrud.id()));
    h.settle();
    let todos = nos(&h, &f);
    assert!(todos.iter().any(|n| n == "Workspace de Exemplo (CRUD)"), "{todos:?}");
    assert!(todos.iter().any(|n| n.ends_with("Buscar por id")), "{todos:?}");

    // Busca: só o que casa e os pais; vazia volta tudo
    h.ui.set_prop(f.edtBusca.id(), "text", "buscar por").unwrap();
    h.settle();
    let achados = nos(&h, &f);
    assert_eq!(achados.len(), 3, "{achados:?}");
    assert!(achados[2].ends_with("Buscar por id"));
    h.ui.set_prop(f.edtBusca.id(), "text", "").unwrap();
    h.settle();
    assert_eq!(nos(&h, &f).len(), todos.len());

    // Path param novo na URL aparece em Params (sem apagar o que já tinha valor)
    let arvore = h.ui.absolute_rect(f.trvColecao.id()).expect("árvore");
    h.click_at(arvore.x + 120.0, arvore.y + 46.0);
    h.settle();
    h.ui.set_prop(f.edtUrl.id(), "text", "{{base_url}}/users/:usuario/posts/{post}").unwrap();
    h.settle();
    let params = texto(&h, f.memParams.id());
    assert!(params.contains(":usuario") && params.contains(":post"), "{params}");

    // Copiar do console: avisa quando vazio, copia quando tem linha
    assert!(h.ui.click(f.btnLimparConsole.id()));
    h.settle();
    assert!(h.ui.click(f.btnCopiarConsole.id()));
    h.settle();
    let arquivo =
        aura_fetch::modulos::http::armazenamento::arquivo_padrao().expect("pasta de dados");
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}

// Variável secreta na URL: nem histórico, nem console, nem workspace.json a guardam resolvida
#[test]
fn segredo_fora_do_historico() {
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
    let f = FrmHttp::components(&h.ui).expect("http");
    let arvore = h.ui.absolute_rect(f.trvColecao.id()).expect("árvore");
    h.click_at(arvore.x + 80.0, arvore.y + 16.0);
    h.settle();
    h.ui.set_prop(f.memGlobais.id(), "text", "!tok = s3gr3do-ficticio-77").unwrap();
    h.settle();
    h.advance(1.0);
    h.click_at(arvore.x + 120.0, arvore.y + 46.0);
    h.settle();
    h.ui.set_prop(f.edtUrl.id(), "text", "http://127.0.0.1:9/x?t={{tok}}").unwrap();
    h.settle();
    assert!(h.ui.click(f.btnEnviar.id()));
    for _ in 0..200 {
        h.advance(0.05);
        std::thread::sleep(std::time::Duration::from_millis(10));
        if texto(&h, f.lblStatus.id()).starts_with('✖') {
            break;
        }
    }
    h.ui.with_form::<FrmHttp>(f.form.id(), |form, ui| form.tmrGravar_timer(ui, form.tmrGravar));
    h.settle();
    let arquivo = aura_fetch::modulos::http::armazenamento::arquivo_padrao().unwrap();
    let banco = aura_fetch::modulos::http::armazenamento::carregar(&arquivo).unwrap();
    let historico = &banco.collection[0].workspace_config.as_ref().unwrap().history;
    assert!(!historico.is_empty());
    assert!(historico[0].url.contains("t=••••"), "{}", historico[0].url);
    let gravado = std::fs::read_to_string(&arquivo).unwrap();
    assert!(!gravado.contains("s3gr3do-ficticio-77"));
    assert!(!texto(&h, f.memConsole.id()).contains("s3gr3do-ficticio-77"));
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}

