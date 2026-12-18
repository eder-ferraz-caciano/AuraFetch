//! Do tamanho mínimo da janela a uma tela grande, os controles de cada ferramenta ficam inteiros
//! na tela, com largura e altura de verdade (no QA, a 1000 px a situação das Etiquetas tinha
//! largura 0). As barras quebram linha (FlowLayout) em vez de depender do mínimo da janela.

use aylis::headless::Headless;
use aylis::prelude::PropValue;
use aylis::prelude::{Key, KeyEvent, Modifiers};

/// O tamanho mínimo da janela (o `min_width`/`min_height` do frmPrincipal) e outros comuns.
const TAMANHOS: [(f32, f32); 5] = [
    (1200.0, 763.0),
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
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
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
    ('9', None, "frmHttp", "http/http.json"),
];

/// A largura e a altura mínimas úteis por classe de controle
fn tamanho_minimo(classe: &str) -> Option<(f32, f32)> {
    match classe {
        "Memo" | "CodeEditor" | "ListBox" | "DataGrid" | "TreeView" => Some((140.0, 60.0)),
        "Svg" => Some((160.0, 80.0)),
        "NodeGraph" | "Image" | "Barcode" => Some((180.0, 80.0)),
        "Edit" | "ComboBox" => Some((80.0, 24.0)),
        "NumberBox" => Some((60.0, 24.0)),
        "CheckBox" | "Button" | "TrackBar" => Some((36.0, 20.0)),
        "Label" => Some((36.0, 14.0)),
        _ => None,
    }
}

