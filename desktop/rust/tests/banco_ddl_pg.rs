//! O DDL gerado pelo AuraFetch roda num PostgreSQL de verdade, e a leitura do catálogo
//! aguenta schemas múltiplos, a sessão é só leitura no servidor e a queda da conexão no meio
//! vira erro (sem travar). Usa um banco DESCARTÁVEL, `aurafetch_ddl_teste`, criado e apagado
//! aqui; nenhum banco existente é tocado.
//!
//! Roda só com `AURAFETCH_PG_ADMIN=postgres://usuario:senha@host:porta/banco_qualquer` (um
//! usuário que possa criar bancos); sem ela, passa vazio.

use std::sync::Arc;
use std::time::Duration;

use aura_fetch::modulos::banco::conexao::{Conexao, TipoBanco};
use aura_fetch::modulos::banco::ddl::{self, Dialeto};
use aura_fetch::modulos::banco::modelo::{
    Coluna, Diagrama, Indice, Ligacao, Regra, Tabela, TipoUsuario,
};
use aura_fetch::modulos::banco::{catalogo, edicao};
use aylis::core::providers::{DatabaseProvider, DbDriver, DbSettings, DbTls};
use aylis::db::{Db, DbPool};

/// O banco descartável (nunca um que já existia).
const DESCARTAVEL: &str = "aurafetch_ddl_teste";

// #region Auxiliares
struct Alvo {
    host: String,
    porta: u16,
    usuario: String,
    senha: String,
    banco: String,
}

// O endereço do servidor a partir da URL do ambiente
fn alvo() -> Option<Alvo> {
    let url = std::env::var("AURAFETCH_PG_ADMIN").ok()?;
    let resto = url
        .strip_prefix("postgres://")
        .or_else(|| url.strip_prefix("postgresql://"))?;
    let (credencial, endereco) = resto.rsplit_once('@')?;
    let (usuario, senha) = credencial.split_once(':').unwrap_or((credencial, ""));
    let (host_porta, banco) = endereco.split_once('/')?;
    let (host, porta) = host_porta.rsplit_once(':').unwrap_or((host_porta, "5432"));
    Some(Alvo {
        host: host.into(),
        porta: porta.parse().ok()?,
        usuario: usuario.into(),
        senha: senha.into(),
        banco: banco.split('?').next()?.into(),
    })
}

// Uma conexão com escrita (só para criar/apagar o descartável e rodar o DDL nele)
fn conectar_escrita(a: &Alvo, banco: &str) -> Db {
    let driver: Arc<dyn DbDriver> = aylis::db::PostgresDriver::default()
        .driver()
        .expect("driver");
    let alvo = DbSettings {
        host: a.host.clone(),
        port: a.porta,
        database: banco.into(),
        user: a.usuario.clone(),
        password: a.senha.clone(),
        tls: DbTls::Auto,
        connect_timeout: Duration::from_secs(8),
        statement_timeout: Duration::from_secs(60),
        application: "AuraFetch (teste do DDL)".into(),
        ..DbSettings::default()
    };
    let pool = DbPool::new(
        driver,
        alvo,
        aylis::db::DbPoolSettings {
            name: "teste-ddl".into(),
            size: 1,
            ..Default::default()
        },
    );
    let db = pool.connect().expect("conectar");
    db.set_quiet(true);
    db
}

// A conexão só leitura do app para o descartável
fn conexao_app(a: &Alvo) -> Conexao {
    Conexao {
        tipo: TipoBanco::Postgres,
        host: a.host.clone(),
        porta: a.porta,
        banco: DESCARTAVEL.into(),
        usuario: a.usuario.clone(),
        lembrar_senha: false,
    }
}

// Apaga o descartável no fim (mesmo se o teste falhar)
struct Limpeza<'a>(&'a Alvo);
impl Drop for Limpeza<'_> {
    fn drop(&mut self) {
        let admin = conectar_escrita(self.0, &self.0.banco);
        let _ = admin.execute(
            &format!("DROP DATABASE IF EXISTS {DESCARTAVEL} WITH (FORCE)"),
            &[],
        );
        let _ = admin.execute(
            &format!("DROP DATABASE IF EXISTS {DESCARTAVEL}_2 WITH (FORCE)"),
            &[],
        );
    }
}

