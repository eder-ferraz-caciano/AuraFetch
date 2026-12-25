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
        // Cada import é um clique novo (o clique duplo, < 0,7 s, é ignorado)
        self.h.advance(1.0);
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
                    t.h.advance(1.0);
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
    t.h.advance(1.0);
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

// #region QA r5
// Fechar a janela com o editor sujo pergunta; Cancelar mantém, Salvar grava e fecha
#[test]
fn fechar_janela_pergunta() {
    use aura_fetch::generated::FrmPrincipal;
    let mut t = tela("fechar");
    let principal = FrmPrincipal::components(&t.h.ui).unwrap().form.id;
    t.escolher("Html");
    let sujo = HTML.replace("H1", "H1-FECHAR");
    t.editar(&sujo);
    assert!(!t.h.ui.close(principal), "não fecha com mudança não salva");
    t.h.settle();
    assert!(t.perguntando());
    assert!(t.f.lblSujo.text(&t.h.ui).contains("fechar"));
    t.h.ui.click(t.f.btnSujoCancelar.id());
    t.h.settle();
    assert!(t.h.ui.is_open(principal) && t.f.memSuite.text(&t.h.ui) == sujo);
    assert!(!t.h.ui.close(principal));
    t.h.settle();
    t.h.ui.click(t.f.btnSujoSalvar.id());
    t.h.settle();
    t.h.advance(0.1);
    t.h.settle();
    assert_eq!(t.ler("html.yaml"), sujo, "gravou antes de fechar");
    assert!(!t.h.ui.is_open(principal), "e fechou");
}

// O rascunho de recuperação: o app "morre" sujo e a suíte reabre com o texto
#[test]
fn rascunho_de_recuperacao() {
    let sujo = LENTO.replace("L1", "L1-RASCUNHO");
    let dir_antigo;
    {
        let mut t = tela("rascunho");
        t.escolher("Lento");
        t.editar(&sujo);
        dir_antigo = t.dir.clone();
        // Sem salvar nem fechar: o Drop só apaga a pasta no fim, a suíte fica no disco
        std::mem::forget(t);
    }
    let mut app = aura_fetch::app_de_teste().expect("app");
    FrmTestesApi::create(&mut app.ui).expect("tela");
    let mut h = app.headless();
    h.settle();
    let f = FrmTestesApi::components(&h.ui).unwrap();
    h.ui.fire(
        f.dlgPasta.id(),
        "on_select",
        &EventArgs::List(vec![dir_antigo.join("suites").display().to_string()]),
    );
    h.settle();
    let mut t = Tela {
        h,
        f,
        dir: dir_antigo,
    };
    t.escolher("Lento");
    assert_eq!(t.f.memSuite.text(&t.h.ui), sujo, "o rascunho voltou");
    let rotulo = t.f.lblEditor.text(&t.h.ui);
    assert!(
        rotulo.contains("Rascunho recuperado") && rotulo.contains("não salvo"),
        "{rotulo}"
    );
    assert_eq!(t.ler("lento.yaml"), LENTO, "o arquivo não mudou sozinho");
    // Descartar apaga o rascunho: reabrir mostra o arquivo
    t.escolher("Html");
    t.h.ui.click(t.f.btnSujoDescartar.id());
    t.h.settle();
    t.escolher("Lento");
    assert_eq!(t.f.memSuite.text(&t.h.ui), LENTO);
}

