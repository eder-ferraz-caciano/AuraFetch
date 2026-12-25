//! A tela do Banco pelos botões, com o campo "QA: caminho" no lugar dos diálogos nativos:
//! cada formato exportado é gerado e conferido (PNG decodifica, SVG é XML/SVG válido, PDF
//! abre, xlsx tem as colunas do dicionário, JSON e .sql voltam iguais); o desfazer/refazer;
//! os campos da conexão por tipo de banco e a porta validada.

use aura_fetch::generated::*;
use aura_fetch::modulos::banco::diagrama_er::DiagramaEr;
use aura_fetch::modulos::banco::modelo::Diagrama;
use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use aylis::prelude::{EventArgs, Key, KeyEvent, Modifiers};

// #region Auxiliares
// O app sem janela na tela do Banco (Ctrl+0)
fn abrir() -> Headless {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1440.0, 900.0);
    h.settle();
    h.press_with(KeyEvent { key: Key::Char('0'), modifiers: Modifiers { ctrl: true, ..Default::default() }, ..Default::default() });
    h.settle();
    h.advance(0.3);
    let _ = h.render_rgba();
    h.settle();
    h
}

// O diagrama mostrado
fn diagrama(h: &Headless) -> Diagrama {
    let canvas = h.ui.find("dgrDiagrama").expect("o DiagramaEr foi criado");
    h.ui.get::<DiagramaEr>(canvas).expect("DiagramaEr").diagrama().clone()
}

