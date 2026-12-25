//! Navega pelas 10 categorias de três jeitos (atalho Ctrl+1…9 e Ctrl+0, paleta Ctrl+K e clique no
//! trilho) e confere, depois de cada troca, que o app continua respondendo: a tela certa, o
//! cabeçalho certo e um evento novo do frmPrincipal ainda roda (a paleta abre e fecha).

use aura_fetch::compartilhado::paleta::CABECALHOS;
use aura_fetch::compartilhado::paleta::FERRAMENTAS;
use aura_fetch::generated::*;
use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use aylis::prelude::{Key, KeyEvent, Modifiers};

// #region Auxiliares
// O app sem janela, já assentado
fn abrir() -> Headless {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1280.0, 800.0);
    h.settle();
    h
}

// Aperta uma tecla com o Ctrl
fn ctrl(h: &mut Headless, c: char) {
    h.press_with(KeyEvent {
        key: Key::Char(c),
        modifiers: Modifiers {
            ctrl: true,
            ..Default::default()
        },
        ..Default::default()
    });
    h.settle();
}

// Confere a categoria aberta e que o frmPrincipal ainda atende eventos
fn conferir(h: &mut Headless, categoria: i64, como: &str) {
    let principal = FrmPrincipal::components(&h.ui).expect("principal");
    assert_eq!(
        principal.navFerramentas.item_index(&h.ui),
        categoria,
        "{como}: trilho"
    );
    assert_eq!(
        principal.pilhaFerramentas.tab_index(&h.ui),
        categoria,
        "{como}: pilha"
    );
    let titulo = principal.lblTituloFerramenta.text(&h.ui);
    assert_eq!(
        titulo, CABECALHOS[categoria as usize].0,
        "{como}: cabeçalho"
    );
    ctrl(h, 'k');
    assert!(
        principal.pnlPaleta.visible(&h.ui),
        "{como}: a paleta não abriu (form travado?)"
    );
    h.press(Key::Escape);
    h.settle();
    assert!(
        !principal.pnlPaleta.visible(&h.ui),
        "{como}: a paleta não fechou"
    );
}
// #endregion

// #region Testes
// Ctrl+1…9 e Ctrl+0 (a décima), ida e volta
#[test]
fn atalhos_navegam_e_o_app_responde() {
    let mut h = abrir();
    let total = CABECALHOS.len() as i64;
    for categoria in (0..total).chain((0..total).rev()) {
        let tecla = if categoria == 9 {
            '0'
        } else {
            char::from(b'1' + categoria as u8)
        };
        ctrl(&mut h, tecla);
        conferir(&mut h, categoria, &format!("Ctrl+{tecla}"));
    }
}

// Cada comando de ferramenta da paleta: Ctrl+K, digita o nome, Enter
#[test]
fn paleta_navega_e_o_app_responde() {
    let mut h = abrir();
    for (id, nome, _, descricao, ..) in FERRAMENTAS.iter().filter(|(id, ..)| *id != "tema") {
        ctrl(&mut h, 'k');
        h.type_text(descricao);
        h.settle();
        h.press(Key::Enter);
        h.settle();
        let categoria: i64 = id.split('.').next().unwrap().parse().unwrap();
        conferir(&mut h, categoria, &format!("paleta {nome}"));
    }
}

// Clique de mouse em cada destino do trilho
#[test]
fn trilho_navega_e_o_app_responde() {
    let mut h = abrir();
    let trilho = FrmPrincipal::components(&h.ui)
        .expect("principal")
        .navFerramentas
        .id();
    let area = h.ui.absolute_rect(trilho).expect("trilho na tela");
    let total = CABECALHOS.len() as i64;
    for categoria in (0..total).rev().chain(0..total) {
        // Cada destino ocupa 68 pt a partir do topo do trilho (ícone e rótulo)
        let y = area.y + 34.0 + 68.0 * categoria as f32;
        // O trilho calcula as áreas de clique ao pintar: pinta antes, como a janela faria
        let _ = h.render_rgba();
        h.click_at(area.x + area.width / 2.0, y);
        h.settle();
        conferir(&mut h, categoria, &format!("clique no destino {categoria}"));
    }
}

// O tema troca pelo atalho e a navegação segue funcionando depois
#[test]
fn tema_pelo_atalho_e_o_app_responde() {
    let mut h = abrir();
    h.press_with(KeyEvent {
        key: Key::Char('l'),
        modifiers: Modifiers {
            ctrl: true,
            shift: true,
            ..Default::default()
        },
        ..Default::default()
    });
    h.settle();
    assert!(
        !aura_fetch::compartilhado::tema::escuro(&h.ui),
        "não trocou para o claro"
    );
    ctrl(&mut h, '7');
    conferir(&mut h, 6, "Ctrl+7 depois do tema");
    // Volta ao escuro: a troca fica gravada nas preferências de quem roda o teste
    h.press_with(KeyEvent {
        key: Key::Char('l'),
        modifiers: Modifiers {
            ctrl: true,
            shift: true,
            ..Default::default()
        },
        ..Default::default()
    });
    h.settle();
    assert!(aura_fetch::compartilhado::tema::escuro(&h.ui));
}
// #endregion