// Um valor de texto da primeira linha
fn texto(db: &Db, sql: &str) -> String {
    let linhas = db.query(sql, &[]).expect(sql);
    let valor = linhas
        .first()
        .and_then(|l| l.values().first().cloned())
        .expect("um valor");
    <String as aylis::db::FromDb>::from_db(&valor).unwrap_or_default()
}

// Os comandos do script, separados nos `;` fora de aspas
fn comandos(sql: &str) -> Vec<String> {
    let mut lista = Vec::new();
    let mut atual = String::new();
    let mut aspas: Option<char> = None;
    for linha in sql.lines().filter(|l| !l.trim_start().starts_with("--")) {
        for c in linha.chars() {
            match (aspas, c) {
                (Some(a), _) if a == c => aspas = None,
                (None, '\'' | '"') => aspas = Some(c),
                (None, ';') => {
                    lista.push(std::mem::take(&mut atual).trim().to_string());
                    continue;
                }
                _ => {}
            }
            atual.push(c);
        }
        atual.push('\n');
    }
    lista.retain(|c| !c.is_empty());
    lista
}

// Um diagrama desenhado com o que costuma quebrar DDL: schemas, nomes com espaço, acento e
// palavra reservada, default com espaço, FK composta e entre schemas, comentário com aspas
fn diagrama_dificil() -> Diagrama {
    let mut d = Diagrama {
        nome: "teste ddl".into(),
        ..Default::default()
    };
    edicao::aplicar(&mut d, None, "cadastro.lote", "id serial pk\nnome varchar(80) unique # O nome do 'lote'\nsituacao text default 'em aberto'").unwrap();
    edicao::aplicar(
        &mut d,
        None,
        "\"Tabela Com Espaço\"",
        "a int pk\nb int pk\n\"coluna ção\" text\n\"user\" text default 'x y'",
    )
    .unwrap();
    edicao::aplicar(
        &mut d,
        None,
        "public.animal",
        "id serial pk\nlote_id integer null -> cadastro.lote.id\nem timestamp with time zone default now()\npeso numeric(8, 2) default 0\npar_a int null\npar_b int null\ndobro numeric(10, 2) null generated (peso * 2)\ncodigo bigint identity always start 100 increment 5\nordem integer null identity",
    )
    .unwrap();
    d.ligacoes.push(Ligacao {
        nome: "animal_par_fk".into(),
        de: "public.animal".into(),
        de_colunas: vec!["par_a".into(), "par_b".into()],
        para: "Tabela Com Espaço".into(),
        para_colunas: vec!["a".into(), "b".into()],
        inferida: false,
        ..Default::default()
    });
    // Enum, domínio, CHECK, índice e ON DELETE CASCADE (o DDL tem de criar os tipos antes)
    d.tipos = vec![
        TipoUsuario {
            schema: "cadastro".into(),
            nome: "tipo_animal".into(),
            tipo: "enum".into(),
            valores: vec!["bovino".into(), "d'água".into()],
            ..Default::default()
        },
        TipoUsuario {
            schema: "public".into(),
            nome: "positivo".into(),
            tipo: "dominio".into(),
            base: "numeric(8,2)".into(),
            regra: "CHECK ((VALUE > (0)::numeric))".into(),
            ..Default::default()
        },
    ];
    let animal = d.tabela_mut("public.animal").unwrap();
    animal.colunas.push(Coluna {
        nome: "tipo".into(),
        tipo: "cadastro.tipo_animal".into(),
        nulo: true,
        padrao: "'bovino'::cadastro.tipo_animal".into(),
        ..Default::default()
    });
    animal.colunas.push(Coluna {
        nome: "area".into(),
        tipo: "positivo".into(),
        nulo: true,
        ..Default::default()
    });
    animal.regras.push(Regra {
        nome: "animal_peso_check".into(),
        expressao: "(peso >= (0)::numeric)".into(),
        ..Default::default()
    });
    animal.indices.push(Indice {
        nome: "animal_lote_idx".into(),
        colunas: vec!["lote_id".into()],
        ..Default::default()
    });
    d.ligacoes[0].ao_excluir = "CASCADE".into();
    let _ = Tabela::default();
    d
}
// #endregion

