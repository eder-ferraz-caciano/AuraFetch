//! QA r4 (C1): com o editor sujo, Importar, trocar de suíte, abrir pasta e Novo perguntam
//! Salvar / Descartar / Cancelar, e o texto só é gravado no arquivo do buffer.

use std::path::{Path, PathBuf};

use aura_fetch::generated::FrmTestesApi;
use aylis::prelude::handles::Handle;
use aylis::prelude::{EventArgs, TreeView};

// #region Auxiliares
struct Tela {
    h: aylis::headless::Headless,
    f: aura_fetch::generated::FrmTestesApiComponents,
    dir: PathBuf,
}

const HTML: &str =
    "nome: Html\ncasos:\n  - nome: H1\n    pedido: { url: \"http://127.0.0.1:9/h\" }\n";
const LENTO: &str =
    "nome: Lento\ncasos:\n  - nome: L1\n    pedido: { url: \"http://127.0.0.1:9/l\" }\n";

// Abre a tela numa pasta com Html e Lento (e o postman.json do QA ao lado)
fn tela(nome: &str) -> Tela {
    let dir = std::env::temp_dir().join(format!("af-sujo-{nome}-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(dir.join("suites")).unwrap();
    std::fs::create_dir_all(dir.join("outra")).unwrap();
    std::fs::write(dir.join("suites/html.yaml"), HTML).unwrap();
    std::fs::write(dir.join("suites/lento.yaml"), LENTO).unwrap();
    std::fs::write(dir.join("outra/x.yaml"), LENTO.replace("Lento", "X")).unwrap();
    std::fs::copy(
        format!("{}/tests/dados/postman.json", env!("CARGO_MANIFEST_DIR")),
        dir.join("postman.json"),
    )
    .unwrap();
    let mut app = aura_fetch::app_de_teste().expect("app");
    FrmTestesApi::create(&mut app.ui).expect("tela");
    let mut h = app.headless();
    h.resize(1280.0, 800.0);
    h.settle();
    let f = FrmTestesApi::components(&h.ui).expect("tela");
    let mut t = Tela { h, f, dir };
    let pasta = t.dir.join("suites");
    t.abrir_pasta(&pasta);
    t
}

impl Tela {
    fn abrir_pasta(&mut self, p: &Path) {
        self.h.ui.fire(
            self.f.dlgPasta.id(),
            "on_select",
            &EventArgs::List(vec![p.display().to_string()]),
        );
        self.h.settle();
    }
    fn importar(&mut self) {
        let p = self.dir.join("postman.json");
        self.h.ui.fire(
            self.f.dlgImportar.id(),
            "on_select",
            &EventArgs::List(vec![p.display().to_string()]),
        );
        self.h.settle();
    }
    // Clica na árvore no nó da suíte com esse nome
    fn escolher(&mut self, nome: &str) {
        let id = self.f.trvSuites.id();
        let caminho = {
            let t = self.h.ui.get::<TreeView>(id).unwrap();
            t.nodes()
                .iter()
                .position(|n| n.text.contains(nome))
                .map(|i| vec![i])
        };
        assert!(caminho.is_some(), "a suíte {nome} está na árvore");
        self.h
            .ui
            .get_mut::<TreeView>(id)
            .unwrap()
            .set_selected_path(caminho);
        self.h
            .ui
            .fire(id, "on_change", &EventArgs::Text(String::new()));
        self.h.settle();
    }
    fn editar(&mut self, texto: &str) {
        self.f.memSuite.set_text(&mut self.h.ui, texto.to_string());
        self.h.ui.fire(
            self.f.memSuite.id(),
            "on_change",
            &EventArgs::Text(texto.to_string()),
        );
        self.h.settle();
    }
    fn perguntando(&self) -> bool {
        self.f.pnlSujo.visible(&self.h.ui)
    }
    fn ler(&self, arquivo: &str) -> String {
        std::fs::read_to_string(self.dir.join("suites").join(arquivo)).unwrap_or_default()
    }
    fn selecionada(&self) -> String {
        self.h
            .ui
            .get::<TreeView>(self.f.trvSuites.id())
            .unwrap()
            .selected()
            .map(|n| n.text.clone())
            .unwrap_or_default()
    }
    fn arquivos(&self) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(self.dir.join("suites"))
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        v.sort();
        v
    }
}

impl Drop for Tela {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.dir).ok();
    }
}
// #endregion

