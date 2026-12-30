//! O caso real do Fluxos: o projeto "Manejo Animal" montado com o schema do manejo-animais
//! (lido pelo catálogo de um PostgreSQL com as migrações aplicadas, sem dados) e o JSON de
//! áreas, ações e fluxos (`tests/dados/manejo-fluxos.json`).

use aura_fetch::modulos::banco::conexao::{Conexao, TipoBanco};
use aura_fetch::modulos::fluxos::dados::{Banco, projetos};
use aura_fetch::modulos::fluxos::modelo::Visao;
use aura_fetch::modulos::fluxos::{importar, importar_json, visoes};
use std::path::PathBuf;

const JSON: &str = include_str!("dados/manejo-fluxos.json");

// #region Testes
// O JSON é válido no formato e coerente por dentro (sem o schema, as tabelas sem campos são
// recusadas: é o que garante que ele não entra sozinho, sem o banco real)
#[test]
fn o_json_do_manejo_le_e_pede_o_schema() {
    let d = importar_json::ler(JSON).expect("formato");
    assert_eq!(d.projeto.nome, "Manejo Animal");
    assert!(d.tabelas.len() >= 40 && d.acoes.len() >= 30 && d.fluxos.len() >= 7);
    let pasta = std::env::temp_dir().join(format!("aurafetch-manejo-{}", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();
    let banco = Banco::abrir(&pasta.join("fluxos.db")).unwrap();
    let e = importar_json::importar(&banco.db().unwrap(), &d).unwrap_err();
    assert!(e.contains("Importe antes o schema"), "{e}");
    assert!(
        projetos::por_nome(&banco.db().unwrap(), "Manejo Animal")
            .unwrap()
            .is_none(),
        "projeto fantasma"
    );
    let _ = std::fs::remove_dir_all(&pasta);
}

// Monta o projeto num banco do Fluxos a partir do PG com o schema do manejo:
// AURAFETCH_PG_MANEJO=porta:senha (127.0.0.1, banco manejo, usuário postgres) e
// AURAFETCH_FLUXOS_DB=arquivo.db; `cargo test --test fluxos_manejo -- --ignored`
#[test]
#[ignore]
fn monta_o_projeto_manejo_animal() {
    let pg = std::env::var("AURAFETCH_PG_MANEJO").expect("AURAFETCH_PG_MANEJO=porta:senha");
    let (porta, senha) = pg.split_once(':').expect("porta:senha");
    let arquivo = PathBuf::from(std::env::var("AURAFETCH_FLUXOS_DB").expect("AURAFETCH_FLUXOS_DB"));
    let conexao = Conexao {
        tipo: TipoBanco::Postgres,
        host: "127.0.0.1".into(),
        porta: porta.parse().expect("porta"),
        banco: "manejo".into(),
        usuario: "postgres".into(),
        lembrar_senha: false,
    };
    let tabelas: Vec<_> = importar::ler_do_banco(&conexao, senha)
        .expect("catálogo")
        .into_iter()
        .filter(|t| t.nome != "migracoes")
        .collect();
    assert_eq!(tabelas.len(), 41);
    let banco = Banco::abrir(&arquivo).unwrap();
    let db = banco.db().unwrap();
    let d = importar_json::ler(JSON).unwrap();
    let id = match projetos::por_nome(&db, &d.projeto.nome).unwrap() {
        Some(p) => p.id,
        None => projetos::criar(&db, &d.projeto.nome, &d.projeto.descricao).unwrap(),
    };
    importar::gravar(&db, id, &tabelas).expect("gravar o schema");
    let r = importar_json::importar_em(&db, id, &d).expect("JSON");
    eprintln!("{}", r.texto());
    let p = projetos::carregar(&db, id).unwrap();
    assert_eq!(p.areas.len(), 4);
    assert!(
        p.tabelas.iter().all(|t| !t.area.is_empty()),
        "tabela sem área"
    );
    assert!(
        p.tabelas
            .iter()
            .map(|t| t.campos.iter().filter(|c| c.e_fk()).count())
            .sum::<usize>()
            > 40
    );
    let compra = p
        .fluxos
        .iter()
        .find(|f| f.nome.starts_with("Compra"))
        .expect("fluxo de compra");
    // As visões montam e nenhuma linha passa por baixo de tabela
    let pos = Default::default();
    for v in [
        Visao::Misto,
        Visao::Tabelas,
        Visao::Fluxos,
        Visao::Fluxo(compra.id),
    ] {
        let cena = visoes::montar(&p, v, &pos).expect("visão");
        for l in &cena.ligacoes {
            for w in l.pontos.windows(2) {
                for n in &cena.nos {
                    assert!(
                        !n.retangulo().cruza(w[0], w[1]),
                        "{v:?}: {}→{} sob {}",
                        l.de,
                        l.para,
                        n.chave
                    );
                }
            }
        }
    }
}

// Tempo de montar cada visão do projeto já gravado (AURAFETCH_FLUXOS_DB)
#[test]
#[ignore]
fn tempo_das_visoes_do_manejo() {
    let arquivo = PathBuf::from(std::env::var("AURAFETCH_FLUXOS_DB").expect("AURAFETCH_FLUXOS_DB"));
    let db = Banco::abrir(&arquivo).unwrap().db().unwrap();
    let p = projetos::por_nome(&db, "Manejo Animal")
        .unwrap()
        .expect("projeto");
    let p = projetos::carregar(&db, p.id).unwrap();
    let mut v = vec![Visao::Misto, Visao::Tabelas, Visao::Fluxos];
    v.extend(p.fluxos.iter().map(|f| Visao::Fluxo(f.id)));
    for v in v {
        let t = std::time::Instant::now();
        let cena = visoes::montar(&p, v, &Default::default()).unwrap();
        let sem = cena.ligacoes.iter().filter(|l| l.pontos.len() < 2).count();
        eprintln!(
            "{v:?}: {} nós, {} ligações ({sem} sem rota), {:?}",
            cena.nos.len(),
            cena.ligacoes.len(),
            t.elapsed()
        );
    }
}
// #endregion

// Importa um JSON de fora (com os campos das tabelas) num banco vazio:
// AURAFETCH_FLUXOS_JSON=arquivo.json `cargo test --test fluxos_manejo -- --ignored importa_json_de_fora`
#[test]
#[ignore]
fn importa_json_de_fora() {
    let arq = std::env::var("AURAFETCH_FLUXOS_JSON").expect("AURAFETCH_FLUXOS_JSON");
    let texto = std::fs::read_to_string(&arq).unwrap();
    let d = importar_json::ler(&texto).expect("formato");
    let pasta = std::env::temp_dir().join(format!("aurafetch-json-{}", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();
    let banco = Banco::abrir(&pasta.join("fluxos.db")).unwrap();
    let r = importar_json::importar(&banco.db().unwrap(), &d);
    let _ = std::fs::remove_dir_all(&pasta);
    println!(
        "{}",
        r.as_ref().map(|r| r.texto()).unwrap_or_else(|e| e.clone())
    );
    assert!(r.is_ok());
}
