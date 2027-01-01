//! QA r1 (baixos) da linha de comando: Ctrl+C roda a limpeza e o 2º sai na hora, subcomando
//! desconhecido é erro, falha de rede é <error> no JUnit, prazo em ms, [antes]/[depois] fora
//! da contagem e o primeiro snapshot avisa.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

// #region Auxiliares
// Servidor: /lento demora 3 s; o resto responde 200 {"ok":true}; guarda os caminhos pedidos
fn servidor() -> (u16, Arc<Mutex<Vec<String>>>) {
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    let pedidos = Arc::new(Mutex::new(Vec::new()));
    let p2 = pedidos.clone();
    std::thread::spawn(move || {
        for conexao in ouvinte.incoming().flatten() {
            let p3 = p2.clone();
            std::thread::spawn(move || {
                let mut leitor = BufReader::new(conexao.try_clone().unwrap());
                let mut primeira = String::new();
                leitor.read_line(&mut primeira).ok();
                loop {
                    let mut l = String::new();
                    if leitor.read_line(&mut l).unwrap_or(0) == 0 || l == "\r\n" {
                        break;
                    }
                }
                let caminho = primeira.split_whitespace().nth(1).unwrap_or("").to_string();
                p3.lock().unwrap().push(caminho.clone());
                if caminho.starts_with("/lento") {
                    std::thread::sleep(Duration::from_secs(3));
                }
                let corpo = r#"{"ok":true,"n":1}"#;
                let mut c = conexao;
                write!(c, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}", corpo.len()).ok();
            });
        }
    });
    (porta, pedidos)
}

// Uma pasta temporária limpa
fn pasta(nome: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("af-cli-qa-{nome}-{}", std::process::id()));
    std::fs::remove_dir_all(&p).ok();
    std::fs::create_dir_all(&p).unwrap();
    p
}

// O comando aura_fetch com os dados numa pasta própria
fn comando(dir: &std::path::Path) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_aura_fetch"));
    c.env("AURAFETCH_DADOS", dir.join("dados"));
    c
}
// #endregion

