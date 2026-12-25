//! Testes de API de ponta a ponta contra um servidor local de mentira: login → token →
//! casos → limpeza, falhas com diff, parar na falha, paralelo, snapshot e a linha de comando.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::Command;

use aura_fetch::modulos::testes_api::execucao::{self, Entrada, Opcoes};
use aura_fetch::modulos::testes_api::{relatorio, suite};

// #region Servidor de mentira
// Sobe um servidor HTTP mínimo (uma thread por conexão) e devolve a porta
fn servidor() -> u16 {
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for conexao in ouvinte.incoming().flatten() {
            std::thread::spawn(move || {
                let mut leitor = BufReader::new(conexao.try_clone().unwrap());
                let mut primeira = String::new();
                leitor.read_line(&mut primeira).ok();
                let mut auth = String::new();
                let mut tamanho = 0usize;
                loop {
                    let mut l = String::new();
                    if leitor.read_line(&mut l).unwrap_or(0) == 0 || l == "\r\n" {
                        break;
                    }
                    let (k, v) = l.split_once(':').unwrap_or((&l, ""));
                    match k.to_ascii_lowercase().as_str() {
                        "authorization" => auth = v.trim().to_string(),
                        "content-length" => tamanho = v.trim().parse().unwrap_or(0),
                        _ => {}
                    }
                }
                let mut corpo = vec![0; tamanho];
                leitor.read_exact(&mut corpo).ok();
                let corpo = String::from_utf8_lossy(&corpo).to_string();
                let partes: Vec<&str> = primeira.split_whitespace().collect();
                let (metodo, caminho) = (
                    partes.first().copied().unwrap_or(""),
                    partes.get(1).copied().unwrap_or(""),
                );
                let logado = auth == "Bearer tok-777";
                let (status, resposta) = match (metodo, caminho) {
                    ("POST", "/sessoes") if corpo.contains("manejo123") => (
                        200,
                        r#"{"token":"tok-777","usuario":{"nome":"Ana"}}"#.to_string(),
                    ),
                    ("POST", "/sessoes") => (401, r#"{"erro":"senha errada"}"#.into()),
                    (_, _) if !logado => (401, r#"{"erro":"sem token"}"#.into()),
                    ("GET", c) if c.starts_with("/animais?") || c == "/animais" => (
                        200,
                        format!(
                            r#"{{"dados":[{{"id":1,"brinco":"BR-1","peso":320.5}}],"total":1,"filtro":"{}"}}"#,
                            c.split_once("brinco=").map(|x| x.1).unwrap_or("")
                        ),
                    ),
                    ("POST", "/pesagens") => (409, r#"{"erro":"mês fechado"}"#.into()),
                    ("DELETE", "/animais/1") => (204, String::new()),
                    _ => (404, r#"{"erro":"não existe"}"#.into()),
                };
                let mut c = conexao;
                let texto = match status {
                    200 => "OK",
                    204 => "No Content",
                    401 => "Unauthorized",
                    409 => "Conflict",
                    _ => "Not Found",
                };
                write!(
                    c,
                    "HTTP/1.1 {status} {texto}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resposta}",
                    resposta.len()
                )
                .ok();
            });
        }
    });
    porta
}

// A suíte do exemplo, apontada para a porta do servidor
fn suite_exemplo(porta: u16) -> String {
    format!(
        r#"
nome: Manejo
ambientes:
  dev: {{ base: "http://127.0.0.1:{porta}", senha: "env:AF_TESTE_SENHA", filtro: BR-1 }}
antes:
  - nome: Login
    pedido: {{ metodo: POST, url: "{{{{base}}}}/sessoes", corpo: {{ email: ana@fazenda.dev, senha: "{{{{senha}}}}" }} }}
    espera: {{ status: 200 }}
    extrair: {{ token: $.token }}
casos:
  - nome: Lista animais
    pedido:
      url: "{{{{base}}}}/animais"
      query: {{ brinco: BR-1 }}
      headers: {{ Authorization: "Bearer {{{{token}}}}" }}
    espera:
      status: 2xx
      tempo_max_ms: 5000
      headers: {{ Content-Type: {{ contem: json }} }}
      corpo_parcial: {{ total: 1, filtro: "{{{{filtro}}}}" }}
      json:
        - {{ caminho: "$.dados[0].brinco", igual: BR-1 }}
        - {{ caminho: "$.dados[0].peso", maior: 100 }}
        - {{ caminho: "$.dados", tipo: array }}
      esquema: {{ type: object, required: [dados, total] }}
      snapshot: true
  - nome: Mês fechado
    pedido: {{ metodo: POST, url: "{{{{base}}}}/pesagens", headers: {{ Authorization: "Bearer {{{{token}}}}" }}, corpo: {{ kg: 300 }} }}
    espera: {{ status: 409, json: [ {{ caminho: $.erro, contem: fechado }} ] }}
  - nome: Sem token
    pedido: {{ url: "{{{{base}}}}/animais" }}
    espera: {{ status: 401 }}
depois:
  - nome: Apaga
    pedido: {{ metodo: DELETE, url: "{{{{base}}}}/animais/1", headers: {{ Authorization: "Bearer {{{{token}}}}" }} }}
    espera: {{ status: 204 }}
"#
    )
}

// Uma pasta temporária limpa para o teste
fn pasta(nome: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("af-testes-api-{nome}-{}", std::process::id()));
    std::fs::remove_dir_all(&p).ok();
    std::fs::create_dir_all(&p).unwrap();
    p
}
// #endregion

// #region Casos
// Tudo verde: o token extraído no preparo vale nos casos; a senha e o token não vazam
#[test]
fn suite_inteira_passa_e_nao_vaza_segredo() {
    // SAFETY: só os testes deste arquivo usam essa variável, sempre com o mesmo valor
    unsafe { std::env::set_var("AF_TESTE_SENHA", "manejo123") };
    let porta = servidor();
    let dir = pasta("verde");
    let arquivo = dir.join("manejo.yaml");
    std::fs::write(&arquivo, suite_exemplo(porta)).unwrap();
    let s = suite::ler_arquivo(&arquivo).unwrap();
    let opcoes = Opcoes {
        ambiente: Some("dev".into()),
        ..Default::default()
    };
    let e = execucao::rodar(
        vec![Entrada {
            suite: s,
            arquivo: Some(arquivo),
        }],
        &opcoes,
        &|_| Ok(None),
        &|_, _| {},
    );
    let t = e.totais();
    assert!(e.passou(), "{}", relatorio::texto(&e, false));
    assert_eq!(
        (t.casos, t.passaram),
        (3, 3),
        "[antes]/[depois] fora da contagem"
    );
    assert!(dir.join("__snapshots__/Manejo/Lista_animais.json").exists());
    let json = serde_json::to_string(&e).unwrap();
    assert!(!json.contains("manejo123"), "a senha vazou");
    assert!(!json.contains("tok-777"), "o token vazou");
    assert!(json.contains("Bearer •••"));
    std::fs::remove_dir_all(&dir).ok();
}

// Falha com esperado × obtido; parar na falha pula o resto mas a limpeza roda
#[test]
fn falha_para_e_limpa() {
    unsafe { std::env::set_var("AF_TESTE_SENHA", "manejo123") };
    let porta = servidor();
    let texto = suite_exemplo(porta)
        .replace("status: 409", "status: 201")
        .replace("snapshot: true", "snapshot: false");
    let s = suite::ler_texto(&texto, "x").unwrap();
    let opcoes = Opcoes {
        ambiente: Some("dev".into()),
        parar_na_falha: true,
        ..Default::default()
    };
    let e = execucao::rodar(
        vec![Entrada {
            suite: s,
            arquivo: None,
        }],
        &opcoes,
        &|_| Ok(None),
        &|_, _| {},
    );
    let casos = &e.suites[0].casos;
    let fechado = casos.iter().find(|c| c.nome == "Mês fechado").unwrap();
    let v = fechado
        .verificacoes
        .iter()
        .find(|v| v.descricao == "status")
        .unwrap();
    assert_eq!(
        (v.esperado.as_str(), v.obtido.as_str(), v.passou),
        ("201", "409", false)
    );
    assert_eq!(
        casos
            .iter()
            .find(|c| c.nome == "Sem token")
            .unwrap()
            .pulado
            .as_deref(),
        Some("execução interrompida")
    );
    assert!(
        casos.iter().find(|c| c.nome == "Apaga").unwrap().passou,
        "a limpeza roda"
    );
    let junit = relatorio::junit(&e);
    assert!(
        junit.contains("failures=\"1\"") && junit.contains("skipped=\"1\""),
        "{junit}"
    );
}

// O preparo falhou (senha errada): os casos são pulados com o motivo; várias suítes em paralelo
#[test]
fn preparo_falho_e_paralelo() {
    let porta = servidor();
    let ruim = suite_exemplo(porta)
        .replace("senha: \"env:AF_TESTE_SENHA\"", "senha: errada")
        .replace("snapshot: true", "snapshot: false");
    let entradas: Vec<Entrada> = (0..4)
        .map(|i| {
            let mut s = suite::ler_texto(&ruim, "x").unwrap();
            s.nome = format!("S{i}");
            Entrada {
                suite: s,
                arquivo: None,
            }
        })
        .collect();
    let opcoes = Opcoes {
        ambiente: Some("dev".into()),
        paralelo: 4,
        ..Default::default()
    };
    let e = execucao::rodar(entradas, &opcoes, &|_| Ok(None), &|_, _| {});
    assert_eq!(e.suites.len(), 4);
    let nomes: Vec<&str> = e.suites.iter().map(|s| s.nome.as_str()).collect();
    assert_eq!(nomes, ["S0", "S1", "S2", "S3"], "a ordem é a das entradas");
    for s in &e.suites {
        assert!(!s.casos[0].passou);
        assert_eq!(
            s.casos[1].pulado.as_deref(),
            Some("o preparo (antes) falhou")
        );
    }
}

// A linha de comando: 0 quando passa, 1 quando falha (com JUnit gravado), 2 quando a suíte é inválida
#[test]
fn linha_de_comando_sai_com_o_codigo_certo() {
    let porta = servidor();
    let dir = pasta("cli");
    let ok = dir.join("ok.yaml");
    std::fs::write(
        &ok,
        suite_exemplo(porta).replace("snapshot: true", "snapshot: false"),
    )
    .unwrap();
    let bin = env!("CARGO_BIN_EXE_aura_fetch");
    let rodar = |args: &[&str]| {
        Command::new(bin)
            .arg("testar")
            .args(args)
            .env("AF_TESTE_SENHA", "manejo123")
            .env("AURAFETCH_DADOS", dir.join("dados"))
            .output()
            .unwrap()
    };
    let r = rodar(&[ok.to_str().unwrap(), "--ambiente", "dev"]);
    let saida = String::from_utf8_lossy(&r.stdout);
    assert_eq!(
        r.status.code(),
        Some(0),
        "{saida}{}",
        String::from_utf8_lossy(&r.stderr)
    );
    assert!(saida.contains("3 de 3 casos passaram"), "{saida}");
    assert!(
        dir.join("dados/testes-api/historico")
            .read_dir()
            .unwrap()
            .count()
            == 1
    );
    let ruim = dir.join("ruim.yaml");
    std::fs::write(
        &ruim,
        std::fs::read_to_string(&ok)
            .unwrap()
            .replace("status: 401", "status: 200"),
    )
    .unwrap();
    let junit = dir.join("r.xml");
    let r = rodar(&[
        ruim.to_str().unwrap(),
        "-a",
        "dev",
        "--junit",
        junit.to_str().unwrap(),
    ]);
    assert_eq!(r.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&r.stdout).contains("status: esperado 200, obtido 401"));
    assert!(
        std::fs::read_to_string(&junit)
            .unwrap()
            .contains("<failure")
    );
    std::fs::write(dir.join("quebrada.yaml"), "casos:\n  - { nome: A }\n").unwrap();
    let r = rodar(&[dir.join("quebrada.yaml").to_str().unwrap()]);
    assert_eq!(r.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&r.stderr).contains("falta a url"));
    // QA r1: arquivo vazio, casos: [] e JSONPath inválido saem com 2 (CI não fica verde à toa)
    for (nome, texto, trecho) in [
        ("vazio.yaml", "", "vazio"),
        ("sem.yaml", "casos: []\n", "não tem casos"),
        (
            "caminho.yaml",
            "casos:\n  - nome: A\n    pedido: { url: http://x }\n    espera: { json: [ { caminho: \"$.[[\", existe: false } ] }\n",
            "linha 4",
        ),
    ] {
        std::fs::write(dir.join(nome), texto).unwrap();
        let r = rodar(&[dir.join(nome).to_str().unwrap()]);
        let erro = String::from_utf8_lossy(&r.stderr);
        assert_eq!(r.status.code(), Some(2), "{nome}: {erro}");
        assert!(erro.contains(trecho), "{nome}: {erro}");
    }
    let r = rodar(&[ok.to_str().unwrap(), "-a", "prod"]);
    assert_eq!(r.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&r.stderr)
            .contains("Nenhuma suíte tem o ambiente \"prod\" (há: dev)")
    );
    std::fs::remove_dir_all(&dir).ok();
}

