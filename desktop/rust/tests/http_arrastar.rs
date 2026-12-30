//! Arrastar na árvore do HTTP, sem janela: a requisição entra numa pasta, volta reordenada, e a
//! pasta não entra nela mesma. A precedência das variáveis (global < ambiente < pasta < subpasta)
//! vale no envio montado, e a ordem nova sobrevive a exportar e importar.

use aura_fetch::generated::*;
use aura_fetch::modulos::http::{intercambio, modelo, montagem};
use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use aylis::prelude::{
    Key, KeyEvent, Modifiers, PointF, PointerButton, PointerEvent, PropValue,
};

// #region Auxiliares
// O texto de uma propriedade
fn texto(h: &Headless, id: aylis::prelude::ComponentId) -> String {
    match h.ui.get_prop(id, "text") {
        Ok(PropValue::String(t)) => t,
        outro => panic!("text: {outro:?}"),
    }
}

// Arrasta com o botão principal de um ponto a outro da janela, em passos
fn arrastar(h: &mut Headless, de: (f32, f32), para: (f32, f32)) {
    let f = FrmHttp::components(&h.ui).expect("http");
    let raiz = h.ui.root_of(f.trvColecao.id());
    let ev = |x: f32, y: f32| PointerEvent {
        position: PointF::new(x, y),
        button: PointerButton::Primary,
        click_count: 1,
        ..Default::default()
    };
    h.ui.pointer_move(raiz, ev(de.0, de.1));
    h.ui.pointer_down(raiz, ev(de.0, de.1));
    for i in 1..=10 {
        let t = i as f32 / 10.0;
        h.ui.pointer_move(raiz, ev(de.0 + (para.0 - de.0) * t, de.1 + (para.1 - de.1) * t));
        h.settle();
    }
    h.ui.pointer_up(raiz, ev(para.0, para.1));
    h.settle();
}

// Os nomes dos filhos de um nó, na ordem
fn filhos(banco: &modelo::Banco, id: &str) -> Vec<String> {
    modelo::achar(&banco.collection, id)
        .and_then(|n| n.children.as_ref())
        .map(|f| f.iter().map(|n| n.name.clone()).collect())
        .unwrap_or_default()
}
// #endregion

