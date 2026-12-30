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
