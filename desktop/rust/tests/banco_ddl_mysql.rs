//! O DDL MySQL gerado pelo AuraFetch roda num MySQL 8 de verdade, e o leitor MySQL do app lê
//! de volta o mesmo desenho. Usa bancos DESCARTÁVEIS (`aurafetch_ddl_my*`), criados e apagados
//! aqui; nenhum banco existente é tocado.
//!
//! Roda só com `AURAFETCH_MYSQL_ADMIN=mysql://usuario:senha@host:porta/banco_qualquer` (um
//! usuário que possa criar bancos); sem ela, passa vazio.

use std::sync::Arc;
use std::time::Duration;

use aura_fetch::modulos::banco::conexao::{Conexao, TipoBanco};
use aura_fetch::modulos::banco::ddl::{self, Dialeto};
use aura_fetch::modulos::banco::modelo::{Coluna, Diagrama, Ligacao, Regra, TipoUsuario};
use aura_fetch::modulos::banco::{catalogo, edicao};
use aylis::core::providers::{DatabaseProvider, DbDriver, DbSettings, DbTls};
use aylis::db::{Db, DbPool};

const DESCARTAVEL: &str = "aurafetch_ddl_my";

// #region Auxiliares
struct Alvo {
    host: String,
    porta: u16,
    usuario: String,
    senha: String,
}

// O endereço do servidor a partir da URL do ambiente
fn alvo() -> Option<Alvo> {
    let url = std::env::var("AURAFETCH_MYSQL_ADMIN").ok()?;
    let resto = url.strip_prefix("mysql://")?;
    let (credencial, endereco) = resto.rsplit_once('@')?;
    let (usuario, senha) = credencial.split_once(':').unwrap_or((credencial, ""));
    let host_porta = endereco.split('/').next()?;
    let (host, porta) = host_porta.rsplit_once(':').unwrap_or((host_porta, "3306"));
    Some(Alvo {
        host: host.into(),
        porta: porta.parse().ok()?,
        usuario: usuario.into(),
        senha: senha.into(),
    })
}

// Uma conexão com escrita (só para criar/apagar o descartável e rodar o DDL nele)
fn conectar_escrita(a: &Alvo, banco: &str) -> Db {
    let driver: Arc<dyn DbDriver> = aylis::db::MySqlDriver::default().driver().expect("driver");
    let alvo = DbSettings {
        host: a.host.clone(),
        port: a.porta,
        database: banco.into(),
        user: a.usuario.clone(),
        password: a.senha.clone(),
        tls: DbTls::Auto,
        connect_timeout: Duration::from_secs(8),
        statement_timeout: Duration::from_secs(60),
        application: "AuraFetch (teste do DDL MySQL)".into(),
        ..DbSettings::default()
    };
    let pool = DbPool::new(
        driver,
        alvo,
        aylis::db::DbPoolSettings {
            name: "teste-ddl-my".into(),
            size: 1,
            ..Default::default()
        },
    );
    let db = pool.connect().expect("conectar");
    db.set_quiet(true);
    db
}

// A conexão só leitura do app
fn conexao_app(a: &Alvo, banco: &str) -> Conexao {
    Conexao {
        tipo: TipoBanco::Mysql,
        host: a.host.clone(),
        porta: a.porta,
        banco: banco.into(),
        usuario: a.usuario.clone(),
        lembrar_senha: false,
    }
}

// Apaga os descartáveis no fim (mesmo se o teste falhar)
struct Limpeza<'a>(&'a Alvo, &'static str);
impl Drop for Limpeza<'_> {
    fn drop(&mut self) {
        let admin = conectar_escrita(self.0, "mysql");
        let _ = admin.execute(&format!("DROP DATABASE IF EXISTS {}", self.1), &[]);
    }
}

fn criar<'a>(a: &'a Alvo, banco: &'static str) -> Limpeza<'a> {
    let admin = conectar_escrita(a, "mysql");
    let _ = admin.execute(&format!("DROP DATABASE IF EXISTS {banco}"), &[]);
    admin
        .execute(&format!("CREATE DATABASE {banco}"), &[])
        .expect("criar o banco descartável");
    Limpeza(a, banco)
}