// Uma pasta nova e vazia para os arquivos do teste
fn pasta(nome: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("aurafetch-banco-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).expect("pasta");
    p
}

// Clica no botão com o caminho no campo de QA
fn com_caminho(h: &mut Headless, f: &FrmBancoComponents, botao: aylis::prelude::ComponentId, caminho: &std::path::Path) {
    f.edtQaCaminho.set_text(&mut h.ui, caminho.to_string_lossy().into_owned());
    assert!(h.ui.click(botao));
    h.settle();
}

// Ctrl (+Shift) e uma letra, com o foco no diagrama
fn ctrl(h: &mut Headless, letra: char, shift: bool) {
    let canvas = h.ui.find("dgrDiagrama").expect("canvas");
    h.ui.set_focus(canvas);
    h.press_with(KeyEvent { key: Key::Char(letra), modifiers: Modifiers { ctrl: true, shift, ..Default::default() }, ..Default::default() });
    h.settle();
}

// Desenha o diagrama do teste: duas tabelas ligadas, uma com espaço e acento no nome
fn desenhar(h: &mut Headless, f: &FrmBancoComponents) {
    assert!(h.ui.click(f.btnNovo.id()));
    h.settle();
    f.edtNomeTabela.set_text(&mut h.ui, "lotes");
    f.memColunas.set_text(&mut h.ui, "id serial pk\nnome varchar(80) # O nome\nsituacao text default 'em aberto'");
    assert!(h.ui.click(f.btnAplicar.id()));
    h.settle();
    assert!(h.ui.click(f.btnNovaTabela.id()));
    h.settle();
    f.edtNomeTabela.set_text(&mut h.ui, "\"Animal Ção\"");
    f.memColunas.set_text(&mut h.ui, "id serial pk\nlote_id integer null -> lotes.id\nsit tipo_animal");
    assert!(h.ui.click(f.btnAplicar.id()));
    h.settle();
    assert_eq!(diagrama(h).tabelas.len(), 2, "{}", f.lblStatus.text(&h.ui));
}

// O texto de um arquivo de dentro do xlsx (um zip), pelo `unzip` do sistema
fn dentro_do_xlsx(xlsx: &std::path::Path, arquivo: &str) -> Option<String> {
    let saida = std::process::Command::new("unzip").arg("-p").arg(xlsx).arg(arquivo).output().ok()?;
    saida.status.success().then(|| String::from_utf8_lossy(&saida.stdout).into_owned())
}
// #endregion

// #region Testes
#[test]
fn exporta_cada_formato_pelo_campo_de_qa_e_confere_o_arquivo() {
    let mut h = abrir();
    let f = FrmBanco::components(&h.ui).expect("tela");
    assert!(!f.edtQaCaminho.visible(&h.ui), "o campo de QA fica escondido fora do modo QA");
    f.edtQaCaminho.set_visible(&mut h.ui, true);
    desenhar(&mut h, &f);
    let p = pasta("exportar");

    // PNG: decodifica e tem tamanho
    com_caminho(&mut h, &f, f.btnPng.id(), &p.join("d.png"));
    let png = std::fs::read(p.join("d.png")).expect(&f.lblStatus.text(&h.ui));
    let imagem = resvg::tiny_skia::Pixmap::decode_png(&png).expect("o PNG decodifica");
    assert!(imagem.width() > 100 && imagem.height() > 50);

    // SVG: XML e SVG válidos, com os nomes escapados
    com_caminho(&mut h, &f, f.btnSvg.id(), &p.join("d.svg"));
    let svg = std::fs::read_to_string(p.join("d.svg")).expect("svg");
    resvg::usvg::Tree::from_str(&svg, &resvg::usvg::Options::default()).expect("o SVG é XML/SVG válido");
    assert!(svg.contains("Animal Ção") && svg.contains("lotes"));

    // PDF: cabeçalho, fim e o pdfinfo (se houver) abre
    com_caminho(&mut h, &f, f.btnPdf.id(), &p.join("d.pdf"));
    let pdf = std::fs::read(p.join("d.pdf")).expect("pdf");
    assert!(pdf.starts_with(b"%PDF-") && pdf.windows(5).any(|w| w == b"%%EOF"));
    if let Ok(info) = std::process::Command::new("pdfinfo").arg(p.join("d.pdf")).output() {
        let texto = String::from_utf8_lossy(&info.stdout);
        assert!(info.status.success() && texto.contains("Pages:"), "pdfinfo: {texto}");
    }

    // Excel: um zip com as abas e as colunas do dicionário
    com_caminho(&mut h, &f, f.btnExcel.id(), &p.join("d.xlsx"));
    let xlsx = std::fs::read(p.join("d.xlsx")).expect("xlsx");
    assert!(xlsx.starts_with(b"PK"), "o xlsx é um zip");
    if let Some(textos) = dentro_do_xlsx(&p.join("d.xlsx"), "xl/sharedStrings.xml") {
        for coluna in ["Schema", "Tabela", "Campo", "Tipo", "Nulo", "PK", "FK", "Referência", "Padrão", "Comentário", "Animal Ção", "tipo_animal"] {
            assert!(textos.contains(coluna), "falta \"{coluna}\" no dicionário");
        }
        let livro = dentro_do_xlsx(&p.join("d.xlsx"), "xl/workbook.xml").expect("workbook");
        assert!(livro.matches("<sheet ").count() >= 2, "as abas do dicionário: {livro}");
    }

    // DDL PostgreSQL: aspas certas e o tipo com _ intacto
    f.cmbDialeto.set_item_index(&mut h.ui, 0);
    com_caminho(&mut h, &f, f.btnDdl.id(), &p.join("d.sql"));
    let sql = std::fs::read_to_string(p.join("d.sql")).expect("ddl");
    assert!(sql.contains("CREATE TABLE \"Animal Ção\""), "{sql}");
    assert!(sql.contains("sit tipo_animal") && sql.contains("DEFAULT 'em aberto'"), "{sql}");
    assert!(sql.contains("REFERENCES lotes (id)"), "{sql}");

    // JSON: salvar e abrir dá o mesmo diagrama
    let antes = diagrama(&h);
    com_caminho(&mut h, &f, f.btnSalvar.id(), &p.join("d.aurabanco.json"));
    assert!(h.ui.click(f.btnNovo.id()));
    h.settle();
    com_caminho(&mut h, &f, f.btnAbrir.id(), &p.join("d.aurabanco.json"));
    let aberto = diagrama(&h);
    assert_eq!(aberto.tabelas, antes.tabelas, "o JSON volta igual");
    assert_eq!(aberto.ligacoes, antes.ligacoes);

    // Importar o .sql gerado: as mesmas tabelas, campos e a FK
    com_caminho(&mut h, &f, f.btnImportarSql.id(), &p.join("d.sql"));
    let importado = diagrama(&h);
    let nomes: Vec<&str> = importado.tabelas.iter().map(|t| t.nome.as_str()).collect();
    assert!(nomes.contains(&"lotes") && nomes.contains(&"Animal Ção"), "{nomes:?} — {}", f.lblStatus.text(&h.ui));
    assert_eq!(importado.ligacoes.len(), 1);
    let animal = importado.tabelas.iter().find(|t| t.nome == "Animal Ção").unwrap();
    assert_eq!(animal.coluna("sit").unwrap().tipo, "tipo_animal");

    // Caminho ruim: erro no status, nada quebra
    com_caminho(&mut h, &f, f.btnAbrir.id(), &p.join("nao-existe.json"));
    assert!(f.lblStatus.text(&h.ui).contains("Não abri"));
    assert_eq!(diagrama(&h).tabelas.len(), importado.tabelas.len(), "o erro não apagou o diagrama");
    let _ = std::fs::remove_dir_all(&p);
}

#[test]
fn desfazer_e_refazer_novo_e_excluir() {
    let mut h = abrir();
    let f = FrmBanco::components(&h.ui).expect("tela");
    desenhar(&mut h, &f);
    let desenhado = diagrama(&h);

    // Excluir a tabela aberta e desfazer
    assert!(h.ui.click(f.btnExcluirTabela.id()));
    h.settle();
    assert_eq!(diagrama(&h).tabelas.len(), 1);
    ctrl(&mut h, 'z', false);
    assert_eq!(diagrama(&h).tabelas, desenhado.tabelas, "Ctrl+Z trouxe a tabela de volta");
    assert_eq!(diagrama(&h).ligacoes, desenhado.ligacoes);
    ctrl(&mut h, 'z', true);
    assert_eq!(diagrama(&h).tabelas.len(), 1, "Ctrl+Shift+Z refez a exclusão");
    ctrl(&mut h, 'z', false);

    // Novo apaga tudo; Ctrl+Z volta ao diagrama de antes
    assert!(h.ui.click(f.btnNovo.id()));
    h.settle();
    assert!(diagrama(&h).tabelas.is_empty());
    assert!(f.lblStatus.text(&h.ui).contains("Ctrl+Z"));
    assert!(h.ui.click(f.btnOrganizar.id()));
    h.settle();
    ctrl(&mut h, 'z', false);
    assert_eq!(diagrama(&h).tabelas, desenhado.tabelas, "Ctrl+Z desfez o Novo");
    assert!(f.lstTabelas.items(&h.ui).len() == 2, "a lista acompanhou");

    // Os botões fazem o mesmo, e se habilitam conforme o histórico
    assert!(f.btnRefazer.enabled(&h.ui));
    assert!(h.ui.click(f.btnRefazer.id()));
    h.settle();
    assert!(diagrama(&h).tabelas.len() < 2, "Refazer refez a organização/Novo");
    assert!(h.ui.click(f.btnDesfazer.id()));
    h.settle();
    assert_eq!(diagrama(&h).tabelas.len(), 2);

    // Dentro do editor de texto, o Ctrl+Z é do texto (não mexe no diagrama)
    f.memColunas.set_focus(&mut h.ui);
    h.press_with(KeyEvent { key: Key::Char('z'), modifiers: Modifiers { ctrl: true, ..Default::default() }, ..Default::default() });
    h.settle();
    assert_eq!(diagrama(&h).tabelas.len(), 2);
}

#[test]
fn campos_da_conexao_dependem_do_tipo_e_a_porta_e_validada() {
    let mut h = abrir();
    let f = FrmBanco::components(&h.ui).expect("tela");
    let trocar = |h: &mut Headless, indice: i64| {
        f.cmbTipo.set_item_index(&mut h.ui, indice);
        h.ui.fire(f.cmbTipo.id(), "on_change", &EventArgs::Text(String::new()));
        h.settle();
    };
    assert_eq!(f.edtPorta.text(&h.ui), "5432", "a porta padrão aparece");
    f.edtBanco.set_text(&mut h.ui, "manejo");

    // SQLite: o campo vira o arquivo, sem host/porta/usuário; voltar devolve o nome do banco
    trocar(&mut h, 3);
    assert_eq!(f.edtBanco.text(&h.ui), "", "o nome do banco não vira caminho");
    assert!(!f.edtUsuario.visible(&h.ui) && !f.pnlServidor.visible(&h.ui));
    f.edtBanco.set_text(&mut h.ui, "/tmp/x.db");
    trocar(&mut h, 0);
    assert_eq!(f.edtBanco.text(&h.ui), "manejo");
    assert_eq!(f.edtPorta.text(&h.ui), "5432");
    trocar(&mut h, 1);
    assert_eq!(f.edtPorta.text(&h.ui), "3306", "a porta padrão acompanha o tipo");
    trocar(&mut h, 3);
    assert_eq!(f.edtBanco.text(&h.ui), "/tmp/x.db", "o caminho do SQLite volta");

    // Porta inválida: avisa no campo, sem tentar conectar
    trocar(&mut h, 0);
    f.edtHost.set_text(&mut h.ui, "127.0.0.1");
    f.edtUsuario.set_text(&mut h.ui, "alguem");
    for porta in ["abc", "99999"] {
        f.edtPorta.set_text(&mut h.ui, porta);
        assert!(h.ui.click(f.btnLer.id()));
        h.settle();
        let aviso = f.lblConexao.text(&h.ui);
        assert!(aviso.contains("1 a 65535"), "{porta}: {aviso}");
        assert!(f.btnLer.enabled(&h.ui), "não começou a ler");
    }
}
// #endregion