// Outro programa mudou o arquivo: Salvar pergunta; o buffer limpo segue o disco sozinho
#[test]
fn mudanca_no_disco() {
    let mut t = tela("disco");
    t.escolher("Lento");
    t.editar(&LENTO.replace("L1", "L1-EDITOR"));
    let de_fora = LENTO.replace("L1", "L1-DE-FORA-DO-APP");
    std::fs::write(t.dir.join("suites/lento.yaml"), &de_fora).unwrap();
    t.h.ui.click(t.f.btnSalvar.id());
    t.h.settle();
    assert!(t.perguntando() && t.f.btnSujoSalvar.text(&t.h.ui) == "Sobrescrever");
    assert_eq!(t.ler("lento.yaml"), de_fora, "não gravou por cima");
    t.h.ui.click(t.f.btnSujoDescartar.id());
    t.h.settle();
    assert_eq!(
        t.f.memSuite.text(&t.h.ui),
        de_fora,
        "Recarregar trouxe o do disco"
    );
    assert!(!t.perguntando());
    // Limpo: a mudança de fora chega pelo timer, sem pergunta; a árvore também
    let de_novo = de_fora.replace("nome: Lento", "nome: Lento Renomeado Fora");
    std::fs::write(t.dir.join("suites/lento.yaml"), &de_novo).unwrap();
    for _ in 0..30 {
        t.h.advance(0.1);
        t.h.settle();
    }
    assert_eq!(t.f.memSuite.text(&t.h.ui), de_novo);
    assert!(
        t.selecionada().contains("Renomeado")
            || t.h
                .ui
                .get::<TreeView>(t.f.trvSuites.id())
                .unwrap()
                .nodes()
                .iter()
                .any(|n| n.text.contains("Renomeado"))
    );
    // Sobrescrever: grava o editor mesmo com o disco diferente
    t.editar(&LENTO);
    std::fs::write(t.dir.join("suites/lento.yaml"), "nome: Outra\ncasos: []\n").unwrap();
    t.h.ui.click(t.f.btnSalvar.id());
    t.h.settle();
    t.h.ui.click(t.f.btnSujoSalvar.id());
    t.h.settle();
    assert_eq!(t.ler("lento.yaml"), LENTO);
}

// "Não salvo" some quando o texto volta a ser igual ao arquivo (até com \r\n)
#[test]
fn nao_salvo_some_ao_voltar() {
    let mut t = tela("volta");
    t.escolher("Lento");
    t.editar(&LENTO.replace("L1", "L9"));
    assert!(t.f.lblEditor.text(&t.h.ui).contains("não salvo"));
    t.editar(&LENTO.replace('\n', "\r\n"));
    assert!(
        !t.f.lblEditor.text(&t.h.ui).contains("não salvo"),
        "{}",
        t.f.lblEditor.text(&t.h.ui)
    );
    assert!(!t.f.btnSalvar.enabled(&t.h.ui));
}
// #endregion

// #region QA r5 (baixos)
// Clique duplo em Suíte e em Importar cria um arquivo só; o próximo clique (depois) cria outro
#[test]
fn clique_duplo_nao_duplica() {
    let mut t = tela("duplo");
    t.h.advance(1.0);
    t.h.ui.click(t.f.btnNovaSuite.id());
    t.h.advance(0.15);
    t.h.ui.click(t.f.btnNovaSuite.id());
    t.h.settle();
    assert_eq!(t.arquivos().len(), 3, "{:?}", t.arquivos());
    t.importar();
    let p = t.dir.join("postman.json");
    t.h.advance(0.15);
    t.h.ui.fire(
        t.f.dlgImportar.id(),
        "on_select",
        &EventArgs::List(vec![p.display().to_string()]),
    );
    t.h.settle();
    assert_eq!(t.arquivos().len(), 4, "{:?}", t.arquivos());
    t.importar();
    assert_eq!(t.arquivos().len(), 5, "o clique de depois vale");
}

// Pasta que não existe: "a pasta não existe"; reabrir não traz o aviso do import antigo
#[test]
fn pasta_inexistente_e_rotulo_ao_reabrir() {
    let mut t = tela("reabrir");
    let nada = t.dir.join("nao-existe");
    t.abrir_pasta(&nada);
    let aviso = aura_fetch::compartilhado::avisos::recentes(50);
    assert!(
        aviso.iter().any(|a| a.1.contains("a pasta não existe")),
        "{aviso:?}"
    );
    t.importar();
    assert!(t.f.lblEditor.text(&t.h.ui).contains("Importado"));
    let pasta = t.dir.join("suites");
    let outra = t.dir.join("outra");
    t.abrir_pasta(&outra);
    t.abrir_pasta(&pasta);
    assert!(
        !t.f.lblEditor.text(&t.h.ui).contains("Importado"),
        "{}",
        t.f.lblEditor.text(&t.h.ui)
    );
}

