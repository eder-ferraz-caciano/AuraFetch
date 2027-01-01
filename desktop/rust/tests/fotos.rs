//! Fotos de cada tela sem janela (`aylis::headless`), para acompanhar o visual etapa a etapa.
//! Rodar: `AURAFETCH_FOTOS=antes cargo test --test fotos -- --ignored`. As fotos vão para
//! `docs/design/desktop/<etapa>/<nn>-<tela>.png`.

use aura_fetch::generated::*;
use aylis::prelude::handles::Handle;

// #region Fotos
/// As telas do trilho, na ordem dos itens: (índice, nome do arquivo, aba da categoria).
const TELAS: [(i64, &str, Option<i64>); 20] = [
    (0, "diagram", None),
    (1, "ingest", None),
    (2, "rtsp", None),
    (3, "rede", None),
    (4, "texto-codificar", Some(0)),
    (4, "texto-hash", Some(1)),
    (4, "texto-jsonyaml", Some(2)),
    (4, "texto-diff", Some(3)),
    (4, "texto-regex", Some(4)),
    (5, "geradores-uuid", Some(0)),
    (5, "geradores-senha", Some(1)),
    (5, "geradores-codigos", Some(2)),
    (6, "validacao-documentos", Some(0)),
    (6, "validacao-jwt", Some(1)),
    (6, "validacao-cron", Some(2)),
    (7, "etiquetas-zpldpl", Some(0)),
    (8, "http", None),
    (9, "banco", None),
    (10, "fluxos", None),
    (11, "testes-api", None),
];

// Tira uma foto de cada tela no tamanho 1280×800
#[test]
#[ignore]
fn fotos_das_telas() {
    let etapa = std::env::var("AURAFETCH_FOTOS").unwrap_or_else(|_| "atual".into());
    let pasta = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../docs/design/desktop")
        .join(&etapa);
    std::fs::create_dir_all(&pasta).expect("pasta das fotos");
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1280.0, 800.0);
    h.settle();
    for (n, (item, nome, aba)) in TELAS.iter().enumerate() {
        let principal = FrmPrincipal::components(&h.ui).expect("principal");
        principal.navFerramentas.set_item_index(&mut h.ui, *item);
        principal.pilhaFerramentas.set_tab_index(&mut h.ui, *item);
        h.settle();
        if let Some(aba) = aba {
            abrir_aba(&mut h.ui, *item, *aba);
            h.settle();
        }
        h.advance(0.5);
        h.leave();
        h.save_png(pasta.join(format!("{:02}-{nome}.png", n + 1)))
            .expect("png");
    }
    // A paleta aberta com Ctrl+K e uma busca
    let ctrl_k = aylis::prelude::KeyEvent {
        key: aylis::prelude::Key::Char('k'),
        modifiers: aylis::prelude::Modifiers {
            ctrl: true,
            ..Default::default()
        },
        ..Default::default()
    };
    h.press_with(ctrl_k);
    h.settle();
    h.type_text("jw");
    h.advance(0.5);
    h.save_png(pasta.join("17-paleta.png")).expect("png");
    // O aviso de cópia: fecha a paleta, vai ao UUID e copia
    h.press(aylis::prelude::Key::Escape);
    principal_ir(&mut h, 5, Some(0));
    let uuid = FrmUuid::components(&h.ui).expect("uuid");
    h.ui.click(uuid.btnGerar.id());
    h.ui.click(uuid.btnCopiar.id());
    h.advance(0.3);
    h.save_png(pasta.join("18-aviso-copiado.png")).expect("png");
    // O editor de código com JSON de verdade (realce e números de linha)
    principal_ir(&mut h, 4, Some(2));
    let json = FrmJsonYaml::components(&h.ui).expect("jsonyaml");
    let exemplo = "{\n  \"nome\": \"AuraFetch\",\n  \"versao\": 2,\n  \"desktop\": true,\n  \"ferramentas\": [\"diagram\", \"ingest\", \"rtsp\"]\n}";
    json.memEntrada.set_text(&mut h.ui, exemplo);
    h.settle();
    h.advance(0.5);
    h.save_png(pasta.join("19-editor-json.png")).expect("png");
    // As mesmas telas no tema claro
    aura_fetch::compartilhado::tema::aplicar(&mut h.ui, false).expect("tema claro");
    h.settle();
    h.save_png(pasta.join("20-claro-jsonyaml.png"))
        .expect("png");
    for (categoria, aba, nome) in [
        (0, None, "diagram"),
        (6, Some(1), "jwt"),
        (5, Some(2), "codigos"),
    ] {
        principal_ir(&mut h, categoria, aba);
        h.advance(0.3);
        h.save_png(pasta.join(format!("21-claro-{nome}.png")))
            .expect("png");
    }
}

// Abre a categoria e a aba pelo frmPrincipal
fn principal_ir(h: &mut aylis::headless::Headless, categoria: i64, aba: Option<i64>) {
    let principal = FrmPrincipal::components(&h.ui).expect("principal");
    principal
        .navFerramentas
        .set_item_index(&mut h.ui, categoria);
    principal
        .pilhaFerramentas
        .set_tab_index(&mut h.ui, categoria);
    if let Some(aba) = aba {
        abrir_aba(&mut h.ui, categoria, aba);
    }
    h.settle();
}

// Escolhe a aba da ferramenta dentro do form da categoria
fn abrir_aba(ui: &mut aylis::prelude::Ui, categoria: i64, aba: i64) {
    match categoria {
        4 => FrmTexto::components(ui).map(|f| f.tabFerramentas.set_tab_index(ui, aba)),
        5 => FrmGeradores::components(ui).map(|f| f.tabFerramentas.set_tab_index(ui, aba)),
        6 => FrmValidacao::components(ui).map(|f| f.tabFerramentas.set_tab_index(ui, aba)),
        7 => FrmEtiquetas::components(ui).map(|f| f.tabFerramentas.set_tab_index(ui, aba)),
        _ => None,
    };
}
// #endregion