fn texto(db: &Db, sql: &str) -> String {
    let linhas = db.query(sql, &[]).expect(sql);
    let valor = linhas
        .first()
        .and_then(|l| l.values().first().cloned())
        .expect("um valor");
    <String as aylis::db::FromDb>::from_db(&valor).unwrap_or_default()
}

// Os comandos do script, separados nos `;` fora de aspas e comentários
fn comandos(sql: &str) -> Vec<String> {
    aura_fetch::modulos::banco::seguro::dividir(sql)
        .into_iter()
        .map(|(i, f)| sql[i..f].trim_end_matches(';').to_string())
        .collect()
}

// Roda o script inteiro (o erro diz o comando)
fn rodar(db: &Db, sql: &str) {
    for comando in comandos(sql) {
        db.execute(&comando, &[])
            .unwrap_or_else(|e| panic!("o MySQL recusou: {e}\n{comando}\n--- script ---\n{sql}"));
    }
}

// Um desenho do Postgres com o que o MySQL não tem igual: enum, domínio, array, serial,
// identidade, calculada, CHECK, FK com CASCADE, numeric sem limite, varchar enorme, defaults
// e PK em text
fn diagrama_pg() -> Diagrama {
    let mut d = Diagrama {
        nome: "teste ddl mysql".into(),
        origem: "postgres".into(),
        ..Default::default()
    };
    edicao::aplicar(&mut d, None, "lote", "id serial pk\nnome varchar(80) unique # O nome do 'lote'\nsituacao text default 'em aberto'").unwrap();
    // Os DEFAULT da r8: || vira CONCAT, now()::text em texto, a barra literal do Postgres
    edicao::aplicar(
        &mut d,
        None,
        "textos",
        r"id int pk
c1 text default 'x' || 'y'
c2 text default now()::text
c3 text default upper('\x')
c4 varchar(10) default 'a\b'",
    )
    .unwrap();
    edicao::aplicar(
        &mut d,
        None,
        "codigo",
        "sigla text pk\ndescricao varchar(20000)",
    )
    .unwrap();
    edicao::aplicar(
        &mut d,
        None,
        "animal",
        "id bigint identity always start 100 increment 1 pk\nlote_id integer null -> lote.id\nem timestamp with time zone default now()\ndia date default CURRENT_DATE\npeso numeric default 0\npreco numeric(10, 2) default 1.5\nqtd integer default 2\ntotal numeric(12, 2) null generated (preco * qtd)\nmetade integer null generated (qtd / 2)\nativo boolean default true\nobs text default 'it''s'\ntags text[] default '{}'::text[]\nuid uuid default gen_random_uuid()",
    )
    .unwrap();
    d.tipos = vec![
        TipoUsuario {
            schema: "public".into(),
            nome: "tipo_animal".into(),
            tipo: "enum".into(),
            valores: vec!["bovino".into(), "d'água".into(), "barra\\".into()],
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
    let animal = d.tabela_mut("animal").unwrap();
    animal.colunas.push(Coluna {
        nome: "tipo".into(),
        tipo: "tipo_animal".into(),
        nulo: true,
        padrao: "'bovino'::tipo_animal".into(),
        ..Default::default()
    });
    animal.colunas.push(Coluna {
        nome: "area".into(),
        tipo: "positivo".into(),
        nulo: true,
        ..Default::default()
    });
    animal.regras.push(Regra {
        nome: "animal_qtd_check".into(),
        expressao: "(qtd >= 0)".into(),
        ..Default::default()
    });
    animal.comentario = "Os animais \\ do lote".into();
    d.ligacoes = vec![Ligacao {
        nome: "animal_lote_fk".into(),
        de: "animal".into(),
        de_colunas: vec!["lote_id".into()],
        para: "lote".into(),
        para_colunas: vec!["id".into()],
        ao_excluir: "CASCADE".into(),
        ..Default::default()
    }];
    d
}
// #endregion

// #region Testes
#[test]
fn ddl_roda_no_mysql_e_o_catalogo_le_de_volta() {
    let Some(a) = alvo() else {
        eprintln!("AURAFETCH_MYSQL_ADMIN não definida: teste do DDL num MySQL pulado");
        return;
    };
    let _limpeza = criar(&a, DESCARTAVEL);

    // 1. O DDL MySQL do desenho do Postgres roda inteiro num banco vazio
    let original = diagrama_pg();
    let sql = ddl::gerar(&original, Dialeto::Mysql);
    eprintln!("--- DDL ---\n{sql}");
    let escrita = conectar_escrita(&a, DESCARTAVEL);
    rodar(&escrita, &sql);
    escrita
        .execute("INSERT INTO lote (nome) VALUES ('um')", &[])
        .expect("lote");
    escrita
        .execute(
            "INSERT INTO animal (lote_id, qtd, preco, area) VALUES (1, 5, 2.00, 3)",
            &[],
        )
        .expect("animal");
    escrita
        .execute("INSERT INTO textos (id) VALUES (1)", &[])
        .expect("textos");
    assert_eq!(
        texto(&escrita, "SELECT c1 FROM textos"),
        "xy",
        "|| virou CONCAT"
    );
    assert!(
        texto(&escrita, "SELECT c2 FROM textos").starts_with("20"),
        "now()::text em TEXT"
    );
    assert_eq!(
        texto(&escrita, "SELECT c3 FROM textos"),
        r"\X",
        "a barra do Postgres ficou"
    );
    assert_eq!(texto(&escrita, "SELECT c4 FROM textos"), r"a\b");
    // A identidade começa no START; a calculada inteira corta as casas (5 DIV 2 = 2)
    assert_eq!(
        texto(&escrita, "SELECT CAST(id AS CHAR) FROM animal"),
        "100"
    );
    assert_eq!(
        texto(&escrita, "SELECT CAST(metade AS CHAR) FROM animal"),
        "2"
    );
    assert_eq!(
        texto(&escrita, "SELECT CAST(total AS CHAR) FROM animal"),
        "10.00"
    );
    assert_eq!(texto(&escrita, "SELECT obs FROM animal"), "it's");
    assert_eq!(texto(&escrita, "SELECT tipo FROM animal"), "bovino");
    // O CHECK do domínio e o da tabela valem
    assert!(
        escrita
            .execute("INSERT INTO animal (area) VALUES (-1)", &[])
            .is_err(),
        "CHECK do domínio"
    );
    assert!(
        escrita
            .execute("INSERT INTO animal (qtd) VALUES (-1)", &[])
            .is_err(),
        "CHECK da tabela"
    );
    assert!(
        escrita
            .execute("INSERT INTO animal (tipo) VALUES ('suino')", &[])
            .is_err(),
        "ENUM"
    );
    // O CASCADE apaga o animal junto com o lote
    escrita
        .execute("DELETE FROM lote", &[])
        .expect("apagar lote");
    assert_eq!(
        texto(&escrita, "SELECT CAST(COUNT(*) AS CHAR) FROM animal"),
        "0"
    );

    // 2. O app lê de volta (só leitura)
    let conexao = conexao_app(&a, DESCARTAVEL);
    let db = conexao.conectar(&a.senha).expect("conectar só leitura");
    assert!(
        db.execute("CREATE TABLE nao_deveria (id int)", &[])
            .is_err(),
        "a sessão do app é só leitura"
    );
    let lido = catalogo::ler(&db, TipoBanco::Mysql, DESCARTAVEL).expect("ler o catálogo");
    let mut nomes: Vec<&str> = lido.tabelas.iter().map(|t| t.nome.as_str()).collect();
    nomes.sort();
    assert_eq!(nomes, ["animal", "codigo", "lote", "textos"]);
    let animal = lido
        .tabela(
            &lido
                .tabelas
                .iter()
                .find(|t| t.nome == "animal")
                .unwrap()
                .id(),
        )
        .unwrap();
    assert!(
        animal.coluna("total").unwrap().gerada.contains("preco"),
        "{:?}",
        animal.coluna("total")
    );
    assert!(
        animal
            .coluna("metade")
            .unwrap()
            .gerada
            .contains("qtd DIV 2"),
        "{:?}",
        animal.coluna("metade")
    );
    assert!(
        !animal.coluna("id").unwrap().identidade.is_empty()
            || animal.coluna("id").unwrap().tipo.contains("serial"),
        "{:?}",
        animal.coluna("id")
    );
    assert!(
        animal
            .coluna("tipo")
            .unwrap()
            .tipo
            .to_lowercase()
            .starts_with("enum("),
        "{:?}",
        animal.coluna("tipo")
    );
    assert!(
        animal.regras.iter().any(|r| r.nome == "animal_qtd_check"),
        "{:?}",
        animal.regras
    );
    assert!(
        lido.ligacoes
            .iter()
            .any(|l| l.ao_excluir == "CASCADE" && l.de_colunas == ["lote_id"]),
        "{:?}",
        lido.ligacoes
    );
    assert_eq!(animal.comentario, "Os animais \\ do lote");
    let lote = lido.tabelas.iter().find(|t| t.nome == "lote").unwrap();
    assert_eq!(lote.coluna("nome").unwrap().comentario, "O nome do 'lote'");
    assert!(
        lote.coluna("situacao")
            .unwrap()
            .padrao
            .contains("em aberto"),
        "{:?}",
        lote.coluna("situacao")
    );
    let codigo = lido.tabelas.iter().find(|t| t.nome == "codigo").unwrap();
    assert!(codigo.coluna("sigla").unwrap().pk);

    // 3. Ida e volta: o DDL MySQL do que foi lido roda de novo num banco vazio
    let _limpeza2 = criar(&a, "aurafetch_ddl_my_2");
    let de_novo = ddl::gerar(&lido, Dialeto::Mysql);
    eprintln!("--- DDL de volta ---\n{de_novo}");
    // Nada se perde na volta: calculada, CHECK, defaults, CASCADE e o próximo id (1 animal
    // inserido e apagado: o próximo é 101)
    for trecho in [
        "GENERATED ALWAYS AS ((`qtd` DIV 2)) STORED",
        "GENERATED ALWAYS AS ((`preco` * `qtd`)) STORED",
        "CONSTRAINT animal_qtd_check CHECK",
        "CONSTRAINT animal_area_positivo CHECK",
        "DEFAULT ('em aberto')",
        "DEFAULT ('it''s')",
        "ON DELETE CASCADE",
        "AUTO_INCREMENT = 101",
        "enum('bovino','d''água'",
    ] {
        assert!(de_novo.contains(trecho), "faltou {trecho}:\n{de_novo}");
    }
    assert!(!de_novo.contains("recusad"), "{de_novo}");
    rodar(&conectar_escrita(&a, "aurafetch_ddl_my_2"), &de_novo);
    let relido = catalogo::ler(
        &conexao_app(&a, "aurafetch_ddl_my_2")
            .conectar(&a.senha)
            .unwrap(),
        TipoBanco::Mysql,
        "aurafetch_ddl_my_2",
    )
    .unwrap();
    for t in &lido.tabelas {
        let r = relido
            .tabelas
            .iter()
            .find(|x| x.nome == t.nome)
            .unwrap_or_else(|| panic!("{} sumiu", t.nome));
        let a: Vec<(&str, String)> = t
            .colunas
            .iter()
            .map(|c| (c.nome.as_str(), c.tipo.to_lowercase()))
            .collect();
        let b: Vec<(&str, String)> = r
            .colunas
            .iter()
            .map(|c| (c.nome.as_str(), c.tipo.to_lowercase()))
            .collect();
        assert_eq!(a, b, "colunas de {}", t.nome);
    }
    assert_eq!(relido.ligacoes.len(), lido.ligacoes.len());

    // 4. E o DDL Postgres do que veio do MySQL é SQL válido
    let pg = ddl::gerar(&lido, Dialeto::Postgres);
    sqlparser::parser::Parser::parse_sql(&sqlparser::dialect::PostgreSqlDialect {}, &pg)
        .unwrap_or_else(|e| panic!("{e}\n{pg}"));
}
// #endregion
