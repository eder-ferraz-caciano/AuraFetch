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
    // A janela pinta antes da primeira tecla (a caixa do trilho mede o conteúdo ao pintar)
    let _ = h.render_rgba();
    h.press_with(KeyEvent {
        key: Key::Char('t'),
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

// QA r6: a caixa desmarcada e sem foco tem borda visível (antes, todos os pixels eram o fundo),
// nos dois temas
#[test]
fn caixa_desmarcada_aparece() {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1280.0, 800.0);
    h.settle();
    h.press_with(KeyEvent {
        key: Key::Char('t'),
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
    for tema in ["escuro", "claro"] {
        let p = FrmPrincipal::components(&h.ui).unwrap();
        let f = FrmTestesApi::components(&h.ui).unwrap();
        h.ui.set_focus(p.btnTema.id());
        h.advance(0.5);
        let (img, w, _) = h.render_rgba().unwrap();
        for chk in [f.chkPararNaFalha.id(), f.chkParalelo.id()] {
            let r = h.ui.absolute_rect(chk).unwrap();
            let px = |x: f32, y: f32| {
                let i = (y as usize * w as usize + x as usize) * 4;
                [img[i] as i32, img[i + 1] as i32, img[i + 2] as i32]
            };
            let fundo = px(r.x - 3.0, r.y + r.height / 2.0);
            let mut borda = 0;
            // Só a caixa (18 px a 1 px da esquerda, no meio da altura); o texto fica fora
            let topo = r.y + ((r.height - 18.0) / 2.0).round();
            for y in topo as usize..(topo + 18.0) as usize {
                for x in (r.x + 1.0) as usize..(r.x + 19.0) as usize {
                    let c = px(x as f32, y as f32);
                    if (0..3).map(|k| (c[k] - fundo[k]).abs()).sum::<i32>() > 60 {
                        borda += 1;
                    }
                }
            }
            assert!(
                borda >= 30,
                "tema {tema}: {} sem borda ({borda} px)",
                h.ui.path_of(chk)
            );
        }
        h.ui.click(p.btnTema.id());
        h.advance(0.5);
        h.settle();
    }
}

// QA r6: o ToastStack vazio não é uma parada do Tab; com aviso na tela, é
#[test]
fn pilha_de_avisos_vazia_fora_do_tab() {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1280.0, 800.0);
    h.settle();
    let p = FrmPrincipal::components(&h.ui).unwrap();
    let raiz = h.ui.root_of(p.form.id());
    let pilha = p.tstAvisos.id();
    assert!(!h.ui.tab_order(raiz).contains(&pilha), "vazia no começo");
    aura_fetch::compartilhado::avisos::erro(&mut h.ui, "Teste", "um aviso");
    h.settle();
    assert!(h.ui.tab_order(raiz).contains(&pilha), "com aviso");
    h.ui.set_focus(pilha);
    // O erro fica 5 s; depois o timer tira a pilha do Tab e o foco anda
    for _ in 0..14 {
        h.advance(0.5);
        h.settle();
    }
    assert!(
        !h.ui.tab_order(raiz).contains(&pilha),
        "vazia depois do prazo"
    );
    assert_ne!(h.ui.focused(raiz), Some(pilha));
}

// Luminância relativa (WCAG) de um pixel
fn luminancia(c: [u8; 3]) -> f64 {
    let canal = |v: u8| {
        let v = v as f64 / 255.0;
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * canal(c[0]) + 0.7152 * canal(c[1]) + 0.0722 * canal(c[2])
}

// QA r7: a caixa marcada tem o ✓ com contraste de pelo menos 3:1 contra o fundo dela, nos dois
// temas (no claro, o ✓ branco ficava sobre o quase branco)
#[test]
fn caixa_marcada_tem_contraste() {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1280.0, 800.0);
    h.settle();
    h.press_with(KeyEvent {
        key: Key::Char('t'),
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
    for tema in ["escuro", "claro"] {
        let p = FrmPrincipal::components(&h.ui).unwrap();
        let f = FrmTestesApi::components(&h.ui).unwrap();
        f.chkPararNaFalha.set_checked(&mut h.ui, true);
        h.ui.set_focus(p.btnTema.id());
        h.advance(0.5);
        let (img, w, _) = h.render_rgba().unwrap();
        let r = h.ui.absolute_rect(f.chkPararNaFalha.id()).unwrap();
        // O miolo da caixa (sem a borda): o ✓ e o preenchimento
        let topo = r.y + ((r.height - 18.0) / 2.0).round();
        let mut lums = Vec::new();
        for y in (topo + 3.0) as usize..(topo + 15.0) as usize {
            for x in (r.x + 4.0) as usize..(r.x + 16.0) as usize {
                let i = (y * w as usize + x) * 4;
                lums.push(luminancia([img[i], img[i + 1], img[i + 2]]));
            }
        }
        let (min, max) = lums
            .iter()
            .fold((f64::MAX, f64::MIN), |(a, b), &l| (a.min(l), b.max(l)));
        let razao = (max + 0.05) / (min + 0.05);
        assert!(razao >= 3.0, "tema {tema}: ✓ com contraste {razao:.2}:1");
        h.ui.click(p.btnTema.id());
        h.advance(0.5);
        h.settle();
    }
}
// #endregion