// Dois retângulos se cobrem (mais que a borda de 1 px)
fn cobrem(a: &aylis::prelude::RectF, b: &aylis::prelude::RectF) -> bool {
    let x = (a.x + a.width).min(b.x + b.width) - a.x.max(b.x);
    let y = (a.y + a.height).min(b.y + b.height) - a.y.max(b.y);
    x > 1.0 && y > 1.0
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
fn nenhum_controle_fica_estreito_baixo_ou_coberto() {
    let pasta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../forms");
    let mut erros = Vec::new();
    for tamanho in TAMANHOS {
        let mut h = aura_fetch::app_de_teste().expect("app").headless();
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
            // A URL do HTTP precisa mostrar um endereço típico (QA r11: 152 px em 760×640)
            if *form == "frmHttp" {
                let id = h.ui.find_path("frmHttp.edtUrl").expect("edtUrl");
                let largura = h.ui.absolute_rect(id).map_or(0.0, |r| r.width);
                if largura < 250.0 {
                    erros.push(format!(
                        "{tamanho:?} frmHttp.edtUrl com {largura} px (mínimo 250)"
                    ));
                }
                // Cada tipo de corpo deixa área útil para o editor (QA r15: a query do GraphQL
                // tinha 17 px, e 0 px em 760×640)
                let ids: std::collections::HashMap<&str, _> = [
                    "tabRequisicao",
                    "cmbCorpo",
                    "memCorpo",
                    "memGraphqlVariaveis",
                    "lblGraphqlVars",
                    "pnlGraphqlVars",
                    "edtArquivo",
                ]
                .into_iter()
                .map(|n| (n, h.ui.find_path(&format!("frmHttp.{n}")).expect(n)))
                .collect();
                let caminho = |n: &str| ids[n];
                let _ = h.ui.set_prop(caminho("tabRequisicao"), "tab_index", 3i64);
                for tipo in 0..8i64 {
                    let _ = h.ui.set_prop(caminho("cmbCorpo"), "item_index", tipo);
                    h.settle();
                    let _ = h.render_rgba();
                    for editor in ["memCorpo", "memGraphqlVariaveis"] {
                        let id = caminho(editor);
                        // As variáveis valem só com o painel delas à mostra
                        let painel = if editor == "memCorpo" {
                            id
                        } else {
                            caminho("pnlGraphqlVars")
                        };
                        if h.ui.get_prop(painel, "visible").ok() != Some(PropValue::Bool(true)) {
                            continue;
                        }
                        let r = h.ui.absolute_rect(id).expect("rect");
                        if r.height < 80.0 || r.width < 140.0 {
                            erros.push(format!(
                                "{tamanho:?} corpo {tipo}: frmHttp.{editor} com {:.0}×{:.0} (mínimo 140×80)",
                                r.width, r.height
                            ));
                        }
                    }
                    // Binário: o caminho do arquivo cabe legível (QA r16: estreito em 760 px)
                    if tipo == 4 {
                        let r = h.ui.absolute_rect(caminho("edtArquivo")).expect("rect");
                        if r.width < 220.0 {
                            erros.push(format!(
                                "{tamanho:?} corpo binário: frmHttp.edtArquivo com {:.0} px (mínimo 220)",
                                r.width
                            ));
                        }
                    }
                    let rotulo = caminho("lblGraphqlVars");
                    if h.ui.get_prop(caminho("pnlGraphqlVars"), "visible").ok()
                        == Some(PropValue::Bool(true))
                    {
                        let a = h.ui.absolute_rect(rotulo).unwrap();
                        let b = h.ui.absolute_rect(caminho("cmbCorpo")).unwrap();
                        if cobrem(&a, &b) {
                            erros.push(format!(
                                "{tamanho:?} corpo {tipo}: lblGraphqlVars cobre cmbCorpo"
                            ));
                        }
                    }
                }
                let _ = h.ui.set_prop(caminho("cmbCorpo"), "item_index", 1i64);
                let _ = h.ui.set_prop(caminho("tabRequisicao"), "tab_index", 0i64);
                h.settle();
            }
            let texto = std::fs::read_to_string(pasta.join(arquivo)).expect(arquivo);
            let json: serde_json::Value = serde_json::from_str(&texto).expect("json");
            let mut lista = Vec::new();
            controles(&json["root"], &mut Vec::new(), &mut lista);
            // (pai, nome, retângulo) dos visíveis, para conferir sobreposição entre irmãos
            let mut vistos: Vec<(Vec<String>, String, aylis::prelude::RectF)> = Vec::new();
            for (pais, nome, classe) in lista {
                if !visivel(&h, form, &pais, &nome) {
                    continue;
                }
                let Some(id) = h.ui.find_path(&format!("{form}.{nome}")) else {
                    continue;
                };
                let Some(r) = h.ui.absolute_rect(id) else {
                    continue;
                };
                if r.width > 0.0 && r.height > 0.0 {
                    vistos.push((pais.clone(), nome.clone(), r));
                }
                // O editor das Etiquetas pede uns 200 px para caber uma linha de ZPL
                if nome == "memCodigo" && *form == "frmZplDpl" && r.width < 200.0 {
                    erros.push(format!(
                        "{tamanho:?} frmZplDpl.memCodigo com {} px (mínimo 200)",
                        r.width
                    ));
                }
                let Some((largura, altura)) = tamanho_minimo(&classe) else {
                    continue;
                };
                let fora = r.x + r.width > tamanho.0 + 1.0 || r.y + r.height > tamanho.1 + 1.0;
                if r.width < largura || r.height < altura || fora {
                    erros.push(format!(
                        "{tamanho:?} {form}.{nome} ({classe}): [{:.0}, {:.0}, {:.0}, {:.0}] (mínimo {largura}×{altura})",
                        r.x, r.y, r.width, r.height
                    ));
                }
            }
            for (i, (pai_a, a, ra)) in vistos.iter().enumerate() {
                for (pai_b, b, rb) in &vistos[i + 1..] {
                    if pai_a == pai_b && cobrem(ra, rb) {
                        erros.push(format!("{tamanho:?} {form}: {a} e {b} se cobrem"));
                    }
                }
            }
        }
    }
    assert!(
        erros.is_empty(),
        "controles estreitos, baixos ou cobertos:\n{}",
        erros.join("\n")
    );
}
// #endregion
