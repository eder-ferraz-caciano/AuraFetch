//! QA r5 (acessibilidade): todo controle na ordem do Tab da tela Testes de API mostra o anel de
//! foco (a imagem com o foco nele difere da sem, em volta dele). No Aylis 0.26, a "transition"
//! do estilo apagava o anel do botão que foi habilitado depois (set_enabled): o tema não a usa.

use aura_fetch::generated::{FrmPrincipal, FrmTestesApi};
use aylis::prelude::handles::Handle;
use aylis::prelude::{EventArgs, Key, KeyEvent, Modifiers};

// #region Teste
#[test]
fn todo_controle_mostra_o_foco() {
    let dir = std::env::temp_dir().join(format!("af-foco-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("a.yaml"),
        "nome: A\ncasos:\n  - nome: L1\n    pedido: { url: \"http://127.0.0.1:9/l\" }\n",
    )
    .unwrap();
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1280.0, 800.0);
    h.settle();
    h.press_with(KeyEvent {
        key: Key::Char('0'),
        modifiers: Modifiers {
            ctrl: true,
            ..Default::default()
        },
        ..Default::default()
    });
    for _ in 0..10 {
        h.advance(0.1);
        h.settle();
    }
    let p = FrmPrincipal::components(&h.ui).unwrap();
    let f = FrmTestesApi::components(&h.ui).unwrap();
    h.ui.fire(
        f.dlgPasta.id(),
        "on_select",
        &EventArgs::List(vec![dir.display().to_string()]),
    );
    h.settle();
    let raiz = h.ui.root_of(p.form.id());
    let mut sem_anel = Vec::new();
    let ordem = h.ui.tab_order(raiz);
    assert!(ordem.len() >= 12, "{}", ordem.len());
    for id in ordem {
        assert!(h.ui.set_focus(id));
        h.advance(0.5);
        let (com, w, alt) = h.render_rgba().unwrap();
        let outro = if id == p.btnTema.id() {
            f.btnAbrirPasta.id()
        } else {
            p.btnTema.id()
        };
        h.ui.set_focus(outro);
        h.advance(0.5);
        let (sem, _, _) = h.render_rgba().unwrap();
        let r = h.ui.absolute_rect(id).unwrap();
        let (x0, y0) = ((r.x - 4.0).max(0.0) as usize, (r.y - 4.0).max(0.0) as usize);
        let (x1, y1) = (
            ((r.right() + 4.0) as usize).min(w as usize),
            ((r.bottom() + 4.0) as usize).min(alt as usize),
        );
        let mudou = (y0..y1)
            .flat_map(|y| (x0..x1).map(move |x| (y * w as usize + x) * 4))
            .filter(|&i| com[i..i + 3] != sem[i..i + 3])
            .count();
        if mudou < 40 {
            sem_anel.push(format!("{} ({mudou} px)", h.ui.path_of(id)));
        }
    }
    assert!(sem_anel.is_empty(), "sem anel de foco: {sem_anel:?}");
    std::fs::remove_dir_all(&dir).ok();
}
// #endregion
