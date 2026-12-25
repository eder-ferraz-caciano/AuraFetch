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
    let (saida, _) = rodar(&um, 1);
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
