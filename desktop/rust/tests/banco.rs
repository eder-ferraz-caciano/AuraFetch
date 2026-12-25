//! A tela do Banco de dados pelo app sem janela: abre vazia, desenha uma tabela do zero e,
//! com `AURAFETCH_PG_TESTE`, lê um PostgreSQL de verdade pela tela (só leitura). Com
//! `AURAFETCH_PG_PRINT=<pasta>`, grava os prints da tela.

use aura_fetch::generated::*;
use aura_fetch::modulos::banco::diagrama_er::DiagramaEr;
use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use aylis::prelude::{Key, KeyEvent, Modifiers};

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
fn diagrama(h: &Headless) -> aura_fetch::modulos::banco::modelo::Diagrama {
    let canvas = h.ui.find("dgrDiagrama").expect("o DiagramaEr foi criado");
    h.ui.get::<DiagramaEr>(canvas)
        .expect("DiagramaEr")
        .diagrama()
        .clone()
}

// Grava o print quando pedido
fn print(h: &mut Headless, nome: &str) {
    if let Ok(pasta) = std::env::var("AURAFETCH_PG_PRINT") {
        h.save_png(format!("{pasta}/{nome}.png")).expect("print");
    }
}
// #endregion

// #region Testes
#[test]
fn abre_vazia_e_desenha_do_zero() {
    let mut h = abrir();
    let f = FrmBanco::components(&h.ui).expect("a tela do banco abriu");
    assert!(f.estVazio.visible(&h.ui), "começa com o estado vazio");
    print(&mut h, "banco-vazio");

    assert!(h.ui.click(f.btnNovo.id()));
    h.settle();
    assert!(
        f.estVazio.visible(&h.ui),
        "diagrama novo sem tabelas: estado vazio"
    );
    f.edtNomeTabela.set_text(&mut h.ui, "lotes");
    f.memColunas
        .set_text(&mut h.ui, "id serial pk\nnome varchar(80) # O nome do lote");
    assert!(h.ui.click(f.btnAplicar.id()));
    h.settle();
    assert!(f.pnlDesenho.visible(&h.ui) && !f.estVazio.visible(&h.ui));
    assert!(h.ui.click(f.btnNovaTabela.id()));
    h.settle();
    f.edtNomeTabela.set_text(&mut h.ui, "animais");
    f.memColunas.set_text(
        &mut h.ui,
        "id serial pk\nbrinco text unique\nlote_id integer null\nmae_id integer null -> animais.id",
    );
    assert!(h.ui.click(f.btnAplicar.id()));
    h.settle();

    let d = diagrama(&h);
    assert_eq!(d.tabelas.len(), 2);
    assert_eq!(d.ligacoes.len(), 1, "a FK escrita (mae_id)");
    assert_eq!(
        d.todas_ligacoes().len(),
        2,
        "mais a inferida lote_id → lotes"
    );
    // Erro de edição fica no status e não muda nada
    f.memColunas.set_text(&mut h.ui, "x int -> nenhuma");
    assert!(h.ui.click(f.btnAplicar.id()));
    h.settle();
    assert!(f.lblStatus.text(&h.ui).contains("não existe"));
    assert_eq!(diagrama(&h).tabelas.len(), 2);
    assert!(h.ui.click(f.btnOrganizar.id()));
    h.settle();
    print(&mut h, "banco-do-zero");
}