// #region Teste
// Arrasta pela tela e confere a coleção gravada e a precedência das variáveis
#[test]
fn arrastar_e_precedencia() {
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
    let arvore = h.ui.absolute_rect(f.trvColecao.id()).expect("árvore");
    let linha = |n: f32| arvore.y + 16.0 + 30.0 * n;
    let x = arvore.x + 120.0;

    // Workspace > [Exemplo]; uma pasta nova e mais uma requisição no workspace
    h.click_at(x, linha(0.0));
    assert!(h.ui.click(f.btnNovaPasta.id()));
    h.settle();
    // Um segundo depois: dois cliques seguidos no mesmo lugar seriam um duplo clique (renomear)
    h.advance(1.0);
    h.click_at(x, linha(0.0));
    assert!(h.ui.click(f.btnNovaRequisicao.id()));
    h.settle();
    let arquivo =
        aura_fetch::modulos::http::armazenamento::arquivo_padrao().expect("pasta de dados");
    let gravado = |h: &mut Headless| {
        h.advance(1.0);
        h.settle();
        aura_fetch::modulos::http::armazenamento::carregar(&arquivo).unwrap()
    };
    let banco = gravado(&mut h);
    let w = banco.collection[0].id.clone();
    let antes = filhos(&banco, &w);
    assert_eq!(antes.len(), 3, "{antes:?}");
    let pasta = banco.collection[0].children.as_ref().unwrap()[1].id.clone();

    // A primeira requisição (linha 1) solta no meio da pasta (linha 2): entra nela
    arrastar(&mut h, (x, linha(1.0)), (x, linha(2.0)));
    let banco = gravado(&mut h);
    assert_eq!(filhos(&banco, &pasta), [antes[0].clone()], "{:?}", filhos(&banco, &w));
    assert_eq!(filhos(&banco, &w), [antes[1].clone(), antes[2].clone()]);

    // A pasta (linha 1, aberta: o filho na linha 2) solta no próprio filho: recusa com aviso
    arrastar(&mut h, (x, linha(1.0)), (x, linha(2.0)));
    let banco2 = gravado(&mut h);
    assert_eq!(banco2.collection, banco.collection);
    let aviso = texto(&h, f.lblColecaoAviso.id());
    assert!(aviso.contains("dentro"), "{aviso}");

    // A última requisição (linha 3) solta na parte de cima da pasta (linha 1): antes dela
    // (o aviso acima empurrou a árvore: as linhas são medidas de novo)
    let arvore = h.ui.absolute_rect(f.trvColecao.id()).expect("árvore");
    let linha = |n: f32| arvore.y + 16.0 + 30.0 * n;
    arrastar(&mut h, (x, linha(3.0)), (x, linha(1.0) - 12.0));
    let banco = gravado(&mut h);
    assert_eq!(filhos(&banco, &w), [antes[2].clone(), antes[1].clone()]);

    // Exportar e importar preservam a ordem e o aninhamento
    let json = serde_json::to_string(&banco).unwrap();
    let importado = intercambio::importar(&json).expect("importa");
    let nomes = |nos: &[modelo::No]| -> Vec<String> { nos.iter().map(|n| n.name.clone()).collect() };
    let iw = &importado.workspaces[0];
    assert_eq!(nomes(iw.children.as_ref().unwrap()), filhos(&banco, &w));
    assert_eq!(
        nomes(iw.children.as_ref().unwrap()[1].children.as_ref().unwrap()),
        [antes[0].clone()]
    );
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}

// Global < ambiente do workspace < pasta < subpasta; a que falta fica sinalizada
#[test]
fn precedencia_das_variaveis() {
    let var = |k: &str, v: &str| modelo::Variavel { description: None,
        id: k.into(),
        key: k.into(),
        value: v.into(),
        secret: false,
    };
    let pasta = |id: &str, vars: Vec<modelo::Variavel>, filhos: Vec<modelo::No>| modelo::No {
        id: id.into(),
        name: id.into(),
        tipo: "folder".into(),
        folder_config: Some(modelo::ConfigPasta {
            variables: Some(vars),
            ..Default::default()
        }),
        children: Some(filhos),
        ..Default::default()
    };
    let mut req = modelo::No {
        id: "r".into(),
        name: "r".into(),
        tipo: "request".into(),
        request: Some(modelo::Requisicao {
            url: "http://127.0.0.1/{{a}}/{{b}}/{{c}}/{{d}}/{{nada}}".into(),
            ..Default::default()
        }),
        ..Default::default()
    };
    req.request.as_mut().unwrap().method = "GET".into();
    let sub = pasta("sub", vec![var("d", "sub")], vec![req]);
    let p = pasta("p", vec![var("c", "pasta"), var("d", "pasta")], vec![sub]);
    let mut w = modelo::novo_workspace("w");
    let config = w.workspace_config.as_mut().unwrap();
    config.environments[0].variables =
        vec![var("b", "amb"), var("c", "amb"), var("d", "amb")];
    w.children = Some(vec![p]);
    let banco = modelo::Banco {
        collection: vec![w],
        globals: vec![var("a", "glob"), var("b", "glob"), var("c", "glob"), var("d", "glob")],
        ..Default::default()
    };
    let r = modelo::achar(&banco.collection, "r").unwrap().request.clone().unwrap();
    let pedido = montagem::montar(&banco, "r", &r).expect("monta");
    assert_eq!(pedido.url, "http://127.0.0.1/glob/amb/pasta/sub/{{nada}}");
    assert_eq!(pedido.sem_valor, ["nada"]);
}
// #endregion