// Suíte e Importar gravam na pasta da suíte aberta (a subpasta testes-api/), não na raiz
#[test]
fn grava_na_pasta_das_suites() {
    let mut t = tela("subpasta");
    let raiz = t.dir.join("raiz");
    std::fs::create_dir_all(raiz.join("testes-api")).unwrap();
    std::fs::write(raiz.join("testes-api/a.yaml"), HTML).unwrap();
    t.abrir_pasta(&raiz);
    t.h.advance(1.0);
    t.h.ui.click(t.f.btnNovaSuite.id());
    t.h.settle();
    t.importar();
    let mut dentro: Vec<String> = std::fs::read_dir(raiz.join("testes-api"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    dentro.sort();
    assert_eq!(dentro.len(), 3, "{dentro:?}");
    assert!(
        std::fs::read_dir(&raiz)
            .unwrap()
            .flatten()
            .all(|e| e.path().is_dir()),
        "nada na raiz"
    );
}
// #endregion

// #region QA r6
// Simula o app morto com o editor sujo: a tela some sem salvar nem fechar (a pasta fica)
fn morrer_com(nome: &str, suite: &str, texto: &str) -> PathBuf {
    let mut t = tela(nome);
    t.escolher(suite);
    t.editar(texto);
    let dir = t.dir.clone();
    std::mem::forget(t);
    dir
}

// Reabre o app (outra tela, a mesma pasta de dados) na pasta de suítes
fn reabrir(dir: PathBuf) -> Tela {
    let mut app = aura_fetch::app_de_teste().expect("app");
    FrmTestesApi::create(&mut app.ui).expect("tela");
    let mut h = app.headless();
    h.resize(1280.0, 800.0);
    h.settle();
    let f = FrmTestesApi::components(&h.ui).unwrap();
    let mut t = Tela { h, f, dir };
    let pasta = t.dir.join("suites");
    t.abrir_pasta(&pasta);
    t
}

impl Tela {
    // Deixa o timer da pasta (2 s) rodar
    fn esperar_timer(&mut self) {
        for _ in 0..25 {
            self.h.advance(0.1);
            self.h.settle();
        }
    }
    fn barra(&self) -> String {
        self.f.lblSujo.text(&self.h.ui)
    }
    fn nos(&self) -> Vec<String> {
        self.h
            .ui
            .get::<TreeView>(self.f.trvSuites.id())
            .unwrap()
            .nodes()
            .iter()
            .map(|n| n.text.clone())
            .collect()
    }
}

// M1: o disco mudou depois do crash; o rascunho não passa por cima: Comparar, Usar o disco
#[test]
fn rascunho_com_disco_mudado() {
    let rascunho = LENTO.replace("L1", "L1-RASCUNHO");
    let dir = morrer_com("r6-disco", "Lento", &rascunho);
    let externo = LENTO.replace("nome: Lento", "nome: LENTO-EXT");
    std::fs::write(dir.join("suites/lento.yaml"), &externo).unwrap();
    let mut t = reabrir(dir);
    assert_eq!(
        t.f.memSuite.text(&t.h.ui),
        rascunho,
        "o rascunho volta ao editor"
    );
    assert!(
        t.perguntando() && t.barra().contains("mudou no disco depois do rascunho"),
        "{}",
        t.barra()
    );
    assert_eq!(t.f.btnSujoSalvar.text(&t.h.ui), "Manter rascunho");
    // Comparar: diz onde difere e continua perguntando
    t.h.ui.click(t.f.btnSujoCancelar.id());
    t.h.settle();
    assert!(
        t.perguntando() && t.barra().contains("linha 1") && t.barra().contains("LENTO-EXT"),
        "{}",
        t.barra()
    );
    // Salvar não grava por cima enquanto a pergunta está aberta
    t.h.ui.click(t.f.btnSalvar.id());
    t.h.settle();
    assert_eq!(t.ler("lento.yaml"), externo);
    // Usar o disco: o editor fica com o externo, sem rascunho
    t.h.ui.click(t.f.btnSujoDescartar.id());
    t.h.settle();
    assert_eq!(t.f.memSuite.text(&t.h.ui), externo);
    assert!(!t.perguntando());
}

// M1: Manter rascunho; o Salvar grava o rascunho (a escolha foi explícita)
#[test]
fn rascunho_mantido_sobre_disco_mudado() {
    let rascunho = LENTO.replace("L1", "L1-MANTIDO");
    let dir = morrer_com("r6-manter", "Lento", &rascunho);
    std::fs::write(
        dir.join("suites/lento.yaml"),
        LENTO.replace("nome: Lento", "nome: EXT"),
    )
    .unwrap();
    let mut t = reabrir(dir);
    t.h.ui.click(t.f.btnSujoSalvar.id());
    t.h.settle();
    assert!(!t.perguntando());
    assert_eq!(t.f.memSuite.text(&t.h.ui), rascunho);
    t.h.ui.click(t.f.btnSalvar.id());
    t.h.settle();
    assert_eq!(t.ler("lento.yaml"), rascunho);
}

// M2: ao reabrir, abre direto a suíte que tem rascunho (não a 1ª) e avisa
#[test]
fn reabrir_mostra_o_rascunho() {
    let rascunho = LENTO.replace("L1", "L1-ESQUECIDO");
    let dir = morrer_com("r6-reabrir", "Lento", &rascunho);
    let t = reabrir(dir);
    assert_eq!(
        t.f.memSuite.text(&t.h.ui),
        rascunho,
        "abriu Lento (Html é a 1ª)"
    );
    assert!(t.selecionada().contains("Lento"), "{}", t.selecionada());
    let avisos = aura_fetch::compartilhado::avisos::recentes(20);
    assert!(
        avisos
            .iter()
            .any(|(titulo, texto, _, _)| titulo.contains("rascunho") && texto.contains("lento")),
        "{avisos:?}"
    );
    assert!(!t.perguntando(), "o disco não mudou: sem conflito");
}

// M3 e BAIXO: a suíte suja apagada por fora pergunta; Salvar como novo recria e a árvore a mostra
#[test]
fn apagada_por_fora_volta_ao_salvar() {
    let mut t = tela("r6-apagada");
    t.escolher("Lento");
    let editado = LENTO.replace("L1", "L1-EDIT");
    t.editar(&editado);
    std::fs::remove_file(t.dir.join("suites/lento.yaml")).unwrap();
    t.esperar_timer();
    assert!(
        t.perguntando() && t.barra().contains("apagada por fora"),
        "{}",
        t.barra()
    );
    assert_eq!(
        t.f.memSuite.text(&t.h.ui),
        editado,
        "o editor não perde o texto"
    );
    t.h.ui.click(t.f.btnSujoSalvar.id());
    t.h.settle();
    assert_eq!(t.ler("lento.yaml"), editado);
    assert!(t.nos().iter().any(|n| n.contains("Lento")), "{:?}", t.nos());
    assert!(t.f.btnRodarSuite.enabled(&t.h.ui), "Rodar volta");
    // Sem o timer: Salvar logo depois de apagar também pergunta (não recria calado)
    t.editar(&LENTO);
    std::fs::remove_file(t.dir.join("suites/lento.yaml")).unwrap();
    t.h.ui.click(t.f.btnSalvar.id());
    t.h.settle();
    assert!(
        t.perguntando() && t.barra().contains("apagada por fora"),
        "{}",
        t.barra()
    );
    assert!(!t.dir.join("suites/lento.yaml").exists());
}

// BAIXO: renomeada por fora; Seguir o novo nome grava no arquivo novo (não duplica)
#[test]
fn renomeada_por_fora_segue_o_nome() {
    let mut t = tela("r6-renomeada");
    t.escolher("Lento");
    let editado = LENTO.replace("L1", "L1-EDIT");
    t.editar(&editado);
    std::fs::rename(
        t.dir.join("suites/lento.yaml"),
        t.dir.join("suites/lento-novo.yaml"),
    )
    .unwrap();
    t.esperar_timer();
    assert!(
        t.perguntando() && t.barra().contains("\"lento-novo\""),
        "{}",
        t.barra()
    );
    assert_eq!(t.f.btnSujoDescartar.text(&t.h.ui), "Seguir o novo nome");
    t.h.ui.click(t.f.btnSujoDescartar.id());
    t.h.settle();
    t.h.ui.click(t.f.btnSalvar.id());
    t.h.settle();
    assert_eq!(t.arquivos(), vec!["html.yaml", "lento-novo.yaml"]);
    assert_eq!(t.ler("lento-novo.yaml"), editado);
    // Limpo: renomear por fora só avisa e segue
    std::fs::rename(
        t.dir.join("suites/lento-novo.yaml"),
        t.dir.join("suites/lento-3.yaml"),
    )
    .unwrap();
    t.esperar_timer();
    assert!(!t.perguntando());
    assert!(
        aura_fetch::compartilhado::avisos::recentes(20)
            .iter()
            .any(|(titulo, _, _, _)| titulo.contains("renomeada"))
    );
    assert_eq!(t.f.memSuite.text(&t.h.ui), editado);
}
// #endregion

// #region QA r7
impl Tela {
    // O texto da barra cabe no rótulo (sem corte) com a janela de 1280
    fn barra_cabe(&mut self) -> bool {
        let _ = self.h.render_rgba();
        let id = self.f.lblSujo.id();
        let largura = self.h.ui.absolute_rect(id).unwrap().width;
        let estilo = aylis::prelude::TextStyle {
            font: self.h.ui.font_of(id),
            ..Default::default()
        };
        self.h.ui.measure_text(&self.barra(), &estilo).width <= largura
    }
}

// M1: o arquivo sumiu com o app fechado; o rascunho órfão é oferecido e nada some sem resposta
#[test]
fn rascunho_orfao() {
    let rascunho = LENTO.replace("L1", "L1-ORFAO");
    let dir = morrer_com("r7-orfao", "Lento", &rascunho);
    std::fs::remove_file(dir.join("suites/lento.yaml")).unwrap();
    // Depois: não apaga nada e não pergunta de novo nesta pasta
    let mut t = reabrir(dir.clone());
    assert!(
        t.perguntando()
            && t.barra().contains("lento.yaml")
            && t.barra().contains("não existe mais"),
        "{}",
        t.barra()
    );
    assert!(t.barra_cabe(), "barra cortada: {}", t.barra());
    t.h.ui.click(t.f.btnSujoCancelar.id());
    t.h.settle();
    assert!(!t.perguntando());
    std::mem::forget(t);
    // Reabrir pergunta de novo; Recuperar grava lento.yaml com o rascunho e abre
    let mut t = reabrir(dir.clone());
    assert!(t.perguntando());
    t.h.ui.click(t.f.btnSujoSalvar.id());
    t.h.settle();
    assert_eq!(t.ler("lento.yaml"), rascunho);
    assert_eq!(t.f.memSuite.text(&t.h.ui), rascunho);
    assert!(t.nos().iter().any(|n| n.contains("Lento")));
    std::mem::forget(t);
    // Recuperado, não é mais órfão
    let t = reabrir(dir);
    assert!(!t.perguntando(), "{}", t.barra());
}

// M1: Descartar o órfão é escolha do usuário; depois a pasta abre sem pergunta
#[test]
fn rascunho_orfao_descartado() {
    let dir = morrer_com("r7-orfao-d", "Lento", &LENTO.replace("L1", "L1-X"));
    std::fs::remove_file(dir.join("suites/lento.yaml")).unwrap();
    let mut t = reabrir(dir.clone());
    t.h.ui.click(t.f.btnSujoDescartar.id());
    t.h.settle();
    assert!(!t.perguntando());
    assert_eq!(t.arquivos(), vec!["html.yaml"]);
    std::mem::forget(t);
    let t = reabrir(dir);
    assert!(!t.perguntando());
}

// BAIXOs: barra do rascunho cabe, Comparar some depois de usado, Salvar desabilitado e avisando;
// o Rodar usa o nome do rascunho
#[test]
fn barra_do_rascunho() {
    let rascunho = LENTO.replace("nome: Lento", "nome: RASC-7");
    let dir = morrer_com("r7-barra", "Lento", &rascunho);
    std::fs::write(
        dir.join("suites/lento.yaml"),
        LENTO.replace("nome: Lento", "nome: EXT-7"),
    )
    .unwrap();
    let mut t = reabrir(dir);
    assert!(t.barra_cabe(), "barra cortada: {}", t.barra());
    assert!(!t.f.btnSalvar.enabled(&t.h.ui), "Salvar espera a resposta");
    t.h.ui.click(t.f.btnSujoCancelar.id());
    t.h.settle();
    assert!(t.barra_cabe(), "comparação cortada: {}", t.barra());
    assert!(
        !t.f.btnSujoCancelar.visible(&t.h.ui),
        "Comparar some depois de usado"
    );
    // Salvar com a barra aberta avisa
    t.h.ui
        .fire(t.f.btnSalvar.id(), "on_click", &EventArgs::None);
    t.h.settle();
    assert!(
        aura_fetch::compartilhado::avisos::recentes(5)
            .iter()
            .any(|(titulo, _, _, _)| titulo.contains("barra acima"))
    );
    t.h.ui.click(t.f.btnSujoSalvar.id());
    t.h.settle();
    assert!(t.f.btnSalvar.enabled(&t.h.ui) && t.f.btnSujoCancelar.visible(&t.h.ui));
    let rotulo = t.f.btnRodarSuite.text(&t.h.ui);
    assert!(rotulo.contains("RASC"), "{rotulo}");
}

// BAIXO: a mensagem de campo desconhecido não é cortada no rótulo (e a inteira fica na dica)
#[test]
fn campo_desconhecido_inteiro() {
    let mut t = tela("r7-campo");
    t.escolher("Lento");
    t.editar(&LENTO.replace("    pedido:", "    pediddo_com_nome_comprido_demais:"));
    let rotulo = t.f.lblEditor.text(&t.h.ui);
    assert!(
        rotulo.contains("campo desconhecido") && !rotulo.contains("caracteres)"),
        "{rotulo}"
    );
}

// BAIXO: só espaços no fim já marcam o editor como sujo (a mudança não se perde)
#[test]
fn espacos_marcam_sujo() {
    let mut t = tela("r7-espacos");
    t.escolher("Lento");
    t.editar(&format!("{LENTO}    "));
    assert!(t.f.btnSalvar.enabled(&t.h.ui));
    assert!(t.f.lblEditor.text(&t.h.ui).contains("não salvo"));
}

// BAIXO: o toast do renomear e a barra nomeiam a suíte do mesmo jeito
#[test]
fn renomear_mesmo_nome() {
    let mut t = tela("r7-nome");
    t.escolher("Lento");
    std::fs::rename(
        t.dir.join("suites/lento.yaml"),
        t.dir.join("suites/lento-ren.yaml"),
    )
    .unwrap();
    t.esperar_timer();
    let aviso = aura_fetch::compartilhado::avisos::recentes(10)
        .into_iter()
        .find(|(titulo, _, _, _)| titulo.contains("renomeada"))
        .unwrap()
        .1;
    assert!(aviso.contains("\"lento-ren\""), "{aviso}");
    t.editar(&LENTO.replace("L1", "L1-E"));
    std::fs::rename(
        t.dir.join("suites/lento-ren.yaml"),
        t.dir.join("suites/lento-ren2.yaml"),
    )
    .unwrap();
    t.esperar_timer();
    assert!(
        t.barra().contains("\"lento-ren\"") && t.barra().contains("\"lento-ren2\""),
        "{}",
        t.barra()
    );
}
// #endregion

// #region QA r8
// B1: recuperado e salvo, o aviso do rascunho não volta na próxima edição
#[test]
fn aviso_do_rascunho_some_ao_salvar() {
    let rascunho = LENTO.replace("L1", "L1-R8");
    let dir = morrer_com("r8-aviso", "Lento", &rascunho);
    let mut t = reabrir(dir);
    assert!(t.f.lblEditor.hint(&t.h.ui).contains("Rascunho recuperado"));
    t.h.ui.click(t.f.btnSalvar.id());
    t.h.settle();
    t.editar(&rascunho.replace("L1-R8", "L1-R8b"));
    assert!(
        !t.f.lblEditor.hint(&t.h.ui).contains("Rascunho recuperado"),
        "{}",
        t.f.lblEditor.hint(&t.h.ui)
    );
}

// B2: com a barra "mudou no disco" aberta, o Salvar fica desabilitado
#[test]
fn salvar_desabilitado_no_conflito() {
    let mut t = tela("r8-conflito");
    t.escolher("Lento");
    t.editar(&LENTO.replace("L1", "L1-ED"));
    std::fs::write(
        t.dir.join("suites/lento.yaml"),
        LENTO.replace("L1", "L1-FORA"),
    )
    .unwrap();
    t.esperar_timer();
    assert!(t.perguntando() && t.barra().contains("mudou no disco"));
    assert!(!t.f.btnSalvar.enabled(&t.h.ui));
    t.h.ui.click(t.f.btnSujoCancelar.id());
    t.h.settle();
    assert!(t.f.btnSalvar.enabled(&t.h.ui), "volta depois da resposta");
}

// B3: com espaço, o rótulo do editor e o botão Rodar mostram o nome inteiro; a dica sempre tem
#[test]
fn rotulos_usam_a_largura() {
    let mut t = tela("r8-rotulos");
    let nome = "Suíte com um nome bem comprido";
    t.escolher("Lento");
    t.editar(&LENTO.replace("nome: Lento", &format!("nome: {nome}")));
    t.h.ui.click(t.f.btnSalvar.id());
    t.h.settle();
    let _ = t.h.render_rgba();
    let rotulo = t.f.lblEditor.text(&t.h.ui);
    assert!(rotulo.contains(nome) && !rotulo.contains('…'), "{rotulo}");
    assert!(t.f.btnRodarSuite.hint(&t.h.ui).contains(nome));
    // QA r9: o botão Rodar cresce com o nome (antes, 170 px fixos cortavam nomes curtos)
    let botao = t.f.btnRodarSuite.text(&t.h.ui);
    assert_eq!(botao, format!("Rodar \"{nome}\""));
    // Estreita: corta com "…" e sem passar da largura
    t.h.resize(760.0, 640.0);
    t.h.settle();
    let _ = t.h.render_rgba();
    let id = t.f.lblEditor.id();
    let largura = t.h.ui.absolute_rect(id).unwrap().width;
    let estilo = aylis::prelude::TextStyle {
        font: t.h.ui.font_of(id),
        ..Default::default()
    };
    assert!(
        t.h.ui
            .measure_text(&t.f.lblEditor.text(&t.h.ui), &estilo)
            .width
            <= largura
    );
}

// B4: na barra, o Tab vai da esquerda para a direita
#[test]
fn tab_da_barra_em_ordem() {
    let mut t = tela("r8-tab");
    t.escolher("Lento");
    t.editar(&LENTO.replace("L1", "L1-T"));
    t.escolher("Html");
    assert!(t.perguntando());
    let _ = t.h.render_rgba();
    let botoes = [
        t.f.btnSujoSalvar.id(),
        t.f.btnSujoDescartar.id(),
        t.f.btnSujoCancelar.id(),
    ];
    let raiz = t.h.ui.root_of(t.f.form.id());
    let ordem: Vec<_> =
        t.h.ui
            .tab_order(raiz)
            .into_iter()
            .filter(|id| botoes.contains(id))
            .collect();
    assert_eq!(ordem, botoes, "ordem do Tab");
    let xs: Vec<f32> = botoes
        .iter()
        .map(|&b| t.h.ui.absolute_rect(b).unwrap().x)
        .collect();
    assert!(
        xs[0] < xs[1] && xs[1] < xs[2],
        "na tela, da esquerda para a direita: {xs:?}"
    );
}
// #endregion