#[test]
fn le_postgres_pela_tela() {
    let Ok(url) = std::env::var("AURAFETCH_PG_TESTE") else {
        eprintln!("AURAFETCH_PG_TESTE não definida: teste pulado");
        return;
    };
    let resto = url.trim_start_matches("postgres://");
    let (credencial, endereco) = resto.rsplit_once('@').expect("url");
    let (usuario, senha) = credencial.split_once(':').expect("usuário:senha");
    let (host_porta, banco) = endereco.split_once('/').expect("banco");
    let (host, porta) = host_porta.rsplit_once(':').expect("porta");

    let mut h = abrir();
    let f = FrmBanco::components(&h.ui).expect("tela");
    f.edtHost.set_text(&mut h.ui, host);
    f.edtPorta.set_text(&mut h.ui, porta);
    f.edtBanco.set_text(&mut h.ui, banco);
    f.edtUsuario.set_text(&mut h.ui, usuario);
    f.edtSenha.set_text(&mut h.ui, senha);
    f.chkLembrar.set_checked(&mut h.ui, false);
    assert!(h.ui.click(f.btnLer.id()));
    for _ in 0..200 {
        h.settle();
        if f.lblConexao.text(&h.ui).starts_with('✓') || f.lblConexao.text(&h.ui).starts_with('⚠')
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let aviso = f.lblConexao.text(&h.ui);
    assert!(aviso.starts_with('✓'), "{aviso}");
    assert!(!aviso.contains(senha), "a senha não aparece na tela");
    assert_eq!(f.edtSenha.text(&h.ui), "", "o campo de senha é limpo");
    h.settle();
    let d = diagrama(&h);
    assert!(d.tabelas.len() > 5);
    print(&mut h, "banco-manejo");

    // Busca e seleção: a tabela e as ligadas ficam em destaque
    f.edtBusca.set_text(&mut h.ui, "animais");
    h.settle();
    f.edtBusca.set_focus(&mut h.ui);
    h.press(Key::Enter);
    h.settle();
    assert!(
        f.lblStatus.text(&h.ui).contains("animais"),
        "{}",
        f.lblStatus.text(&h.ui)
    );
    print(&mut h, "banco-manejo-selecao");

    // Só as tabelas de um prefixo
    f.edtBusca.set_text(&mut h.ui, "");
    f.edtFiltro.set_text(&mut h.ui, "iatf_");
    h.settle();
    assert!(h.ui.click(f.btnSoFiltradas.id()));
    h.settle();
    let visiveis = diagrama(&h).tabelas.iter().filter(|t| !t.oculta).count();
    assert!(visiveis >= 1 && visiveis < d.tabelas.len());
    print(&mut h, "banco-manejo-filtro");
    assert!(h.ui.click(f.btnTodas.id()));
    h.settle();

    // O editor confere no próprio servidor (sessão só leitura que ficou aberta): o que o
    // Postgres recusaria não entra no diagrama
    let antes = diagrama(&h).tabelas.len();
    for (campos, recusa) in [
        ("id serial pk\nquando date default 'ontem'", "quando"),
        ("id serial pk\nu uuid default 'xyz'", "u"),
        (
            "id serial pk\nativo boolean default 1",
            // A recusa da categoria é local: a mensagem não diz que foi o servidor
            "não aceita esse default",
        ),
        (
            "id serial pk\nx public.tipo_que_nao_existe",
            "tipo_que_nao_existe",
        ),
    ] {
        assert!(h.ui.click(f.btnNovaTabela.id()));
        h.settle();
        f.edtNomeTabela.set_text(&mut h.ui, "conferida_no_servidor");
        f.memColunas.set_text(&mut h.ui, campos);
        assert!(h.ui.click(f.btnAplicar.id()));
        h.settle();
        let status = f.lblStatus.text(&h.ui);
        assert!(
            (status.contains("o servidor recusou") || status.contains("não aceita esse default"))
                && status.contains(recusa),
            "{campos}: {status}"
        );
        assert_eq!(diagrama(&h).tabelas.len(), antes, "não entrou: {campos}");
    }
    f.memColunas.set_text(&mut h.ui, "id serial pk\nquando date default '2024-01-31'\nu uuid null\nativo boolean default true\nn numeric(10,2) default 1");
    assert!(h.ui.click(f.btnAplicar.id()));
    h.settle();
    assert!(
        f.lblStatus.text(&h.ui).contains("criada"),
        "{}",
        f.lblStatus.text(&h.ui)
    );
    assert_eq!(diagrama(&h).tabelas.len(), antes + 1);
}
// #endregion

#[test]
fn duplo_clique_abre_o_editor_e_volta_para_a_aba_de_antes() {
    let mut h = abrir();
    let f = FrmBanco::components(&h.ui).expect("tela");
    assert!(h.ui.click(f.btnNovo.id()));
    h.settle();
    f.edtNomeTabela.set_text(&mut h.ui, "lotes");
    f.memColunas.set_text(&mut h.ui, "id serial pk");
    assert!(h.ui.click(f.btnAplicar.id()));
    h.settle();
    let id = diagrama(&h).tabelas[0].id();
    let canvas = h.ui.find("dgrDiagrama").expect("canvas");

    // O mesmo nome em outro schema: a lista mostra qual é qual
    assert!(h.ui.click(f.btnNovaTabela.id()));
    h.settle();
    f.edtNomeTabela.set_text(&mut h.ui, "cad.lotes");
    f.memColunas.set_text(&mut h.ui, "id serial pk");
    assert!(h.ui.click(f.btnAplicar.id()));
    h.settle();
    let itens = f.lstTabelas.items(&h.ui);
    assert!(
        itens.iter().any(|i| i.contains("cad.lotes"))
            && itens.iter().any(|i| i.contains("public.lotes")),
        "{itens:?}"
    );

    // Da aba Tabelas: o duplo clique leva ao editor; o Esc no texto dos campos volta
    f.tabLateral.set_tab_index(&mut h.ui, 1);
    h.settle();
    h.ui.fire(
        canvas,
        "on_open",
        &aylis::prelude::EventArgs::Text(id.clone()),
    );
    h.settle();
    assert_eq!(f.tabLateral.tab_index(&h.ui), 2, "abriu o editor");
    f.memColunas.set_focus(&mut h.ui);
    h.press_with(KeyEvent {
        key: Key::Escape,
        ..Default::default()
    });
    h.settle();
    assert_eq!(
        f.tabLateral.tab_index(&h.ui),
        1,
        "o Esc voltou para Tabelas"
    );

    // Da aba Conexão: o botão Voltar retorna para ela
    f.tabLateral.set_tab_index(&mut h.ui, 0);
    h.settle();
    h.ui.fire(canvas, "on_open", &aylis::prelude::EventArgs::Text(id));
    h.settle();
    assert_eq!(f.tabLateral.tab_index(&h.ui), 2);
    assert!(h.ui.click(f.btnVoltarAba.id()));
    h.settle();
    assert_eq!(
        f.tabLateral.tab_index(&h.ui),
        0,
        "o Voltar voltou para Conexão"
    );
}
