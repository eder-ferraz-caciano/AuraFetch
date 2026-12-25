//! QA r4 (baixos): na janela mínima (760x640) a barra lateral rola em vez de cortar, o botão
//! Rodar não mostra "(N caracteres)" e o resumo fica à vista depois de rodar (sem toast por cima).

use aura_fetch::generated::{FrmPrincipal, FrmTestesApi};
use aylis::prelude::handles::Handle;
use aylis::prelude::{EventArgs, Key, KeyEvent, Modifiers};

// #region Teste
#[test]
fn janela_minima() {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(760.0, 640.0);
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
    let f = FrmTestesApi::components(&h.ui).expect("Testes de API aberta");
    let dir = std::env::temp_dir().join(format!("af-estreita-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("lento.yaml"), "nome: Lento demais da conta\ncasos:\n  - nome: L1\n    pedido: { url: \"http://127.0.0.1:9/l\" }\n").unwrap();
    h.ui.fire(
        f.dlgPasta.id(),
        "on_select",
        &EventArgs::List(vec![dir.display().to_string()]),
    );
    h.settle();
    let _ = h.render_rgba();
    // A barra lateral: a lista inteira é mais alta que a caixa que rola
    let caixa = h.ui.absolute_rect(p.scrFerramentas.id()).unwrap();
    let barra = h.ui.absolute_rect(p.navFerramentas.id()).unwrap();
    assert!(
        barra.height > caixa.height,
        "rola: {} > {}",
        barra.height,
        caixa.height
    );
    // O nome cabe no botão (cortado com "…" se preciso) e vai inteiro na dica (QA r8)
    let rotulo = f.btnRodarSuite.text(&h.ui);
    assert!(
        rotulo.starts_with("Rodar \"Lento") && !rotulo.contains("caracteres"),
        "{rotulo}"
    );
    assert_eq!(
        f.btnRodarSuite.hint(&h.ui),
        "Roda a suíte \"Lento demais da conta\""
    );
    h.ui.click(f.btnRodarTudo.id());
    // Espera o fim da execução (a thread roda em tempo real). "Rodando… 0 casos" também tem
    // "casos": esperar por "casos" lia o resumo no meio da execução sob carga (intermitente)
    let limite = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while std::time::Instant::now() < limite {
        h.advance(0.1);
        h.settle();
        std::thread::sleep(std::time::Duration::from_millis(20));
        let r = f.lblResumo.text(&h.ui);
        if r.contains("casos") && !r.starts_with("Rodando") {
            break;
        }
    }
    assert!(
        f.lblResumo.text(&h.ui).contains("0 de 1 casos"),
        "{}",
        f.lblResumo.text(&h.ui)
    );
    assert!(
        f.lblResumo.text(&h.ui).contains("0 de 1 asserções"),
        "o pedido que falhou conta: {}",
        f.lblResumo.text(&h.ui)
    );
    assert!(
        aura_fetch::compartilhado::avisos::recentes(5)
            .iter()
            .all(|a| a.0 != "Testes de API"),
        "sem toast vermelho do resumo"
    );
    std::fs::remove_dir_all(&dir).ok();
}
// #endregion