// #region Testes
// A sequência do QA: inválido no editor, importar, corrigir, trocar: grava só no arquivo do buffer
#[test]
fn sequencia_do_qa() {
    let mut t = tela("qa");
    t.escolher("Html");
    t.editar("- lista: invalida");
    t.importar();
    assert!(t.perguntando(), "importar com o editor sujo pergunta");
    assert_eq!(
        t.arquivos(),
        ["html.yaml", "lento.yaml"],
        "nada importado ainda"
    );
    // Salvar com YAML inválido não grava e continua perguntando
    t.h.ui.click(t.f.btnSujoSalvar.id());
    t.h.settle();
    assert!(t.perguntando());
    assert_eq!(t.ler("html.yaml"), HTML);
    // Cancelar: nada muda, o editor continua com o texto
    t.h.ui.click(t.f.btnSujoCancelar.id());
    t.h.settle();
    assert!(!t.perguntando());
    assert_eq!(t.f.memSuite.text(&t.h.ui), "- lista: invalida");
    // Corrige e troca de suíte: pergunta; Salvar grava no Html (o arquivo do buffer)
    let conserto = HTML.replace("nome: Html", "nome: CONSERTO-DO-HTML");
    t.editar(&conserto);
    t.escolher("Lento");
    assert!(t.perguntando());
    assert!(
        t.selecionada().contains("CONSERTO") || t.selecionada().contains("Html"),
        "a árvore volta para a do buffer: {}",
        t.selecionada()
    );
    t.h.ui.click(t.f.btnSujoSalvar.id());
    t.h.settle();
    assert_eq!(t.ler("html.yaml"), conserto);
    assert_eq!(t.ler("lento.yaml"), LENTO, "a outra suíte fica como estava");
    assert!(t.f.memSuite.text(&t.h.ui).contains("nome: Lento"));
    assert!(t.f.lblEditor.text(&t.h.ui).contains("Lento"));
    assert!(t.f.btnRodarSuite.text(&t.h.ui).contains("Lento"));
    assert!(t.selecionada().contains("Lento"));
    // Importa (limpo) e edita a importada: a gravação vai para ela, não para outra
    t.importar();
    assert!(!t.perguntando());
    let novos: Vec<String> = t
        .arquivos()
        .into_iter()
        .filter(|a| a != "html.yaml" && a != "lento.yaml")
        .collect();
    assert_eq!(novos.len(), 1, "{novos:?}");
    let importada = t.ler(&novos[0]);
    let editada = importada.replacen("status: 2xx", "status: 201", 1);
    t.editar(&editada);
    t.escolher("CONSERTO");
    t.h.ui.click(t.f.btnSujoSalvar.id());
    t.h.settle();
    assert_eq!(t.ler(&novos[0]), editada);
    assert_eq!(t.ler("html.yaml"), conserto);
    assert_eq!(t.ler("lento.yaml"), LENTO);
}

// Matriz: importar, trocar, abrir pasta e Novo com o buffer sujo; Descartar e Cancelar
#[test]
fn matriz_com_buffer_sujo() {
    for acao in ["importar", "trocar", "pasta", "novo"] {
        for decisao in ["descartar", "cancelar", "salvar"] {
            let mut t = tela(&format!("{acao}-{decisao}"));
            t.escolher("Html");
            let sujo = HTML.replace("H1", "H1-SUJO");
            t.editar(&sujo);
            let antes = t.arquivos();
            match acao {
                "importar" => t.importar(),
                "trocar" => t.escolher("Lento"),
                "pasta" => {
                    let p = t.dir.join("outra");
                    t.abrir_pasta(&p)
                }
                _ => {
                    t.h.ui.click(t.f.btnNovaSuite.id());
                    t.h.settle();
                }
            }
            assert!(t.perguntando(), "{acao}: pergunta");
            assert_eq!(
                t.arquivos(),
                antes,
                "{acao}: nada acontece antes da resposta"
            );
            let botao = match decisao {
                "descartar" => t.f.btnSujoDescartar.id(),
                "cancelar" => t.f.btnSujoCancelar.id(),
                _ => t.f.btnSujoSalvar.id(),
            };
            t.h.ui.click(botao);
            t.h.settle();
            assert!(!t.perguntando(), "{acao}/{decisao}");
            let gravado = t.ler("html.yaml");
            match decisao {
                "salvar" => assert_eq!(gravado, sujo, "{acao}/{decisao}"),
                _ => assert_eq!(gravado, HTML, "{acao}/{decisao}"),
            }
            assert_eq!(
                t.ler("lento.yaml"),
                LENTO,
                "{acao}/{decisao}: a outra intacta"
            );
            let seguiu = match acao {
                "importar" | "novo" => t.arquivos().len() == 3,
                "trocar" => t.f.memSuite.text(&t.h.ui).contains("Lento"),
                _ => t.f.memSuite.text(&t.h.ui).contains("nome: X"),
            };
            assert_eq!(
                seguiu,
                decisao != "cancelar",
                "{acao}/{decisao}: a ação segue só sem Cancelar"
            );
            if decisao == "cancelar" {
                assert_eq!(t.f.memSuite.text(&t.h.ui), sujo, "{acao}: o texto fica");
            }
        }
    }
}

