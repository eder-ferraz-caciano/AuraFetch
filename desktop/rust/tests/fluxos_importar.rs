//! Importação do Fluxos a partir de um PostgreSQL de verdade. Roda só com
//! `AURAFETCH_PG_TESTE=postgres://usuario:senha@host:porta/banco`; sem ela, passa vazio.

use aura_fetch::modulos::banco::conexao::{Conexao, TipoBanco};
use aura_fetch::modulos::fluxos::importar;
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

// #region Auxiliares
// A conexão e a senha a partir da URL do ambiente
fn conexao_do_ambiente() -> Option<(Conexao, String)> {
    let url = std::env::var("AURAFETCH_PG_TESTE").ok()?;
    let resto = url
        .strip_prefix("postgres://")
        .or_else(|| url.strip_prefix("postgresql://"))?;
    let (credencial, endereco) = resto.rsplit_once('@')?;
    let (usuario, senha) = credencial.split_once(':').unwrap_or((credencial, ""));
    let (host_porta, banco) = endereco.split_once('/')?;
    let (host, porta) = host_porta.rsplit_once(':').unwrap_or((host_porta, "5432"));
    let conexao = Conexao {
        tipo: TipoBanco::Postgres,
        host: host.into(),
        porta: porta.parse().ok()?,
        banco: banco.split('?').next()?.into(),
        usuario: usuario.into(),
        lembrar_senha: false,
    };
    Some((conexao, senha.to_string()))
}
// Um PostgreSQL descartável (postgres:17-alpine local) que é derrubado ao sair do escopo
struct PgDescartavel {
    nome: String,
}

impl Drop for PgDescartavel {
    // Derruba o container
    fn drop(&mut self) {
        let _ = docker(&["rm", "-f", &self.nome]);
    }
}

// Roda o docker no contexto local
fn docker(args: &[&str]) -> Option<String> {
    let saida = Command::new("docker")
        .env("DOCKER_CONTEXT", "default")
        .args(args)
        .output()
        .ok()?;
    saida
        .status
        .success()
        .then(|| String::from_utf8_lossy(&saida.stdout).into_owned())
}

// Sobe o container numa porta livre de 127.0.0.1 com senha aleatória e carrega o esquema
// (dados em tmpfs e sem fsync: nada vai para o disco)
fn subir_pg() -> Option<(PgDescartavel, Conexao, String)> {
    let porta = std::net::TcpListener::bind("127.0.0.1:0")
        .ok()?
        .local_addr()
        .ok()?
        .port();
    let semente = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_nanos();
    let senha = format!("{:x}{:x}", semente, std::process::id());
    let nome = format!("aurafetch-fluxos-teste-{porta}");
    docker(&[
        "run",
        "-d",
        "--rm",
        "--name",
        &nome,
        "-e",
        &format!("POSTGRES_PASSWORD={senha}"),
        "-p",
        &format!("127.0.0.1:{porta}:5432"),
        "--tmpfs",
        "/var/lib/postgresql/data:size=1g",
        "postgres:17-alpine",
        "-c",
        "fsync=off",
        "-c",
        "synchronous_commit=off",
        "-c",
        "full_page_writes=off",
    ])?;
    let pg = PgDescartavel { nome };
    let pronto = (0..60).any(|_| {
        std::thread::sleep(Duration::from_millis(500));
        docker(&[
            "exec",
            &pg.nome,
            "psql",
            "-U",
            "postgres",
            "-h",
            "127.0.0.1",
            "-c",
            "select 1",
        ])
        .is_some()
    });
    if !pronto {
        return None;
    }
    let esquema = "create table propriedade (id serial primary key, nome text not null);
        create table animal (id serial primary key, brinco varchar(20) not null unique,
            propriedade_id int references propriedade(id), nascimento date);
        create table pesagem (id serial primary key, animal_id int not null references animal(id),
            peso numeric(8,2) not null, data date default current_date);";
    docker(&[
        "exec",
        &pg.nome,
        "psql",
        "-U",
        "postgres",
        "-h",
        "127.0.0.1",
        "-v",
        "ON_ERROR_STOP=1",
        "-c",
        esquema,
    ])?;
    let conexao = Conexao {
        tipo: TipoBanco::Postgres,
        host: "127.0.0.1".into(),
        porta,
        banco: "postgres".into(),
        usuario: "postgres".into(),
        lembrar_senha: false,
    };
    Some((pg, conexao, senha))
}
// #endregion

// #region Testes
// Sobe um PostgreSQL descartável, importa e confere tabelas, PK e FK
// (pede o docker com a imagem local: `cargo test --test fluxos_importar -- --ignored`)
#[test]
#[ignore]
fn importa_de_um_postgres_descartavel() {
    let Some((_pg, conexao, senha)) = subir_pg() else {
        panic!("docker ou a imagem postgres:17-alpine indisponível");
    };
    let tabelas = importar::ler_do_banco(&conexao, &senha).expect("importação");
    let nomes: Vec<&str> = tabelas.iter().map(|t| t.nome.as_str()).collect();
    for t in ["propriedade", "animal", "pesagem"] {
        assert!(nomes.contains(&t), "faltou {t}: {nomes:?}");
    }
    let pesagem = tabelas.iter().find(|t| t.nome == "pesagem").unwrap();
    let fk = pesagem.campo("animal_id").expect("animal_id");
    assert_eq!(fk.fk_tabela, "animal");
    assert!(pesagem.campo("id").unwrap().pk);
}

// Lê as tabelas do banco local e confere que vieram com campos e PK
#[test]
fn importa_tabelas_do_postgres_local() {
    let Some((conexao, senha)) = conexao_do_ambiente() else {
        eprintln!("AURAFETCH_PG_TESTE não definida: teste de integração pulado");
        return;
    };
    let tabelas = importar::ler_do_banco(&conexao, &senha).expect("importação");
    assert!(!tabelas.is_empty(), "nenhuma tabela importada");
    assert!(tabelas.iter().all(|t| !t.campos.is_empty()));
    assert!(tabelas.iter().any(|t| t.campos.iter().any(|c| c.pk)));
}
// #endregion
