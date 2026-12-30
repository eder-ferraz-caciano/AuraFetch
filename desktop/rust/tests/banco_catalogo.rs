//! Leitura do catálogo de um PostgreSQL de verdade (o banco local de desenvolvimento). Roda só
//! com `AURAFETCH_PG_TESTE=postgres://usuario:senha@host:porta/banco`; sem ela, passa vazio.
//! Só lê: confere também que a sessão recusa escrita.

use aura_fetch::modulos::banco::{
    catalogo, cena,
    conexao::{Conexao, TipoBanco},
    layout,
};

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
#[test]
fn le_o_catalogo_do_postgres_local() {
    let Some((conexao, senha)) = conexao_do_ambiente() else {
        eprintln!("AURAFETCH_PG_TESTE não definida: teste de integração pulado");
        return;
    };
    let db = conexao.conectar(&senha).expect("conectar");
    let mut diagrama =
        catalogo::ler(&db, TipoBanco::Postgres, &conexao.banco).expect("ler o catálogo");
    assert!(!diagrama.tabelas.is_empty(), "o banco tem tabelas");
    assert!(
        diagrama
            .tabelas
            .iter()
            .all(|t| !t.colunas.is_empty() || t.view),
        "toda tabela tem campos"
    );
    assert!(
        diagrama
            .tabelas
            .iter()
            .any(|t| t.colunas.iter().any(|c| c.pk)),
        "há PKs"
    );
    for l in &diagrama.ligacoes {
        assert!(
            diagrama.tabela(&l.de).is_some() && diagrama.tabela(&l.para).is_some(),
            "FK para tabela lida: {l:?}"
        );
        assert_eq!(l.de_colunas.len(), l.para_colunas.len());
        assert!(!l.inferida);
    }
    let erro = db.execute("CREATE TABLE aurafetch_nao_deveria (id int)", &[]);
    assert!(erro.is_err(), "a sessão é só leitura");

    layout::organizar(&mut diagrama);
    let svg = cena::svg(&diagrama, None);
    let png = aura_fetch::compartilhado::desenho::svg_para_png(&svg, 1.0).expect("png");
    if let Ok(pasta) = std::env::var("AURAFETCH_PG_PRINT") {
        std::fs::write(format!("{pasta}/catalogo.svg"), &svg).expect("gravar svg");
        std::fs::write(format!("{pasta}/catalogo.png"), &png).expect("gravar png");
    }
    eprintln!(
        "{} tabelas, {} FKs reais, {} ligações com inferidas",
        diagrama.tabelas.len(),
        diagrama.ligacoes.len(),
        diagrama.todas_ligacoes().len()
    );
}
// #endregion
