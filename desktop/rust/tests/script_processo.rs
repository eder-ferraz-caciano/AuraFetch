//! Scripts de pasta no processo filho: o resultado volta pelo pai; laço infinito é parado
//! pelo limite de CPU; memória demais é parada pelo limite do sistema; o filho não vê as
//! variáveis de ambiente do app.

use aura_fetch::modulos::http::script::{self, Entrada};

// #region Auxiliares
// Roda um código no executável do app
fn rodar(codigo: &str) -> script::Saida {
    script::usar_executavel(env!("CARGO_BIN_EXE_aura_fetch"));
    script::rodar(&Entrada {
        codigo: codigo.into(),
        prazo_rede_ms: 5_000,
        ..Default::default()
    })
}
// #endregion

// #region Testes
// Um script normal volta com as mudanças e os logs
#[test]
fn script_normal_pelo_processo() {
    let s = rodar("aurafetch.setGlobal('x', 1); aurafetch.log('oi');");
    assert_eq!(s.erro, None);
    assert_eq!(s.globais, vec![("x".into(), Some("1".into()))]);
    assert!(s.logs.iter().any(|l| l.texto == "oi"));
}

// Laço infinito: parado pelo limite de CPU, com mensagem em português
#[test]
fn laco_infinito_e_parado() {
    let s = rodar("while (true) {}");
    let erro = s.erro.expect("erro");
    assert!(
        erro.contains("processamento") || erro.contains("foi parado"),
        "{erro}"
    );
    assert!(s.tempo_ms < 30_000, "{}", s.tempo_ms);
}

// Memória demais: parada pelo limite do sistema
#[test]
fn memoria_demais_e_parada() {
    let s = rodar("const a = []; while (true) { a.push('x'.repeat(1024 * 1024)); }");
    let erro = s.erro.expect("erro");
    assert!(erro.contains("memória"), "{erro} ({} ms)", s.tempo_ms);
}

// O filho começa sem as variáveis de ambiente do app (nada de segredo herdado)
#[test]
fn filho_sem_ambiente_do_app() {
    // O JS não tem process.env; e o global "process" nem existe
    let s = rodar("aurafetch.log(typeof process, typeof require, typeof Deno);");
    assert_eq!(s.erro, None);
    assert!(
        s.logs
            .iter()
            .any(|l| l.texto == "undefined undefined undefined"),
        "{:?}",
        s.logs
    );
}
// #endregion