// #region Teste
#[test]
fn ddl_roda_no_postgres_e_o_catalogo_le_de_volta() {
    let Some(a) = alvo() else {
        eprintln!("AURAFETCH_PG_ADMIN não definida: teste do DDL num Postgres pulado");
        return;
    };
    let admin = conectar_escrita(&a, &a.banco);
    let _ = admin.execute(
        &format!("DROP DATABASE IF EXISTS {DESCARTAVEL} WITH (FORCE)"),
        &[],
    );
    admin
        .execute(&format!("CREATE DATABASE {DESCARTAVEL}"), &[])
        .expect("criar o banco descartável (o usuário pode criar bancos?)");
    let _limpeza = Limpeza(&a);

    // 1. O DDL do diagrama roda inteiro num banco vazio
    let original = diagrama_dificil();
    let sql = ddl::gerar(&original, Dialeto::Postgres);
    eprintln!("--- DDL ---\n{sql}");
    let escrita = conectar_escrita(&a, DESCARTAVEL);
    for comando in comandos(&sql) {
        escrita
            .execute(&comando, &[])
            .unwrap_or_else(|e| panic!("o DDL não rodou: {e}\n{comando}"));
    }
    // Dois animais: a identidade anda (100, 105) e o próximo DDL tem de continuar depois
    escrita
        .execute("INSERT INTO public.animal (peso) VALUES (1), (2)", &[])
        .expect("inserir animais");

    // 1b. O que só vem do catálogo (QA r8): calculadas com funções IMMUTABLE do PG, CASE, ~ e ^,
    // índice com INCLUDE e WITH, e uma view
    for c in [
        r"CREATE TABLE public.ge (id int PRIMARY KEY, x text, a int, n numeric, e_fun text GENERATED ALWAYS AS (initcap(x)) STORED, e_bs text GENERATED ALWAYS AS (replace(x, '\', '/')) STORED, e_til int GENERATED ALWAYS AS (~ a) STORED, e_pow numeric GENERATED ALWAYS AS (n ^ 2) STORED, e_case text GENERATED ALWAYS AS (CASE WHEN a > 0 THEN 'p' ELSE 'n' END) STORED)",
        "CREATE INDEX ge_inc ON public.ge (a) INCLUDE (x) WITH (fillfactor = 70)",
        "CREATE UNIQUE INDEX ge_uinc ON public.ge (lower(x)) INCLUDE (a) WHERE (a > 0)",
        "CREATE VIEW public.vw_ge AS SELECT id FROM public.ge",
    ] {
        escrita
            .execute(c, &[])
            .unwrap_or_else(|e| panic!("{e}\n{c}"));
    }

    // 2. O app lê de volta (só leitura) o mesmo desenho: tabelas, schemas, FKs, defaults
    let conexao = conexao_app(&a);
    let db = conexao.conectar(&a.senha).expect("conectar só leitura");
    assert_eq!(
        texto(&db, "SHOW default_transaction_read_only"),
        "on",
        "a sessão do app é só leitura no servidor"
    );
    assert!(
        db.execute("CREATE TABLE nao_deveria (id int)", &[])
            .is_err(),
        "o servidor recusa escrita"
    );
    let lido = catalogo::ler(&db, TipoBanco::Postgres, DESCARTAVEL).expect("ler o catálogo");
    let mut ids: Vec<String> = lido.tabelas.iter().map(Tabela::id).collect();
    ids.sort();
    assert_eq!(
        ids,
        [
            "cadastro.lote",
            "public.Tabela Com Espaço",
            "public.animal",
            "public.ge",
            "public.vw_ge"
        ]
    );
    let schemas: std::collections::BTreeSet<_> =
        lido.tabelas.iter().map(|t| t.schema.as_str()).collect();
    assert_eq!(schemas.len(), 2, "schemas múltiplos");
    let lote = lido.tabela("cadastro.lote").unwrap();
    assert!(
        lote.coluna("situacao")
            .unwrap()
            .padrao
            .contains("'em aberto'"),
        "default com espaço chegou ao banco"
    );
    assert_eq!(lote.coluna("nome").unwrap().comentario, "O nome do 'lote'");
    let estranha = lido.tabela("public.Tabela Com Espaço").unwrap();
    assert!(estranha.coluna("coluna ção").is_some() && estranha.coluna("user").is_some());
    assert_eq!(
        lido.ligacoes.len(),
        2,
        "a FK simples entre schemas e a composta: {:?}",
        lido.ligacoes
    );
    assert!(lido.ligacoes.iter().any(|l| l.de_colunas.len() == 2));
    assert!(
        lido.ligacoes
            .iter()
            .any(|l| l.para == "cadastro.lote" && l.ao_excluir == "CASCADE"),
        "ON DELETE CASCADE voltou: {:?}",
        lido.ligacoes
    );
    let animal = lido.tabela("public.animal").unwrap();
    assert_eq!(
        animal
            .regras
            .iter()
            .map(|r| r.nome.as_str())
            .collect::<Vec<_>>(),
        ["animal_peso_check"]
    );
    assert_eq!(animal.indices.len(), 1);
    // Calculada e identidade: lidas como tal, e não como DEFAULT
    let dobro = animal.coluna("dobro").unwrap();
    assert!(
        dobro.padrao.is_empty() && dobro.gerada.contains("peso"),
        "{dobro:?}"
    );
    assert_eq!(animal.coluna("codigo").unwrap().identidade, "ALWAYS");
    let codigo = animal.coluna("codigo").unwrap();
    assert_eq!(
        (codigo.seq_inicio, codigo.seq_passo, codigo.seq_atual),
        (Some(100), Some(5), Some(105)),
        "START, INCREMENT e o último valor"
    );
    assert_eq!(animal.coluna("ordem").unwrap().identidade, "BY DEFAULT");
    assert!(animal.coluna("codigo").unwrap().padrao.is_empty());
    let my = ddl::gerar(&lido, Dialeto::Mysql);
    assert!(
        my.contains("GENERATED ALWAYS AS (") && my.contains(") STORED"),
        "{my}"
    );
    assert_eq!(animal.indices[0].colunas, ["lote_id"]);
    let mut tipos: Vec<(String, String)> = lido
        .tipos
        .iter()
        .map(|t| (t.nome.clone(), t.tipo.clone()))
        .collect();
    tipos.sort();
    assert_eq!(
        tipos,
        [
            ("positivo".to_string(), "dominio".to_string()),
            ("tipo_animal".to_string(), "enum".to_string())
        ]
    );
    assert_eq!(
        lido.tipos
            .iter()
            .find(|t| t.tipo == "enum")
            .unwrap()
            .valores,
        ["bovino", "d'água"]
    );

    // O DDL do que foi LIDO roda num segundo banco vazio (tipos antes das tabelas)
    let sql_lido = ddl::gerar(&lido, Dialeto::Postgres);
    let _ = escrita.execute(
        &format!("DROP DATABASE IF EXISTS {DESCARTAVEL}_2 WITH (FORCE)"),
        &[],
    );
    admin
        .execute(&format!("CREATE DATABASE {DESCARTAVEL}_2"), &[])
        .expect("segundo banco");
    let segundo = conectar_escrita(&a, &format!("{DESCARTAVEL}_2"));
    let rodou: Result<(), String> = comandos(&sql_lido).iter().try_for_each(|c| {
        segundo
            .execute(c, &[])
            .map(|_| ())
            .map_err(|e| format!("{e}\n{c}"))
    });
    drop(segundo);
    rodou.unwrap_or_else(|e| {
        panic!("o DDL do banco lido não rodou num banco vazio: {e}\n{sql_lido}")
    });
    assert!(
        sql_lido.contains("GENERATED ALWAYS AS IDENTITY (START WITH 100 INCREMENT BY 5)"),
        "{sql_lido}"
    );
    // Nada rebaixado em silêncio: o único aviso é o da view
    assert!(
        !sql_lido.contains("recusad") && !sql_lido.contains("não gerado"),
        "{sql_lido}"
    );
    assert!(
        sql_lido.contains("public.vw_ge: é uma view e não entra no DDL"),
        "{sql_lido}"
    );
    // O catálogo do segundo banco é o mesmo do primeiro (calculadas e índices)
    let conexao2 = Conexao {
        banco: format!("{DESCARTAVEL}_2"),
        ..conexao_app(&a)
    };
    let relido = catalogo::ler(
        &conexao2.conectar(&a.senha).expect("ler o segundo"),
        TipoBanco::Postgres,
        "2",
    )
    .expect("catálogo 2");
    let (ge1, ge2) = (
        lido.tabela("public.ge").unwrap(),
        relido.tabela("public.ge").unwrap(),
    );
    for c in ["e_fun", "e_bs", "e_til", "e_pow", "e_case"] {
        let (g1, g2) = (
            &ge1.coluna(c).unwrap().gerada,
            &ge2.coluna(c).unwrap().gerada,
        );
        assert!(!g1.is_empty() && g1 == g2, "{c}: {g1} / {g2}");
    }
    let defs = |t: &aura_fetch::modulos::banco::modelo::Tabela| {
        t.indices
            .iter()
            .map(|i| (i.nome.clone(), i.definicao.clone(), i.colunas.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(defs(ge1), defs(ge2));
    assert!(
        ge2.indices
            .iter()
            .any(|i| i.definicao.contains("INCLUDE (x)") && i.definicao.contains("fillfactor")),
        "{:?}",
        ge2.indices
    );
    let segundo = conectar_escrita(&a, &format!("{DESCARTAVEL}_2"));
    let novo = texto(
        &segundo,
        "INSERT INTO public.animal (peso) VALUES (3) RETURNING codigo::text",
    );
    drop(segundo);
    assert_eq!(
        novo, "110",
        "o próximo id continua depois dos que já existem"
    );

    // 3. Ida e volta no editor sobre o que veio do banco: nada muda
    for t in &lido.tabelas {
        let mut d = lido.clone();
        let id = t.id();
        let (nome, campos) = (
            edicao::nome_para_texto(&d, &id),
            edicao::para_texto(&d, &id),
        );
        edicao::aplicar(&mut d, Some(&id), &nome, &campos).unwrap();
        assert_eq!(d, lido, "Aplicar sem mudança alterou {id}");
    }

    // 3b. Leitura abandonada: a sessão do app é encerrada no servidor (pg_stat_activity)
    let abandonada = conexao.conectar(&a.senha).expect("outra sessão");
    let id = aura_fetch::modulos::banco::conexao::id_da_sessao(&abandonada, TipoBanco::Postgres)
        .expect("pid");
    let viva = |pid: i64| {
        texto(
            &escrita,
            &format!("SELECT count(*)::text FROM pg_stat_activity WHERE pid = {pid}"),
        )
    };
    assert_eq!(viva(id), "1");
    aura_fetch::modulos::banco::conexao::encerrar_sessao(&conexao, &a.senha, id).expect("encerrar");
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(
        viva(id),
        "0",
        "a sessão abandonada não ficou aberta no servidor"
    );
    drop(abandonada);

    // 3c. MySQL e SQL Server apontados para a porta do Postgres: protocolo errado, não senha
    for tipo in [TipoBanco::Mysql, TipoBanco::Sqlserver] {
        let errado = Conexao {
            tipo,
            ..conexao.clone()
        };
        let inicio = std::time::Instant::now();
        let e = errado.conectar("qualquer").err().expect("não conecta");
        assert!(
            (e.contains("fechou a conexão") || e.contains("não se apresentou como MySQL"))
                && !e.contains("senha"),
            "{tipo:?}: {e}"
        );
        assert!(
            inicio.elapsed() < Duration::from_secs(12),
            "{tipo:?} levou {:?} para falhar",
            inicio.elapsed()
        );
    }

    // 4. Queda da conexão no meio: o servidor derruba a sessão do app; a leitura dá erro claro
    let pid = texto(&db, "SELECT pg_backend_pid()::text");
    escrita
        .execute(&format!("SELECT pg_terminate_backend({pid})"), &[])
        .expect("derrubar a sessão");
    std::thread::sleep(Duration::from_millis(300));
    let erro = catalogo::ler(&db, TipoBanco::Postgres, DESCARTAVEL).expect_err("a conexão caiu");
    assert!(
        erro.contains("caiu no meio da leitura")
            && erro.contains("leia de novo")
            && !erro.contains("SELECT"),
        "{erro}"
    );
    eprintln!("queda da conexão: {erro}");
}
// #endregion
