//! Do tamanho mínimo da janela a uma tela grande, os controles de cada ferramenta ficam inteiros
//! na tela, com largura e altura de verdade (no QA, a 1000 px a situação das Etiquetas tinha
//! largura 0). As barras quebram linha (FlowLayout) em vez de depender do mínimo da janela.

use aylis::headless::Headless;
use aylis::prelude::{Key, KeyEvent, Modifiers};

/// O tamanho mínimo da janela (o `min_width`/`min_height` do frmPrincipal) e outros comuns.
const TAMANHOS: [(f32, f32); 4] = [
    (760.0, 640.0),
    (1000.0, 700.0),
    (1366.0, 768.0),
    (1920.0, 1080.0),
];

/// (atalho, aba a abrir antes como (caminho do TabControl, índice), controles a conferir)
const TELAS: &[(char, Option<(&str, i64)>, &[&str])] = &[
    (
        '1',
        None,
        &[
            "frmDiagram.edtCaminho",
            "frmDiagram.btnAbrirCaminho",
            "frmDiagram.lblPasta",
        ],
    ),
    (
        '2',
        None,
        &[
            "frmIngest.btnCopiar",
            "frmIngest.btnSalvarResumo",
            "frmIngest.lblSituacao",
        ],
    ),
    (
        '3',
        None,
        &[
            "frmRtsp.edtUrl",
            "frmRtsp.btnSalvarFoto",
            "frmRtsp.trkPanX",
            "frmRtsp.trkPanY",
            "frmRtsp.memDiagnostico",
        ],
    ),
    (
        '4',
        None,
        &["frmRede.edtHost", "frmRede.btnDns", "frmRede.memResultado"],
    ),
    (
        '6',
        Some(("frmGeradores.tabFerramentas", 2)),
        &["frmCodigos.btnSalvarLote", "frmCodigos.lblDica"],
    ),
    (
        '8',
        None,
        &[
            "frmZplDpl.lblSituacao",
            "frmZplDpl.lblPrevia",
            "frmZplDpl.edtImpressora",
            "frmZplDpl.btnImprimir",
        ],
    ),
];

// #region Auxiliares
// Aperta uma tecla com o Ctrl e deixa a tela pronta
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
    h.advance(0.3);
    let _ = h.render_rgba();
}
// #endregion

// #region Teste
// Cada controle importante aparece inteiro em cada tamanho
#[test]
fn controles_cabem_em_cada_tamanho() {
    let mut erros = Vec::new();
    for tamanho in TAMANHOS {
        conferir(tamanho, &mut erros);
    }
    assert!(
        erros.is_empty(),
        "fora da tela ou sem tamanho:\n{}",
        erros.join("\n")
    );
}

// Abre cada ferramenta num tamanho de janela e anota o que não cabe
#[allow(non_snake_case)]
fn conferir(MINIMO: (f32, f32), erros: &mut Vec<String>) {
    let mut h = aura_fetch::app().expect("app").headless();
    h.resize(MINIMO.0, MINIMO.1);
    h.settle();
    let _ = h.render_rgba();
    for (tecla, aba, nomes) in TELAS {
        ctrl(&mut h, *tecla);
        if let Some((tab, indice)) = aba {
            let id = h.ui.find_path(tab).expect(tab);
            let _ = h.ui.set_prop(id, "tab_index", *indice);
            h.advance(0.3);
            let _ = h.render_rgba();
        }
        for nome in *nomes {
            let Some(id) = h.ui.find_path(nome) else {
                erros.push(format!("{MINIMO:?} {nome}: não achei"));
                continue;
            };
            let r = h.ui.absolute_rect(id).expect("rect");
            let dentro = r.x >= 0.0
                && r.y >= 0.0
                && r.x + r.width <= MINIMO.0 + 1.0
                && r.y + r.height <= MINIMO.1 + 1.0;
            if r.width < 20.0 || r.height < 10.0 || !dentro {
                erros.push(format!(
                    "{nome}: [{:.0}, {:.0}, {:.0}, {:.0}]",
                    r.x, r.y, r.width, r.height
                ));
            }
        }
    }
    assert!(
        erros.is_empty(),
        "fora da tela ou sem tamanho:\n{}",
        erros.join("\n")
    );
}
// #endregion