// QA r1 (CRÍTICO): senha de env:, token extraído e valores em asserções que falham não
// aparecem em nenhum artefato (terminal, JUnit, HTML, histórico)
#[test]
fn segredos_nao_vazam_em_nenhum_artefato() {
    let porta = servidor();
    let dir = pasta("vazamento");
    let suite = format!(
        r#"nome: Vazamento
ambientes:
  dev: {{ base: "http://127.0.0.1:{porta}", senha: "env:AF_TESTE_SENHA" }}
antes:
  - nome: Login
    pedido: {{ metodo: POST, url: "{{{{base}}}}/sessoes", corpo: {{ senha: "{{{{senha}}}}" }} }}
    espera: {{ status: 200 }}
    extrair: {{ access_token: $.token }}
casos:
  - nome: Falha mostrando tudo
    pedido: {{ url: "{{{{base}}}}/animais?s={{{{senha}}}}", headers: {{ Authorization: "Bearer {{{{access_token}}}}", X-Eco: "{{{{senha}}}}" }} }}
    espera:
      corpo_contem: "{{{{senha}}}}"
      corpo_parcial: {{ token: "{{{{access_token}}}}" }}
      json:
        - {{ caminho: "$.dados[0].brinco", igual: "{{{{access_token}}}}" }}
        - {{ caminho: "$.total", igual: "{{{{senha}}}}" }}
"#
    );
    let arquivo = dir.join("vaza.yaml");
    std::fs::write(&arquivo, suite).unwrap();
    let (junit, html) = (dir.join("r.xml"), dir.join("r.html"));
    let r = Command::new(env!("CARGO_BIN_EXE_aura_fetch"))
        .args([
            "testar",
            arquivo.to_str().unwrap(),
            "-a",
            "dev",
            "--sem-cores",
        ])
        .args([
            "--junit",
            junit.to_str().unwrap(),
            "--html",
            html.to_str().unwrap(),
        ])
        .env("AF_TESTE_SENHA", "manejo123")
        .env("AURAFETCH_DADOS", dir.join("dados"))
        .output()
        .unwrap();
    assert_eq!(
        r.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&r.stdout)
    );
    let mut artefatos = vec![
        ("terminal", String::from_utf8_lossy(&r.stdout).to_string()),
        ("stderr", String::from_utf8_lossy(&r.stderr).to_string()),
        ("junit", std::fs::read_to_string(&junit).unwrap()),
        ("html", std::fs::read_to_string(&html).unwrap()),
    ];
    for h in dir.join("dados/testes-api/historico").read_dir().unwrap() {
        artefatos.push((
            "histórico",
            std::fs::read_to_string(h.unwrap().path()).unwrap(),
        ));
    }
    assert!(artefatos[0].1.contains("•••"), "{}", artefatos[0].1);
    for (onde, texto) in &artefatos {
        for segredo in ["manejo123", "tok-777"] {
            assert!(
                !texto.contains(segredo),
                "{segredo} vazou no {onde}:\n{texto}"
            );
        }
    }
    std::fs::remove_dir_all(&dir).ok();
}
// #endregion
