//! Uso do dia a dia: o trilho rola numa janela baixa (nenhuma ferramenta fica fora do
//! alcance), F1 mostra os atalhos e o Esc fecha, Ctrl+Enter roda a ação principal da tela,
//! e o app reabre na última ferramenta. Arquivo próprio: a ferramenta lembrada não vaza para
//! os outros testes.

use aura_fetch::generated::*;
use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use aylis::prelude::{Key, KeyEvent, Modifiers, PointF, WheelEvent};

// #region Auxiliares
// O app sem janela no tamanho pedido
fn abrir(largura: f32, altura: f32) -> Headless {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(largura, altura);
    h.settle();
    h.advance(0.3);
    h
}

// Uma tecla com o Ctrl
fn ctrl(h: &mut Headless, key: Key) {
    h.press_with(KeyEvent {
        key,
        modifiers: Modifiers {
            ctrl: true,
            ..Default::default()
        },
        ..Default::default()
    });
    h.settle();
}
// #endregion

// #region Testes
#[test]
fn uso_diario() {
    // As preferências num arquivo (como no app de verdade), para sobreviver à reabertura
    let dados = std::env::temp_dir().join(format!("af-uso-diario-{}", std::process::id()));
    // SAFETY: o único teste deste arquivo, antes de qualquer thread do app
    unsafe { std::env::set_var("AURAFETCH_DADOS", &dados) };
    // 760×640: o trilho não cabe, a roda rola até o último item
    let mut h = abrir(760.0, 640.0);
    let p = FrmPrincipal::components(&h.ui).unwrap();
    let caixa = h.ui.absolute_rect(p.scrNavegacao.id()).unwrap();
    let antes = h.ui.absolute_rect(p.navFerramentas.id()).unwrap();
    assert!(antes.height > caixa.height, "{antes:?} cabe em {caixa:?}");
    let raiz = h.form().unwrap();
    h.ui.wheel(
        raiz,
        WheelEvent {
            position: PointF::new(caixa.x + 40.0, caixa.y + 300.0),
            delta: PointF::new(0.0, -2000.0),
            modifiers: Default::default(),
            touch: false,
            lines: false,
        },
    );
    h.advance(0.5);
    let depois = h.ui.absolute_rect(p.navFerramentas.id()).unwrap();
    assert!(
        (depois.y + depois.height - (caixa.y + caixa.height)).abs() < 2.0,
        "o fim do trilho ({depois:?}) não chegou ao fim da caixa ({caixa:?})"
    );

    // F1 abre os atalhos, Esc fecha; Ctrl+/ também abre
    h.press(Key::F(1));
    h.settle();
    assert!(p.pnlAjuda.visible(&h.ui));
    assert!(p.lblAtalhos.text(&h.ui).contains("Ctrl+Enter"));
    h.press(Key::Escape);
    h.settle();
    assert!(!p.pnlAjuda.visible(&h.ui));
    ctrl(&mut h, Key::Char('/'));
    assert!(p.pnlAjuda.visible(&h.ui));
    h.press(Key::Escape);
    h.settle();

    // Ctrl+Enter nos Geradores (UUID) gera de novo
    ctrl(&mut h, Key::Char('6'));
    h.advance(0.2);
    let uuid = FrmUuid::components(&h.ui).unwrap();
    let primeiro = uuid.memUuids.text(&h.ui);
    ctrl(&mut h, Key::Enter);
    h.advance(0.2);
    assert_ne!(uuid.memUuids.text(&h.ui), primeiro, "Ctrl+Enter não gerou");
    // O host usado no Rede fica lembrado (porta fechada local: o teste não sai da máquina)
    ctrl(&mut h, Key::Char('4'));
    h.advance(0.2);
    let rede = FrmRede::components(&h.ui).unwrap();
    rede.edtHost.set_text(&mut h.ui, "127.0.0.1");
    rede.edtPorta.set_text(&mut h.ui, "1");
    assert!(h.ui.click(rede.btnPorta.id()));
    h.advance(0.3);
    ctrl(&mut h, Key::Char('6'));
    drop(h);

    // Reabrir: volta nos Geradores
    let h = abrir(1280.0, 800.0);
    let p = FrmPrincipal::components(&h.ui).unwrap();
    assert_eq!(p.navFerramentas.item_index(&h.ui), 5);
    assert_eq!(p.pilhaFerramentas.tab_index(&h.ui), 5);
    let mut h = h;
    ctrl(&mut h, Key::Char('4'));
    h.advance(0.2);
    let rede = FrmRede::components(&h.ui).unwrap();
    assert_eq!(rede.edtHost.text(&h.ui), "127.0.0.1");
    let _ = std::fs::remove_dir_all(&dados);
}
// #endregion
