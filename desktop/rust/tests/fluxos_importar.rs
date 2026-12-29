//! Importação do Fluxos a partir de um PostgreSQL de verdade. Roda só com
//! `AURAFETCH_PG_TESTE=postgres://usuario:senha@host:porta/banco`; sem ela, passa vazio.

use aura_fetch::modulos::banco::conexao::{Conexao, TipoBanco};
use aura_fetch::modulos::fluxos::importar;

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
// #endregion

// #region Testes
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
