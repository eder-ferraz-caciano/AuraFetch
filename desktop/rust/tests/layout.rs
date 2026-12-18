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

// #region Largura útil de todos os controles
/// (atalho, aba do TabControl ou None, nome do form, arquivo do form): toda ferramenta e aba
const FERRAMENTAS: &[(char, Option<i64>, &str, &str)] = &[
    ('1', None, "frmDiagram", "diagram/diagram.json"),
    ('2', None, "frmIngest", "ingest/ingest.json"),
    ('3', None, "frmRtsp", "rtsp/rtsp.json"),
    ('4', None, "frmRede", "rede/rede.json"),
    ('5', Some(0), "frmCodificar", "texto/codificar.json"),
    ('5', Some(1), "frmHash", "texto/hash.json"),
    ('5', Some(2), "frmJsonYaml", "texto/jsonyaml.json"),
    ('5', Some(3), "frmDiff", "texto/diff.json"),
    ('5', Some(4), "frmRegex", "texto/regex.json"),
    ('6', Some(0), "frmUuid", "geradores/uuid.json"),
    ('6', Some(1), "frmSenha", "geradores/senha.json"),
    ('6', Some(2), "frmCodigos", "geradores/codigos.json"),
    ('7', Some(0), "frmDocumentos", "validacao/documentos.json"),
    ('7', Some(1), "frmJwt", "validacao/jwt.json"),
    ('7', Some(2), "frmCron", "validacao/cron.json"),
    ('8', None, "frmZplDpl", "etiquetas/zpldpl.json"),
];

/// A largura mínima útil por classe de controle
fn largura_minima(classe: &str) -> Option<f32> {
    match classe {
        "Memo" | "CodeEditor" | "ListBox" | "DataGrid" | "TreeView" => Some(140.0),
        "Edit" | "ComboBox" => Some(80.0),
        "NumberBox" => Some(60.0),
        "Label" | "CheckBox" | "Button" => Some(36.0),
        _ => None,
    }
}

// Os controles do form (com a cadeia de pais), fora os que já nascem escondidos
fn controles(
    no: &serde_json::Value,
    pais: &mut Vec<String>,
    saida: &mut Vec<(Vec<String>, String, String)>,
) {
    for filho in no["children"].as_array().into_iter().flatten() {
        if filho["visible"] == serde_json::Value::Bool(false) {
            continue;
        }
        let nome = filho["name"].as_str().unwrap_or_default().to_string();
        let classe = filho["class"].as_str().unwrap_or_default().to_string();
        saida.push((pais.clone(), nome.clone(), classe));
        pais.push(nome);
        controles(filho, pais, saida);
        pais.pop();
    }
}

// Visível de verdade: o controle e todos os pais com visible = true
fn visivel(h: &Headless, form: &str, pais: &[String], nome: &str) -> bool {
    pais.iter()
        .chain(std::iter::once(&nome.to_string()))
        .all(|n| {
            let Some(id) = h.ui.find_path(&format!("{form}.{n}")) else {
                return false;
            };
            !matches!(
                h.ui.get_prop(id, "visible"),
                Ok(aylis::prelude::PropValue::Bool(false))
            )
        })
}

// Nenhum controle de conteúdo fica estreito demais em nenhum tamanho, em nenhuma ferramenta
#[test]
fn nenhum_controle_fica_estreito() {
    let pasta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../forms");
    let mut erros = Vec::new();
    for tamanho in TAMANHOS {
        let mut h = aura_fetch::app().expect("app").headless();
        h.resize(tamanho.0, tamanho.1);
        h.settle();
        let _ = h.render_rgba();
        for (tecla, aba, form, arquivo) in FERRAMENTAS {
            ctrl(&mut h, *tecla);
            if let Some(indice) = aba {
                let pai = match tecla {
                    '5' => "frmTexto",
                    '6' => "frmGeradores",
                    _ => "frmValidacao",
                };
                let id =
                    h.ui.find_path(&format!("{pai}.tabFerramentas"))
                        .expect("tab");
                let _ = h.ui.set_prop(id, "tab_index", *indice);
                h.settle();
                h.advance(0.3);
                let _ = h.render_rgba();
            }
            let texto = std::fs::read_to_string(pasta.join(arquivo)).expect(arquivo);
            let json: serde_json::Value = serde_json::from_str(&texto).expect("json");
            let mut lista = Vec::new();
            controles(&json["root"], &mut Vec::new(), &mut lista);
            for (pais, nome, classe) in lista {
                let Some(minimo) = largura_minima(&classe) else {
                    continue;
                };
                if !visivel(&h, form, &pais, &nome) {
                    continue;
                }
                let Some(id) = h.ui.find_path(&format!("{form}.{nome}")) else {
                    continue;
                };
                let r = h.ui.absolute_rect(id).expect("rect");
                if r.width < minimo || r.x + r.width > tamanho.0 + 1.0 {
                    erros.push(format!(
                        "{tamanho:?} {form}.{nome} ({classe}): x {:.0}, largura {:.0} (mínimo {minimo})",
                        r.x, r.width
                    ));
                }
            }
        }
    }
    assert!(
        erros.is_empty(),
        "controles estreitos:\n{}",
        erros.join("\n")
    );
}
// #endregion