// #region Ctrl+C
// 1º Ctrl+C: o caso lento termina, os outros são pulados e a limpeza roda; sai com 130
#[cfg(unix)]
#[test]
fn ctrl_c_roda_a_limpeza_e_o_segundo_sai_na_hora() {
    let (porta, pedidos) = servidor();
    let dir = pasta("ctrlc");
    let suite = |limpeza: &str| {
        format!(
            "nome: C\ncasos:\n  - nome: Lento\n    pedido: {{ url: \"http://127.0.0.1:{porta}/lento\" }}\n  - nome: Depois do lento\n    pedido: {{ url: \"http://127.0.0.1:{porta}/b\" }}\ndepois:\n  - nome: Limpa\n    pedido: {{ metodo: DELETE, url: \"http://127.0.0.1:{porta}{limpeza}\" }}\n"
        )
    };
    let rodar = |arquivo: &std::path::Path, vezes: usize| {
        let filho = comando(&dir)
            .args(["testar", arquivo.to_str().unwrap(), "--sem-cores"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // Espera o caso lento começar
        let inicio = Instant::now();
        while !pedidos.lock().unwrap().iter().any(|p| p == "/lento") {
            assert!(inicio.elapsed() < Duration::from_secs(10), "não começou");
            std::thread::sleep(Duration::from_millis(20));
        }
        for _ in 0..vezes {
            // SAFETY: sinal para o processo filho que este teste criou
            unsafe { libc::kill(filho.id() as i32, libc::SIGINT) };
            std::thread::sleep(Duration::from_millis(150));
        }
        let comeco = Instant::now();
        let saida = filho.wait_with_output().unwrap();
        (saida, comeco.elapsed())
    };

    let um = dir.join("um.yaml");
    std::fs::write(&um, suite("/limpa")).unwrap();
    let (saida, depois_do_sinal) = rodar(&um, 1);
    // O pedido em voo é abortado (não espera os 3 s do /lento); a limpeza roda
    assert!(
        depois_do_sinal < Duration::from_millis(1500),
        "{depois_do_sinal:?}"
    );
    let texto = String::from_utf8_lossy(&saida.stdout);
    let erro = String::from_utf8_lossy(&saida.stderr);
    assert_eq!(saida.status.code(), Some(130), "{texto}{erro}");
    assert!(
        pedidos.lock().unwrap().contains(&"/limpa".to_string()),
        "a limpeza rodou"
    );
    assert!(
        !pedidos.lock().unwrap().contains(&"/b".to_string()),
        "caso novo não começou"
    );
    assert!(texto.contains("Depois do lento — pulado"), "{texto}");
    assert!(texto.contains("✓ [depois] Limpa"), "{texto}");
    assert!(erro.contains("Ctrl+C de novo sai na hora"), "{erro}");

    // 2º Ctrl+C durante uma limpeza lenta: sai na hora (sem esperar os 3 s da limpeza)
    pedidos.lock().unwrap().clear();
    let dois = dir.join("dois.yaml");
    std::fs::write(&dois, suite("/lento-limpa")).unwrap();
    let filho = comando(&dir)
        .args(["testar", dois.to_str().unwrap(), "--sem-cores"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let esperar = |p: &str| {
        let inicio = Instant::now();
        while !pedidos.lock().unwrap().iter().any(|x| x == p) {
            assert!(
                inicio.elapsed() < Duration::from_secs(10),
                "{p} não começou"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    esperar("/lento");
    // SAFETY: sinal para o processo filho que este teste criou
    unsafe { libc::kill(filho.id() as i32, libc::SIGINT) };
    esperar("/lento-limpa");
    let comeco = Instant::now();
    // SAFETY: idem
    unsafe { libc::kill(filho.id() as i32, libc::SIGINT) };
    let saida = filho.wait_with_output().unwrap();
    assert_eq!(saida.status.code(), Some(130));
    assert!(
        comeco.elapsed() < Duration::from_millis(1500),
        "{:?}",
        comeco.elapsed()
    );
    std::fs::remove_dir_all(&dir).ok();
}
// #endregion

// #region Saídas
// Subcomando desconhecido, <error> no JUnit, prazo em ms, contagem e snapshot novo
#[test]
fn baixos_da_linha_de_comando() {
    let (porta, _) = servidor();
    let dir = pasta("baixos");
    let r = comando(&dir).arg("importar").output().unwrap();
    assert_eq!(r.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&r.stderr).contains("Comando desconhecido: \"importar\""));

    // QA r3 (M5): `-a dev` numa suíte sem ambientes é ignorado (como na tela)
    std::fs::write(
        dir.join("semamb.yaml"),
        format!(
            "nome: X\ncasos:\n  - nome: A\n    pedido: {{ url: \"http://127.0.0.1:{porta}/a\" }}\n"
        ),
    )
    .unwrap();
    let r = comando(&dir)
        .args([
            "testar",
            dir.join("semamb.yaml").to_str().unwrap(),
            "-a",
            "dev",
            "--sem-historico",
        ])
        .output()
        .unwrap();
    assert_eq!(
        r.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&r.stderr)
    );
    assert!(String::from_utf8_lossy(&r.stderr).contains("\"-a dev\" foi ignorado"));

    // QA r2: `segredo --apagar` existe; sem nome é uso errado (2); um nome que não existe dá 1
    let r = comando(&dir)
        .args(["segredo", "--apagar"])
        .output()
        .unwrap();
    assert_eq!(r.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&r.stderr).contains("segredo --apagar NOME"));
    let nome = format!("af-teste-inexistente-{}", std::process::id());
    let r = comando(&dir)
        .args(["segredo", "--apagar", &nome])
        .output()
        .unwrap();
    assert_eq!(
        r.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&r.stderr)
    );

    let arquivo = dir.join("s.yaml");
    std::fs::write(
        &arquivo,
        format!(
            "nome: S\nantes:\n  - nome: Prepara\n    pedido: {{ url: \"http://127.0.0.1:{porta}/a\" }}\ncasos:\n  - nome: Foto\n    pedido: {{ url: \"http://127.0.0.1:{porta}/a\" }}\n    espera: {{ snapshot: true }}\ndepois:\n  - nome: Limpa\n    pedido: {{ url: \"http://127.0.0.1:{porta}/a\" }}\n"
        ),
    )
    .unwrap();
    let r = comando(&dir)
        .args(["testar", arquivo.to_str().unwrap(), "--sem-cores"])
        .output()
        .unwrap();
    let texto = String::from_utf8_lossy(&r.stdout);
    assert_eq!(r.status.code(), Some(0), "{texto}");
    assert!(
        texto.contains("1 de 1 casos passaram"),
        "[antes]/[depois] fora: {texto}"
    );
    assert!(
        texto.contains("⚠ snapshot gravado (primeira vez)"),
        "{texto}"
    );
    let r = comando(&dir)
        .args(["testar", arquivo.to_str().unwrap(), "--sem-cores"])
        .output()
        .unwrap();
    assert!(
        !String::from_utf8_lossy(&r.stdout).contains("⚠ snapshot"),
        "só na 1ª vez"
    );

    let rede = dir.join("rede.yaml");
    std::fs::write(
        &rede,
        format!(
            "nome: R\ncasos:\n  - nome: Recusada\n    pedido: {{ url: \"http://127.0.0.1:1/x\" }}\n  - nome: Prazo\n    pedido: {{ url: \"http://127.0.0.1:{porta}/lento\", prazo_ms: 300 }}\n  - nome: Errada\n    pedido: {{ url: \"http://127.0.0.1:{porta}/a\" }}\n    espera: {{ status: 201 }}\n"
        ),
    )
    .unwrap();
    let junit = dir.join("r.xml");
    let r = comando(&dir)
        .args(["testar", rede.to_str().unwrap(), "--sem-cores", "--junit"])
        .arg(&junit)
        .output()
        .unwrap();
    let texto = String::from_utf8_lossy(&r.stdout);
    assert_eq!(r.status.code(), Some(1), "{texto}");
    assert!(texto.contains("Sem resposta em 300 ms"), "{texto}");
    let xml = std::fs::read_to_string(&junit).unwrap();
    assert!(xml.contains("failures=\"1\" errors=\"2\""), "{xml}");
    assert_eq!(xml.matches("<error message=").count(), 2, "{xml}");
    assert_eq!(xml.matches("<failure message=").count(), 1, "{xml}");
    std::fs::remove_dir_all(&dir).ok();
}
// #endregion

// #region Segredos codificados
// QA r2 (C1): o eco devolve o segredo em URL, base64 ("u:segredo"), JSON com \u e JSON dentro de
// string; nada disso sobra no terminal, JUnit, HTML ou histórico
#[test]
fn segredo_codificado_nao_vaza() {
    use base64::Engine;
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for conexao in ouvinte.incoming().flatten() {
            std::thread::spawn(move || {
                let mut leitor = BufReader::new(conexao.try_clone().unwrap());
                let mut primeira = String::new();
                leitor.read_line(&mut primeira).ok();
                let mut tamanho = 0;
                let mut auth = String::new();
                loop {
                    let mut l = String::new();
                    if leitor.read_line(&mut l).unwrap_or(0) == 0 || l == "\r\n" {
                        break;
                    }
                    let (k, v) = l.split_once(':').unwrap_or((&l, ""));
                    match k.to_ascii_lowercase().as_str() {
                        "content-length" => tamanho = v.trim().parse().unwrap_or(0),
                        "authorization" => auth = v.trim().to_string(),
                        _ => {}
                    }
                }
                let mut corpo = vec![0; tamanho];
                std::io::Read::read_exact(&mut leitor, &mut corpo).ok();
                let corpo = String::from_utf8_lossy(&corpo).to_string();
                let caminho = primeira.split_whitespace().nth(1).unwrap_or("").to_string();
                // Como o json.dumps do Python (ensure_ascii): tudo fora do ASCII vira \uXXXX
                let resposta: String = serde_json::json!({
                    "caminho": caminho,
                    "auth": auth,
                    "b64": base64::engine::general_purpose::STANDARD.encode(format!("u:{corpo}")),
                    "url": url::form_urlencoded::byte_serialize(corpo.as_bytes()).collect::<String>(),
                    "dentro": serde_json::to_string(&serde_json::json!({"v": corpo})).unwrap(),
                    "puro": corpo,
                    // QA r3: o corte de 300 do "obtido" cai no meio do segredo codificado
                    "longo": format!("{}{}", "x".repeat(150), url::form_urlencoded::byte_serialize(corpo.as_bytes()).collect::<String>()),
                    "html": corpo.replace('"', "&quot;").replace('\'', "&#x27;"),
                })
                .to_string()
                .chars()
                .map(|c| if c.is_ascii() { c.to_string() } else { format!("\\u{:04x}", c as u32) })
                .collect();
                let mut c = conexao;
                write!(c, "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resposta}", resposta.len()).ok();
            });
        }
    });
    let dir = pasta("codificado");
    let segredo = "pw\"\\/é";
    std::fs::write(
        dir.join("s.yaml"),
        format!(
            "nome: Eco\nambientes:\n  dev: {{ base: \"http://127.0.0.1:{porta}\", segredo: \"env:AF_QA_ESP\", curto: \"env:AF_QA_CURTO\" }}\ncasos:\n  - nome: Eco\n    pedido:\n      metodo: POST\n      url: \"{{{{base}}}}/e\"\n      query: {{ q: \"{{{{segredo}}}}\" }}\n      headers: {{ Authorization: \"Basic {{{{curto}}}}\" }}\n      corpo: \"{{{{segredo}}}}\"\n    espera:\n      corpo_contem: \"nunca-{{{{segredo}}}}\"\n"
        ),
    )
    .unwrap();
    let (junit, html) = (dir.join("r.xml"), dir.join("r.html"));
    let r = comando(&dir)
        .args([
            "testar",
            dir.join("s.yaml").to_str().unwrap(),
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
        .env("AF_QA_ESP", segredo)
        .env("AF_QA_CURTO", "zq")
        .output()
        .unwrap();
    let terminal = String::from_utf8_lossy(&r.stdout).to_string();
    assert_eq!(r.status.code(), Some(1), "{terminal}");
    assert!(
        terminal.contains("curto demais") || terminal.contains("só 2 caractere"),
        "{terminal}"
    );
    let mut artefatos = vec![
        ("terminal", terminal),
        ("junit", std::fs::read_to_string(&junit).unwrap()),
        ("html", std::fs::read_to_string(&html).unwrap()),
    ];
    for h in dir.join("dados/testes-api/historico").read_dir().unwrap() {
        artefatos.push((
            "histórico",
            std::fs::read_to_string(h.unwrap().path()).unwrap(),
        ));
    }
    let b64 = base64::engine::general_purpose::STANDARD.encode(format!("u:{segredo}"));
    let proibidos = [
        segredo.to_string(),
        "pw%22".into(),
        "pw&quot;".into(),
        "pw%2".into(),
        "pw\\\"".into(),
        "u00e9".into(),
        b64.trim_end_matches('=').to_string(),
        "Basic zq".into(),
    ];
    for (onde, texto) in &artefatos {
        for p in &proibidos {
            assert!(!texto.contains(p.as_str()), "{p} vazou no {onde}:\n{texto}");
        }
    }
    std::fs::remove_dir_all(&dir).ok();
}
// #endregion

// QA r7: --help, -h e ajuda mostram a ajuda no terminal (rc 0) e não abrem a janela
#[test]
fn ajuda_sem_janela() {
    let dir = pasta("ajuda");
    for arg in ["--help", "-h", "ajuda"] {
        let mut c = comando(&dir);
        c.arg(arg).env("DISPLAY", "").env("WAYLAND_DISPLAY", "");
        let saida = c.output().expect("roda");
        let texto = String::from_utf8_lossy(&saida.stdout);
        assert_eq!(saida.status.code(), Some(0), "{arg}: {texto}");
        assert!(
            texto.contains("aura_fetch testar") && texto.contains("segredo"),
            "{arg}: {texto}"
        );
    }
    std::fs::remove_dir_all(&dir).ok();
}
