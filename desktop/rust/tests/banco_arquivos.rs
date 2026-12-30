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
    h.press_with(KeyEvent {
        key: Key::Char('0'),
        modifiers: Modifiers {
            ctrl: true,
            ..Default::default()
        },
        ..Default::default()
    });
    h.settle();
    h.advance(0.3);
    let _ = h.render_rgba();
    h.settle();
    h
}

// O diagrama mostrado
fn diagrama(h: &Headless) -> Diagrama {
    let canvas = h.ui.find("dgrDiagrama").expect("o DiagramaEr foi criado");
    h.ui.get::<DiagramaEr>(canvas)
        .expect("DiagramaEr")
        .diagrama()
        .clone()
}

// Uma pasta nova e vazia para os arquivos do teste
fn pasta(nome: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("aurafetch-banco-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).expect("pasta");
    p
}

// Clica no botão com o caminho no campo de QA
fn com_caminho(
    h: &mut Headless,
    f: &FrmBancoComponents,
    botao: aylis::prelude::ComponentId,
    caminho: &std::path::Path,
) {
    f.edtQaCaminho
        .set_text(&mut h.ui, caminho.to_string_lossy().into_owned());
    assert!(h.ui.click(botao));
    h.settle();
    // As exportações pesadas rodam em segundo plano: espera o status final
    for _ in 0..500 {
        if !f.lblStatus.text(&h.ui).starts_with('⏳') {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.settle();
    }
}

// Ctrl (+Shift) e uma letra, com o foco no diagrama
fn ctrl(h: &mut Headless, letra: char, shift: bool) {
    let canvas = h.ui.find("dgrDiagrama").expect("canvas");
    h.ui.set_focus(canvas);
    h.press_with(KeyEvent {
        key: Key::Char(letra),
        modifiers: Modifiers {
            ctrl: true,
            shift,
            ..Default::default()
        },
        ..Default::default()
    });
    h.settle();
}

// Clica e, se a barra de confirmação aparecer, confirma
fn clicar_confirmando(
    h: &mut Headless,
    f: &FrmBancoComponents,
    botao: aylis::prelude::ComponentId,
) {
    assert!(h.ui.click(botao));
    h.settle();
    if f.pnlConfirma.visible(&h.ui) {
        assert!(h.ui.click(f.btnConfirmaSim.id()));
        h.settle();
    }
}

// Desenha o diagrama do teste: duas tabelas ligadas, uma com espaço e acento no nome
fn desenhar(h: &mut Headless, f: &FrmBancoComponents) {
    assert!(h.ui.click(f.btnNovo.id()));
    h.settle();
    f.edtNomeTabela.set_text(&mut h.ui, "lotes");
    f.memColunas.set_text(
        &mut h.ui,
        "id serial pk\nnome varchar(80) # O nome\nsituacao text default 'em aberto'",
    );
    assert!(h.ui.click(f.btnAplicar.id()));
    h.settle();
    assert!(h.ui.click(f.btnNovaTabela.id()));
    h.settle();
    f.edtNomeTabela.set_text(&mut h.ui, "\"Animal Ção\"");
    f.memColunas.set_text(
        &mut h.ui,
        "id serial pk\nlote_id integer null -> lotes.id\nsit public.tipo_animal",
    );
    assert!(h.ui.click(f.btnAplicar.id()));
    h.settle();
    assert_eq!(diagrama(h).tabelas.len(), 2, "{}", f.lblStatus.text(&h.ui));
}

// O texto de um arquivo de dentro do xlsx (um zip), pelo `unzip` do sistema
fn dentro_do_xlsx(xlsx: &std::path::Path, arquivo: &str) -> Option<String> {
    let saida = std::process::Command::new("unzip")
        .arg("-p")
        .arg(xlsx)
        .arg(arquivo)
        .output()
        .ok()?;
    saida
        .status
        .success()
        .then(|| String::from_utf8_lossy(&saida.stdout).into_owned())
}
// #endregion

// #region Testes
#[test]
fn exporta_cada_formato_pelo_campo_de_qa_e_confere_o_arquivo() {
    let mut h = abrir();
    let f = FrmBanco::components(&h.ui).expect("tela");
    assert!(
        !f.edtQaCaminho.visible(&h.ui),
        "o campo de QA fica escondido fora do modo QA"
    );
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
    resvg::usvg::Tree::from_str(&svg, &resvg::usvg::Options::default())
        .expect("o SVG é XML/SVG válido");
    assert!(svg.contains("Animal Ção") && svg.contains("lotes"));

    // PDF: cabeçalho, fim e o pdfinfo (se houver) abre
    com_caminho(&mut h, &f, f.btnPdf.id(), &p.join("d.pdf"));
    let pdf = std::fs::read(p.join("d.pdf")).expect("pdf");
    assert!(pdf.starts_with(b"%PDF-") && pdf.windows(5).any(|w| w == b"%%EOF"));
    if let Ok(info) = std::process::Command::new("pdfinfo")
        .arg(p.join("d.pdf"))
        .output()
    {
        let texto = String::from_utf8_lossy(&info.stdout);
        assert!(
            info.status.success() && texto.contains("Pages:"),
            "pdfinfo: {texto}"
        );
    }

    // Excel: um zip com as abas e as colunas do dicionário
    com_caminho(&mut h, &f, f.btnExcel.id(), &p.join("d.xlsx"));
    let xlsx = std::fs::read(p.join("d.xlsx")).expect("xlsx");
    assert!(xlsx.starts_with(b"PK"), "o xlsx é um zip");
    if let Some(textos) = dentro_do_xlsx(&p.join("d.xlsx"), "xl/sharedStrings.xml") {
        for coluna in [
            "Schema",
            "Tabela",
            "Campo",
            "Tipo",
            "Nulo",
            "PK",
            "FK",
            "Referência",
            "Padrão",
            "Comentário",
            "Animal Ção",
            "tipo_animal",
        ] {
            assert!(textos.contains(coluna), "falta \"{coluna}\" no dicionário");
        }
        let livro = dentro_do_xlsx(&p.join("d.xlsx"), "xl/workbook.xml").expect("workbook");
        assert!(
            livro.matches("<sheet ").count() >= 2,
            "as abas do dicionário: {livro}"
        );
    }

    // DDL PostgreSQL: aspas certas e o tipo com _ intacto
    f.cmbDialeto.set_item_index(&mut h.ui, 0);
    com_caminho(&mut h, &f, f.btnDdl.id(), &p.join("d.sql"));
    let sql = std::fs::read_to_string(p.join("d.sql")).expect("ddl");
    assert!(sql.contains("CREATE TABLE \"Animal Ção\""), "{sql}");
    assert!(
        sql.contains("sit public.tipo_animal") && sql.contains("DEFAULT 'em aberto'"),
        "{sql}"
    );
    assert!(sql.contains("REFERENCES lotes (id)"), "{sql}");
    // Sem perda, o status diz "Salvo"; com objeto de fora, diz quantos avisos o topo tem
    let status = f.lblStatus.text(&h.ui);
    let n = aura_fetch::modulos::banco::ddl::avisos(&sql);
    if n == 0 {
        assert!(status.starts_with("✓ Salvo"), "{status}");
    } else {
        assert!(
            status.starts_with("⚠ Salvo") && status.contains(&format!("{n} aviso(s)")),
            "{status}"
        );
    }
    f.cmbDialeto.set_item_index(&mut h.ui, 1);
    com_caminho(&mut h, &f, f.btnDdl.id(), &p.join("d-my.sql"));
    let my = std::fs::read_to_string(p.join("d-my.sql")).expect("ddl mysql");
    let n = aura_fetch::modulos::banco::ddl::avisos(&my);
    assert!(n > 0, "o enum de schema vira ENUM com aviso: {my}");
    let status = f.lblStatus.text(&h.ui);
    assert!(
        status.starts_with("⚠ Salvo") && status.contains(&format!("{n} aviso(s)")),
        "{status}"
    );
    f.cmbDialeto.set_item_index(&mut h.ui, 0);

    // JSON: salvar e abrir dá o mesmo diagrama
    let antes = diagrama(&h);
    com_caminho(&mut h, &f, f.btnSalvar.id(), &p.join("d.aurabanco.json"));
    clicar_confirmando(&mut h, &f, f.btnNovo.id());
    com_caminho(&mut h, &f, f.btnAbrir.id(), &p.join("d.aurabanco.json"));
    let aberto = diagrama(&h);
    assert_eq!(aberto.tabelas, antes.tabelas, "o JSON volta igual");
    assert_eq!(aberto.ligacoes, antes.ligacoes);

    // Importar o .sql gerado: as mesmas tabelas, campos e a FK
    com_caminho(&mut h, &f, f.btnImportarSql.id(), &p.join("d.sql"));
    let importado = diagrama(&h);
    let nomes: Vec<&str> = importado.tabelas.iter().map(|t| t.nome.as_str()).collect();
    assert!(
        nomes.contains(&"lotes") && nomes.contains(&"Animal Ção"),
        "{nomes:?} — {}",
        f.lblStatus.text(&h.ui)
    );
    assert_eq!(importado.ligacoes.len(), 1);
    let animal = importado
        .tabelas
        .iter()
        .find(|t| t.nome == "Animal Ção")
        .unwrap();
    assert_eq!(animal.coluna("sit").unwrap().tipo, "public.tipo_animal");

    // Caminho ruim: erro no status, nada quebra
    com_caminho(&mut h, &f, f.btnAbrir.id(), &p.join("nao-existe.json"));
    assert!(f.lblStatus.text(&h.ui).contains("Não abri"));
    assert_eq!(
        diagrama(&h).tabelas.len(),
        importado.tabelas.len(),
        "o erro não apagou o diagrama"
    );
    let _ = std::fs::remove_dir_all(&p);
}

#[test]
fn desfazer_e_refazer_novo_e_excluir() {
    let mut h = abrir();
    let f = FrmBanco::components(&h.ui).expect("tela");
    desenhar(&mut h, &f);
    let desenhado = diagrama(&h);

    // Excluir pede confirmação: Cancelar e Esc não apagam
    assert!(h.ui.click(f.btnExcluirTabela.id()));
    h.settle();
    assert!(f.pnlConfirma.visible(&h.ui) && f.lblConfirma.text(&h.ui).contains("Excluir a tabela"));
    assert!(h.ui.click(f.btnConfirmaNao.id()));
    h.settle();
    assert!(!f.pnlConfirma.visible(&h.ui));
    assert_eq!(diagrama(&h).tabelas.len(), 2, "Cancelar não exclui");
    assert!(h.ui.click(f.btnExcluirTabela.id()));
    h.settle();
    f.btnConfirmaNao.set_focus(&mut h.ui);
    h.press_with(KeyEvent {
        key: Key::Escape,
        ..Default::default()
    });
    h.settle();
    assert!(
        !f.pnlConfirma.visible(&h.ui) && diagrama(&h).tabelas.len() == 2,
        "Esc não exclui"
    );

    // Excluir confirmado e desfazer
    clicar_confirmando(&mut h, &f, f.btnExcluirTabela.id());
    assert_eq!(diagrama(&h).tabelas.len(), 1);
    ctrl(&mut h, 'z', false);
    assert_eq!(
        diagrama(&h).tabelas,
        desenhado.tabelas,
        "Ctrl+Z trouxe a tabela de volta"
    );
    assert_eq!(diagrama(&h).ligacoes, desenhado.ligacoes);
    ctrl(&mut h, 'z', true);
    assert_eq!(
        diagrama(&h).tabelas.len(),
        1,
        "Ctrl+Shift+Z refez a exclusão"
    );
    ctrl(&mut h, 'z', false);

    // Novo pergunta (com tabelas na tela); confirmado apaga tudo; Ctrl+Z volta
    assert!(h.ui.click(f.btnNovo.id()));
    h.settle();
    assert!(f.pnlConfirma.visible(&h.ui) && f.lblConfirma.text(&h.ui).contains("2 tabela(s)"));
    assert_eq!(diagrama(&h).tabelas.len(), 2, "ainda não apagou");
    assert!(h.ui.click(f.btnConfirmaSim.id()));
    h.settle();
    assert!(diagrama(&h).tabelas.is_empty());
    assert!(
        f.lblStatus.text(&h.ui).contains("Ctrl+Z"),
        "{}",
        f.lblStatus.text(&h.ui)
    );
    assert!(h.ui.click(f.btnOrganizar.id()));
    h.settle();
    // O desenho está atrás do estado vazio: o Ctrl+Z vale com o foco em qualquer botão
    assert!(f.estVazio.visible(&h.ui));
    f.btnNovo.set_focus(&mut h.ui);
    h.press_with(KeyEvent {
        key: Key::Char('z'),
        modifiers: Modifiers {
            ctrl: true,
            ..Default::default()
        },
        ..Default::default()
    });
    h.settle();
    assert_eq!(
        diagrama(&h).tabelas,
        desenhado.tabelas,
        "Ctrl+Z desfez o Novo"
    );
    assert!(!f.estVazio.visible(&h.ui), "o desenho volta");
    assert!(f.lstTabelas.items(&h.ui).len() == 2, "a lista acompanhou");

    // Os botões fazem o mesmo, e se habilitam conforme o histórico
    assert!(f.btnRefazer.enabled(&h.ui));
    assert!(h.ui.click(f.btnRefazer.id()));
    h.settle();
    assert!(
        diagrama(&h).tabelas.len() < 2,
        "Refazer refez a organização/Novo"
    );
    assert!(h.ui.click(f.btnDesfazer.id()));
    h.settle();
    assert_eq!(diagrama(&h).tabelas.len(), 2);

    // Dentro do editor de texto, o Ctrl+Z é do texto (não mexe no diagrama)
    f.memColunas.set_focus(&mut h.ui);
    h.press_with(KeyEvent {
        key: Key::Char('z'),
        modifiers: Modifiers {
            ctrl: true,
            ..Default::default()
        },
        ..Default::default()
    });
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
    assert_eq!(
        f.edtBanco.text(&h.ui),
        "",
        "o nome do banco não vira caminho"
    );
    assert!(!f.edtUsuario.visible(&h.ui) && !f.pnlServidor.visible(&h.ui));
    f.edtBanco.set_text(&mut h.ui, "/tmp/x.db");
    trocar(&mut h, 0);
    assert_eq!(f.edtBanco.text(&h.ui), "manejo");
    assert_eq!(f.edtPorta.text(&h.ui), "5432");
    trocar(&mut h, 1);
    assert_eq!(
        f.edtPorta.text(&h.ui),
        "3306",
        "a porta padrão acompanha o tipo"
    );
    trocar(&mut h, 3);
    assert_eq!(
        f.edtBanco.text(&h.ui),
        "/tmp/x.db",
        "o caminho do SQLite volta"
    );

    // A porta só aceita números e o erro aparece no próprio campo, enquanto se digita
    assert_eq!(
        h.ui.get_prop(f.edtPorta.id(), "allowed_chars")
            .ok()
            .and_then(|v| v.to_str().ok().map(str::to_string))
            .as_deref(),
        Some("0123456789")
    );
    f.edtPorta.set_text(&mut h.ui, "99999");
    h.ui.fire(
        f.edtPorta.id(),
        "on_change",
        &EventArgs::Text("99999".into()),
    );
    h.settle();
    assert!(f.edtPorta.error(&h.ui).contains("1 a 65535"));
    f.edtPorta.set_text(&mut h.ui, "5442");
    h.ui.fire(
        f.edtPorta.id(),
        "on_change",
        &EventArgs::Text("5442".into()),
    );
    h.settle();
    assert!(f.edtPorta.error(&h.ui).is_empty());

    // Porta inválida: avisa no campo, sem tentar conectar
    trocar(&mut h, 0);
    f.edtHost.set_text(&mut h.ui, "127.0.0.1");
    f.edtUsuario.set_text(&mut h.ui, "alguem");
    for porta in ["0", "99999"] {
        f.edtPorta.set_text(&mut h.ui, porta);
        assert!(h.ui.click(f.btnLer.id()));
        h.settle();
        let aviso = f.lblConexao.text(&h.ui);
        assert!(aviso.contains("1 a 65535"), "{porta}: {aviso}");
        assert!(f.btnLer.enabled(&h.ui), "não começou a ler");
        assert!(f.edtPorta.error(&h.ui).contains("1 a 65535"));
        assert!(
            f.edtPorta.error(&h.ui).chars().count() <= 16,
            "curto, cabe embaixo do campo: {}",
            f.edtPorta.error(&h.ui)
        );
    }

    // Sem senha digitada nem guardada: pede a senha, sem culpar o banco
    f.edtPorta.set_text(&mut h.ui, "5442");
    f.edtUsuario
        .set_text(&mut h.ui, "usuario-que-nao-tem-senha-guardada-aurafetch");
    f.edtSenha.set_text(&mut h.ui, "");
    assert!(h.ui.click(f.btnLer.id()));
    h.settle();
    assert!(
        f.lblConexao.text(&h.ui).contains("Digite a senha"),
        "{}",
        f.lblConexao.text(&h.ui)
    );
    assert!(f.btnLer.enabled(&h.ui));
}

#[test]
fn sqlite_inexistente_nao_cria_arquivo_nem_salva() {
    let mut h = abrir();
    let f = FrmBanco::components(&h.ui).expect("tela");
    let p = pasta("sqlite");
    let novo = p.join("novo.db");
    f.cmbTipo.set_item_index(&mut h.ui, 3);
    h.ui.fire(f.cmbTipo.id(), "on_change", &EventArgs::Text(String::new()));
    h.settle();
    let salvas = f.cmbSalvas.items(&h.ui).len();
    f.edtBanco
        .set_text(&mut h.ui, novo.to_string_lossy().into_owned());
    assert!(h.ui.click(f.btnLer.id()));
    for _ in 0..50 {
        h.settle();
        if f.btnLer.enabled(&h.ui) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(
        f.lblConexao.text(&h.ui).contains("não existe"),
        "{}",
        f.lblConexao.text(&h.ui)
    );
    assert!(!novo.exists(), "o arquivo não pode ser criado");
    assert_eq!(
        f.cmbSalvas.items(&h.ui).len(),
        salvas,
        "não salvou a conexão"
    );
    let _ = std::fs::remove_dir_all(&p);
}

#[test]
fn servidor_que_nao_responde_tem_cancelar_e_limite() {
    // Um "servidor" que aceita a conexão e nunca responde
    let ouvinte = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    // Conta as conexões aceitas e as que o app fechou (read devolve 0 quando o outro lado fecha)
    let abertas = std::sync::Arc::new(std::sync::atomic::AtomicI64::new(0));
    let contador = abertas.clone();
    std::thread::spawn(move || {
        for mut s in ouvinte.incoming().flatten() {
            contador.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let c = contador.clone();
            std::thread::spawn(move || {
                let mut b = [0u8; 512];
                while matches!(std::io::Read::read(&mut s, &mut b), Ok(n) if n > 0) {}
                c.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
            });
        }
    });
    let espera_fechar = |abertas: &std::sync::atomic::AtomicI64| {
        for _ in 0..200 {
            if abertas.load(std::sync::atomic::Ordering::SeqCst) == 0 {
                return true;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        false
    };
    let mut h = abrir();
    let f = FrmBanco::components(&h.ui).expect("tela");
    let ler = |h: &mut Headless| {
        f.edtHost.set_text(&mut h.ui, "127.0.0.1");
        f.edtPorta.set_text(&mut h.ui, porta.to_string());
        f.edtBanco.set_text(&mut h.ui, "qualquer");
        f.edtUsuario.set_text(&mut h.ui, "alguem");
        f.edtSenha.set_text(&mut h.ui, "x");
        assert!(h.ui.click(f.btnLer.id()));
        h.settle();
        assert!(
            !f.btnLer.enabled(&h.ui) && f.btnCancelarLeitura.visible(&h.ui),
            "lendo, com Cancelar"
        );
    };

    // Cancelar devolve a tela na hora
    ler(&mut h);
    let mut conectou = false;
    for _ in 0..200 {
        if abertas.load(std::sync::atomic::Ordering::SeqCst) >= 1 {
            conectou = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(conectou, "o app chegou a conectar no servidor mudo");
    // QA r18: exportar no meio da leitura sairia do diagrama antigo; espera
    let p = pasta("lendo");
    com_caminho(&mut h, &f, f.btnDdl.id(), &p.join("d.sql"));
    assert!(
        f.lblStatus.text(&h.ui).contains("sendo lido"),
        "{}",
        f.lblStatus.text(&h.ui)
    );
    assert!(!p.join("d.sql").exists(), "nada foi gravado");
    assert!(h.ui.click(f.btnCancelarLeitura.id()));
    h.settle();
    assert!(f.btnLer.enabled(&h.ui) && !f.btnCancelarLeitura.visible(&h.ui));
    assert!(f.lblConexao.text(&h.ui).contains("cancelada"));
    assert!(
        espera_fechar(&abertas),
        "o Cancelar fecha o socket do app (sobraram {})",
        abertas.load(std::sync::atomic::Ordering::SeqCst)
    );

    // Sem Cancelar: o relógio desiste no limite, com mensagem amigável
    ler(&mut h);
    for _ in 0..80 {
        h.ui.fire(f.tmrLeitura.id(), "on_timer", &EventArgs::None);
    }
    h.settle();
    assert!(f.btnLer.enabled(&h.ui) && !f.btnCancelarLeitura.visible(&h.ui));
    assert!(
        f.lblConexao.text(&h.ui).contains("parou de responder"),
        "{}",
        f.lblConexao.text(&h.ui)
    );
    assert!(espera_fechar(&abertas), "o limite fecha o socket do app");
}
// #endregion

#[test]
fn exportar_404_tabelas_nao_trava_e_sai_legivel() {
    use aura_fetch::modulos::banco::modelo::{Coluna, Ligacao, Tabela};
    // 4 tabelas soltas + 400 encadeadas por FK (como na r3)
    let mut d = Diagrama {
        nome: "grande".into(),
        ..Default::default()
    };
    for i in 0..404 {
        let mut colunas = vec![Coluna {
            nome: "id".into(),
            tipo: "integer".into(),
            pk: true,
            ..Default::default()
        }];
        colunas.push(Coluna {
            nome: "nome".into(),
            tipo: "text".into(),
            nulo: true,
            ..Default::default()
        });
        if (1..400).contains(&i) {
            colunas.push(Coluna {
                nome: "anterior_id".into(),
                tipo: "integer".into(),
                nulo: true,
                ..Default::default()
            });
            d.ligacoes.push(Ligacao {
                nome: format!("fk_{i}"),
                de: format!("muitas.t{i:03}"),
                de_colunas: vec!["anterior_id".into()],
                para: format!("muitas.t{:03}", i - 1),
                para_colunas: vec!["id".into()],
                ..Default::default()
            });
        }
        d.tabelas.push(Tabela {
            schema: "muitas".into(),
            nome: format!("t{i:03}"),
            colunas,
            ..Default::default()
        });
    }
    aura_fetch::modulos::banco::layout::organizar(&mut d);
    let caixa = aura_fetch::modulos::banco::layout::limites(&d);
    let proporcao = caixa.largura / caixa.altura;
    assert!(
        (0.6..=3.0).contains(&proporcao),
        "grade, não uma tira: {} x {}",
        caixa.largura,
        caixa.altura
    );

    let p = pasta("grande");
    std::fs::write(
        p.join("g.aurabanco.json"),
        aura_fetch::modulos::banco::modelo::para_json(&d).unwrap(),
    )
    .unwrap();
    let mut h = abrir();
    let f = FrmBanco::components(&h.ui).expect("tela");
    f.edtQaCaminho.set_visible(&mut h.ui, true);
    com_caminho(&mut h, &f, f.btnAbrir.id(), &p.join("g.aurabanco.json"));
    assert_eq!(
        diagrama(&h).tabelas.len(),
        404,
        "{}",
        f.lblStatus.text(&h.ui)
    );

    // O clique volta na hora; o status mostra o andamento; o arquivo chega depois
    for (botao, arquivo) in [(f.btnPng.id(), "g.png"), (f.btnPdf.id(), "g.pdf")] {
        f.edtQaCaminho
            .set_text(&mut h.ui, p.join(arquivo).to_string_lossy().into_owned());
        let inicio = std::time::Instant::now();
        assert!(h.ui.click(botao));
        h.settle();
        assert!(
            inicio.elapsed() < std::time::Duration::from_millis(500),
            "a tela não pode esperar a exportação: {:?}",
            inicio.elapsed()
        );
        assert!(
            f.lblStatus.text(&h.ui).starts_with("⏳ Gerando"),
            "{}",
            f.lblStatus.text(&h.ui)
        );
        for _ in 0..3000 {
            if !f.lblStatus.text(&h.ui).starts_with('⏳') {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            h.settle();
        }
        assert!(
            f.lblStatus.text(&h.ui).starts_with("✓ Salvo"),
            "{}",
            f.lblStatus.text(&h.ui)
        );
    }
    let png = std::fs::read(p.join("g.png")).unwrap();
    let (w, a) = (
        u32::from_be_bytes([png[16], png[17], png[18], png[19]]),
        u32::from_be_bytes([png[20], png[21], png[22], png[23]]),
    );
    assert!(
        w.min(a) >= 3000,
        "o lado menor legível, não 256 px: {w} x {a}"
    );
    let pdf = std::fs::read(p.join("g.pdf")).unwrap();
    let folhas = pdf
        .windows(30)
        .filter(|j| *j == b"/MediaBox [0 0 1190.55 841.89]")
        .count();
    assert!((2..=37).contains(&folhas), "A3 em pôster: {folhas} folhas");
    if std::env::var_os("AURAFETCH_MANTER").is_none() {
        let _ = std::fs::remove_dir_all(&p);
    } else {
        eprintln!("mantido em {}", p.display());
    }
}

// Um SQLite de verdade, com uma tabela (criado só para o teste)
fn sqlite_de_teste(caminho: &std::path::Path) {
    use aylis::core::providers::DbSettings;
    let pool = aylis::db::DbPool::new(
        aura_fetch::modulos::banco::conexao::TipoBanco::Sqlite
            .driver()
            .unwrap(),
        DbSettings {
            database: caminho.to_string_lossy().into_owned(),
            ..DbSettings::default()
        },
        aylis::db::DbPoolSettings {
            name: "teste".into(),
            size: 1,
            ..Default::default()
        },
    );
    let db = pool.connect().expect("sqlite");
    db.execute("CREATE TABLE lote (id INTEGER PRIMARY KEY, nome TEXT)", &[])
        .expect("tabela");
}

#[test]
fn baixos_da_r3() {
    let mut h = abrir();
    let f = FrmBanco::components(&h.ui).expect("tela");
    let p = pasta("baixos");

    // Novo com 0 tabelas: o estado vazio aparece (e some ao aplicar a primeira)
    assert!(h.ui.click(f.btnNovo.id()));
    h.settle();
    assert!(diagrama(&h).tabelas.is_empty());
    assert!(
        f.estVazio.visible(&h.ui),
        "o estado vazio aparece depois de Novo"
    );
    assert_eq!(
        h.ui.get_prop(f.estVazio.id(), "title")
            .ok()
            .and_then(|v| v.to_str().ok().map(str::to_string))
            .as_deref(),
        Some("Diagrama vazio")
    );
    assert!(h.ui.click(f.btnAplicar.id()));
    h.settle();
    assert_eq!(diagrama(&h).tabelas.len(), 1);
    assert!(!f.estVazio.visible(&h.ui));

    // A confirmação fica por cima do desenho: o painel lateral não se move nem encolhe
    let antes = h.ui.bounds(f.pnlLateral.id()).unwrap();
    assert!(h.ui.click(f.btnNovo.id()));
    h.settle();
    assert!(f.pnlConfirma.visible(&h.ui));
    let _ = h.render_rgba();
    h.settle();
    assert_eq!(
        h.ui.bounds(f.pnlLateral.id()).unwrap(),
        antes,
        "a barra não empurra o layout"
    );
    let barra = h.ui.bounds(f.pnlConfirma.id()).unwrap();
    let canvas = h.ui.bounds(f.pnlCanvas.id()).unwrap();
    assert!(
        barra.width > canvas.width * 0.8,
        "na largura do desenho: {barra:?} em {canvas:?}"
    );

    // Esc de qualquer lugar fecha (com o foco no filtro da aba Tabelas, no canvas ou num botão)
    for alvo in [
        f.edtFiltro.id(),
        h.ui.find("dgrDiagrama").unwrap(),
        f.btnPng.id(),
    ] {
        if !f.pnlConfirma.visible(&h.ui) {
            assert!(h.ui.click(f.btnNovo.id()));
            h.settle();
        }
        h.ui.set_focus(alvo);
        h.press_with(KeyEvent {
            key: Key::Escape,
            ..Default::default()
        });
        h.settle();
        assert!(!f.pnlConfirma.visible(&h.ui), "Esc com o foco em {alvo:?}");
        assert_eq!(diagrama(&h).tabelas.len(), 1, "Esc não apaga");
    }

    // Porta: colar letras deixa só os números
    for (colado, fica) in [("ab-1.é", "1"), ("54a42", "5442"), ("1234567", "12345")] {
        f.edtPorta.set_text(&mut h.ui, colado);
        h.ui.fire(
            f.edtPorta.id(),
            "on_change",
            &EventArgs::Text(colado.into()),
        );
        h.settle();
        assert_eq!(f.edtPorta.text(&h.ui), fica, "colado {colado}");
    }

    // Um Ler bem-sucedido troca o status velho ("Salvo em…"); Esquecer pede confirmação
    f.edtQaCaminho.set_visible(&mut h.ui, true);
    com_caminho(
        &mut h,
        &f,
        f.btnSalvar.id(),
        &p.join("velho.aurabanco.json"),
    );
    assert!(f.lblStatus.text(&h.ui).starts_with("✓ Salvo"));
    let arquivo = p.join("lotes.db");
    sqlite_de_teste(&arquivo);
    f.cmbTipo.set_item_index(&mut h.ui, 3);
    h.ui.fire(f.cmbTipo.id(), "on_change", &EventArgs::Text(String::new()));
    h.settle();
    f.edtQaCaminho.set_visible(&mut h.ui, false);
    f.edtBanco
        .set_text(&mut h.ui, arquivo.to_string_lossy().into_owned());
    assert!(h.ui.click(f.btnLer.id()));
    for _ in 0..300 {
        h.settle();
        if f.btnLer.enabled(&h.ui) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(
        diagrama(&h).tabelas.len(),
        1,
        "{}",
        f.lblConexao.text(&h.ui)
    );
    assert!(
        !f.lblStatus.text(&h.ui).contains("Salvo em"),
        "status velho: {}",
        f.lblStatus.text(&h.ui)
    );
    let salvas = f.cmbSalvas.items(&h.ui).len();
    assert!(salvas >= 1);
    f.tabLateral.set_tab_index(&mut h.ui, 0);
    h.settle();
    assert!(h.ui.click(f.btnEsquecer.id()));
    h.settle();
    assert!(
        f.pnlConfirma.visible(&h.ui) && f.lblConfirma.text(&h.ui).starts_with("Esquecer a conexão")
    );
    assert!(
        !f.lblConfirma.text(&h.ui).contains("senha"),
        "sem senha guardada, a pergunta não fala dela: {}",
        f.lblConfirma.text(&h.ui)
    );
    assert_eq!(f.cmbSalvas.items(&h.ui).len(), salvas, "ainda não esqueceu");
    assert!(h.ui.click(f.btnConfirmaNao.id()));
    h.settle();
    assert_eq!(
        f.cmbSalvas.items(&h.ui).len(),
        salvas,
        "Cancelar não esquece"
    );
    assert!(h.ui.click(f.btnEsquecer.id()));
    h.settle();
    assert!(h.ui.click(f.btnConfirmaSim.id()));
    h.settle();
    assert_eq!(f.cmbSalvas.items(&h.ui).len(), salvas - 1);
    assert!(f.lblConexao.text(&h.ui).starts_with("Esquecida"));
    assert!(
        !f.lblConexao.text(&h.ui).contains("chaveiro"),
        "sem senha guardada, não fala do chaveiro: {}",
        f.lblConexao.text(&h.ui)
    );
    // Outra origem (Novo): a mensagem velha da conexão sai
    f.lblConexao
        .set_text(&mut h.ui, "⚠ O servidor parou de responder (teste).");
    clicar_confirmando(&mut h, &f, f.btnNovo.id());
    assert!(
        f.lblConexao
            .text(&h.ui)
            .starts_with("Só consultas ao catálogo"),
        "{}",
        f.lblConexao.text(&h.ui)
    );
    let _ = std::fs::remove_dir_all(&p);
}

#[test]
fn janela_minima_o_painel_conexao_rola() {
    let mut h = abrir();
    h.resize(760.0, 640.0);
    h.settle();
    let _ = h.render_rgba();
    h.settle();
    let f = FrmBanco::components(&h.ui).expect("tela");
    f.tabLateral.set_tab_index(&mut h.ui, 0);
    h.settle();
    let _ = h.render_rgba();
    let caixa =
        h.ui.absolute_rect(f.scrConexao.id())
            .expect("caixa rolável");
    // O conteúdo passa da altura: sem rolar, o Esquecer fica abaixo da caixa
    let esquecer = h.ui.absolute_rect(f.btnEsquecer.id()).unwrap();
    assert!(
        esquecer.y + esquecer.height > caixa.y + caixa.height,
        "o teste precisa de uma janela pequena: {esquecer:?} em {caixa:?}"
    );
    // Andando com Tab do primeiro campo até as Conexões salvas: cada controle com foco fica inteiro à
    // vista (a caixa rola), passando pelo Ler
    h.ui.set_focus(f.cmbTipo.id());
    h.settle();
    let mut vistos = Vec::new();
    for _ in 0..60 {
        h.press_with(KeyEvent {
            key: Key::Tab,
            ..Default::default()
        });
        h.settle();
        let _ = h.render_rgba();
        h.settle();
        let Some(foco) = h.ui.focused(h.ui.root_of(f.cmbTipo.id())) else {
            break;
        };
        let b = h.ui.absolute_rect(foco).unwrap();
        let caixa = h.ui.absolute_rect(f.scrConexao.id()).unwrap();
        let do_painel = [
            f.cmbTipo.id(),
            f.edtHost.id(),
            f.edtPorta.id(),
            f.edtBanco.id(),
            f.edtUsuario.id(),
            f.edtSenha.id(),
            f.chkLembrar.id(),
            f.btnLer.id(),
            f.cmbSalvas.id(),
            f.btnEsquecer.id(),
        ];
        if !do_painel.contains(&foco) {
            continue;
        }
        assert!(
            b.y >= caixa.y - 0.5 && b.y + b.height <= caixa.y + caixa.height + 0.5,
            "{foco:?} fora: {b:?} em {caixa:?}"
        );
        vistos.push(foco);
        if foco == f.cmbSalvas.id() {
            break;
        }
    }
    // (o Esquecer fica desabilitado sem conexão salva e o Tab pula)
    assert!(
        vistos.contains(&f.btnLer.id()) && vistos.contains(&f.cmbSalvas.id()),
        "o Tab chegou ao Ler e às Conexões salvas: {vistos:?}"
    );
}
