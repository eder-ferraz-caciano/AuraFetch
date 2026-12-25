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
use aura_fetch::modulos::banco::modelo::{Coluna, Diagrama, Ligacao, Tabela};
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
    let resto = url.strip_prefix("postgres://").or_else(|| url.strip_prefix("postgresql://"))?;
    let (credencial, endereco) = resto.rsplit_once('@')?;
    let (usuario, senha) = credencial.split_once(':').unwrap_or((credencial, ""));
    let (host_porta, banco) = endereco.split_once('/')?;
    let (host, porta) = host_porta.rsplit_once(':').unwrap_or((host_porta, "5432"));
    Some(Alvo { host: host.into(), porta: porta.parse().ok()?, usuario: usuario.into(), senha: senha.into(), banco: banco.split('?').next()?.into() })
}

// Uma conexão com escrita (só para criar/apagar o descartável e rodar o DDL nele)
fn conectar_escrita(a: &Alvo, banco: &str) -> Db {
    let driver: Arc<dyn DbDriver> = aylis::db::PostgresDriver::default().driver().expect("driver");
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
    let pool = DbPool::new(driver, alvo, aylis::db::DbPoolSettings { name: "teste-ddl".into(), size: 1, ..Default::default() });
    let db = pool.connect().expect("conectar");
    db.set_quiet(true);
    db
}

// A conexão só leitura do app para o descartável
fn conexao_app(a: &Alvo) -> Conexao {
    Conexao { tipo: TipoBanco::Postgres, host: a.host.clone(), porta: a.porta, banco: DESCARTAVEL.into(), usuario: a.usuario.clone(), lembrar_senha: false }
}

// Apaga o descartável no fim (mesmo se o teste falhar)
struct Limpeza<'a>(&'a Alvo);
impl Drop for Limpeza<'_> {
    fn drop(&mut self) {
        let admin = conectar_escrita(self.0, &self.0.banco);
        let _ = admin.execute(&format!("DROP DATABASE IF EXISTS {DESCARTAVEL} WITH (FORCE)"), &[]);
    }
}

// Um valor de texto da primeira linha
fn texto(db: &Db, sql: &str) -> String {
    let linhas = db.query(sql, &[]).expect(sql);
    let valor = linhas.first().and_then(|l| l.values().first().cloned()).expect("um valor");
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
    let mut d = Diagrama { nome: "teste ddl".into(), ..Default::default() };
    edicao::aplicar(&mut d, None, "cadastro.lote", "id serial pk\nnome varchar(80) unique # O nome do 'lote'\nsituacao text default 'em aberto'").unwrap();
    edicao::aplicar(&mut d, None, "\"Tabela Com Espaço\"", "a int pk\nb int pk\n\"coluna ção\" text\n\"user\" text default 'x y'").unwrap();
    edicao::aplicar(
        &mut d,
        None,
        "public.animal",
        "id serial pk\nlote_id integer null -> cadastro.lote.id\nem timestamp with time zone default now()\npeso numeric(8, 2) default 0\npar_a int null\npar_b int null",
    )
    .unwrap();
    d.ligacoes.push(Ligacao {
        nome: "animal_par_fk".into(),
        de: "public.animal".into(),
        de_colunas: vec!["par_a".into(), "par_b".into()],
        para: "Tabela Com Espaço".into(),
        para_colunas: vec!["a".into(), "b".into()],
        inferida: false,
    });
    let _ = (Coluna::default(), Tabela::default());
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
    let _ = admin.execute(&format!("DROP DATABASE IF EXISTS {DESCARTAVEL} WITH (FORCE)"), &[]);
    admin.execute(&format!("CREATE DATABASE {DESCARTAVEL}"), &[]).expect("criar o banco descartável (o usuário pode criar bancos?)");
    let _limpeza = Limpeza(&a);

    // 1. O DDL do diagrama roda inteiro num banco vazio
    let original = diagrama_dificil();
    let sql = ddl::gerar(&original, Dialeto::Postgres);
    eprintln!("--- DDL ---\n{sql}");
    let escrita = conectar_escrita(&a, DESCARTAVEL);
    for comando in comandos(&sql) {
        escrita.execute(&comando, &[]).unwrap_or_else(|e| panic!("o DDL não rodou: {e}\n{comando}"));
    }

    // 2. O app lê de volta (só leitura) o mesmo desenho: tabelas, schemas, FKs, defaults
    let conexao = conexao_app(&a);
    let db = conexao.conectar(&a.senha).expect("conectar só leitura");
    assert_eq!(texto(&db, "SHOW default_transaction_read_only"), "on", "a sessão do app é só leitura no servidor");
    assert!(db.execute("CREATE TABLE nao_deveria (id int)", &[]).is_err(), "o servidor recusa escrita");
    let lido = catalogo::ler(&db, TipoBanco::Postgres, DESCARTAVEL).expect("ler o catálogo");
    let mut ids: Vec<String> = lido.tabelas.iter().map(Tabela::id).collect();
    ids.sort();
    assert_eq!(ids, ["cadastro.lote", "public.Tabela Com Espaço", "public.animal"]);
    let schemas: std::collections::BTreeSet<_> = lido.tabelas.iter().map(|t| t.schema.as_str()).collect();
    assert_eq!(schemas.len(), 2, "schemas múltiplos");
    let lote = lido.tabela("cadastro.lote").unwrap();
    assert!(lote.coluna("situacao").unwrap().padrao.contains("'em aberto'"), "default com espaço chegou ao banco");
    assert_eq!(lote.coluna("nome").unwrap().comentario, "O nome do 'lote'");
    let estranha = lido.tabela("public.Tabela Com Espaço").unwrap();
    assert!(estranha.coluna("coluna ção").is_some() && estranha.coluna("user").is_some());
    assert_eq!(lido.ligacoes.len(), 2, "a FK simples entre schemas e a composta: {:?}", lido.ligacoes);
    assert!(lido.ligacoes.iter().any(|l| l.de_colunas.len() == 2));
    assert!(lido.ligacoes.iter().any(|l| l.para == "cadastro.lote"));

    // 3. Ida e volta no editor sobre o que veio do banco: nada muda
    for t in &lido.tabelas {
        let mut d = lido.clone();
        let id = t.id();
        let (nome, campos) = (edicao::nome_para_texto(&d, &id), edicao::para_texto(&d, &id));
        edicao::aplicar(&mut d, Some(&id), &nome, &campos).unwrap();
        assert_eq!(d, lido, "Aplicar sem mudança alterou {id}");
    }

    // 4. Queda da conexão no meio: o servidor derruba a sessão do app; a leitura dá erro claro
    let pid = texto(&db, "SELECT pg_backend_pid()::text");
    escrita.execute(&format!("SELECT pg_terminate_backend({pid})"), &[]).expect("derrubar a sessão");
    std::thread::sleep(Duration::from_millis(300));
    let erro = catalogo::ler(&db, TipoBanco::Postgres, DESCARTAVEL).expect_err("a conexão caiu");
    assert!(erro.contains("leia de novo") && !erro.contains("diagrama:") && !erro.contains("SELECT"), "{erro}");
    eprintln!("queda da conexão: {erro}");
}
// #endregion