// Abrir pasta com um caminho que não é pasta: o projeto e a edição ficam (QA r4 M2)
#[test]
fn pasta_invalida_mantem_o_projeto() {
    let mut t = tela("invalida");
    t.escolher("Lento");
    let sujo = LENTO.replace("L1", "L1-EDITADO");
    t.editar(&sujo);
    let p = t.dir.join("postman.json");
    t.abrir_pasta(&p);
    assert!(!t.perguntando(), "o caminho é recusado antes");
    assert!(t.f.memSuite.text(&t.h.ui).contains("L1-EDITADO"));
    assert!(
        t.h.ui
            .get::<TreeView>(t.f.trvSuites.id())
            .unwrap()
            .nodes()
            .len()
            >= 2
    );
    t.h.ui.click(t.f.btnSalvar.id());
    t.h.settle();
    assert_eq!(
        t.ler("lento.yaml"),
        sujo,
        "o Salvar ainda grava no lugar certo"
    );
}
// #endregion

// #region Teclado
// QA r4 (M4): o Tab insere no editor, mas Esc+Tab e o modo do Ctrl+M levam o foco adiante
#[test]
fn tab_sai_do_editor() {
    use aylis::prelude::{Key, KeyEvent, Modifiers};
    let mut t = tela("tab");
    let raiz = t.h.ui.root_of(t.f.memSuite.id());
    let apertar = |h: &mut aylis::headless::Headless, raiz, e: KeyEvent| {
        h.ui.key_down(raiz, e);
        if let Key::Char(c) = e.key
            && !e.modifiers.ctrl
        {
            h.ui.text_input(raiz, &c.to_string());
        }
        h.ui.key_up(raiz, e);
    };
    let tecla = |key: Key, ctrl: bool| KeyEvent {
        key,
        modifiers: Modifiers {
            ctrl,
            ..Default::default()
        },
        ..Default::default()
    };
    t.h.ui.set_focus(t.f.memSuite.id());
    apertar(&mut t.h, raiz, tecla(Key::Tab, false));
    t.h.settle();
    assert_eq!(
        t.h.ui.focused(raiz),
        Some(t.f.memSuite.id()),
        "Tab sozinho fica (insere tabulação)"
    );
    let depois_do_1o = t.f.memSuite.text(&t.h.ui);
    assert_ne!(depois_do_1o, HTML, "o 1º Tab inseriu");
    apertar(&mut t.h, raiz, tecla(Key::Escape, false));
    apertar(&mut t.h, raiz, tecla(Key::Tab, false));
    t.h.settle();
    assert_ne!(
        t.h.ui.focused(raiz),
        Some(t.f.memSuite.id()),
        "Esc e Tab saem do editor"
    );
    t.h.ui.set_focus(t.f.memSuite.id());
    apertar(&mut t.h, raiz, tecla(Key::Char('m'), true));
    for _ in 0..2 {
        t.h.ui.set_focus(t.f.memSuite.id());
        apertar(&mut t.h, raiz, tecla(Key::Tab, false));
        t.h.settle();
        assert_ne!(
            t.h.ui.focused(raiz),
            Some(t.f.memSuite.id()),
            "com Ctrl+M, o Tab sempre sai"
        );
    }
    assert_eq!(
        t.f.memSuite.text(&t.h.ui),
        depois_do_1o,
        "os Tabs que saíram não inseriram nada"
    );
}
// #endregion

// #region Baixos
// O import que falha não deixa a mensagem do import anterior no rótulo do editor
#[test]
fn import_com_erro_limpa_o_rotulo() {
    let mut t = tela("rotulo");
    t.importar();
    assert!(t.f.lblEditor.text(&t.h.ui).contains("Importado"));
    let ruim = t.dir.join("ruim.json");
    std::fs::write(&ruim, "{\"nada\": 1}").unwrap();
    t.h.ui.fire(
        t.f.dlgImportar.id(),
        "on_select",
        &EventArgs::List(vec![ruim.display().to_string()]),
    );
    t.h.settle();
    let rotulo = t.f.lblEditor.text(&t.h.ui);
    assert!(!rotulo.contains("Importado"), "{rotulo}");
    assert!(rotulo.starts_with('✓'), "{rotulo}");
    // A lista de avisos é do processo (outros testes rodam junto): procura, sem contar a ordem
    let avisos = aura_fetch::compartilhado::avisos::recentes(50);
    assert!(
        avisos.iter().any(|a| a.0 == "Importar" && a.2 == "erro"),
        "{avisos:?}"
    );
}
// #endregion
