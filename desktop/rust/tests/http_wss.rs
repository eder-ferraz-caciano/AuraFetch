//! wss:// com TLS de verdade: o certificado autoassinado dá erro claro (antes era panic do
//! rustls e a tela ficava em "Conectando…"), e um certificado válido de uma CA local conecta
//! e troca mensagens. Os certificados são gerados pelo openssl numa pasta temporária.

use aura_fetch::modulos::http::websocket::{self, Comando, Evento};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

// #region Auxiliares
// Roda o openssl (falha o teste se não houver)
fn openssl(pasta: &Path, args: &[&str]) {
    let ok = Command::new("openssl")
        .current_dir(pasta)
        .args(args)
        .output()
        .expect("openssl instalado");
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
}

// Gera: autoassinado (auto.*), CA (ca.*) e o certificado do servidor assinado pela CA (srv.*)
fn certificados() -> PathBuf {
    let pasta = std::env::temp_dir().join(format!("aurafetch-wss-{}", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();
    let san = "subjectAltName=IP:127.0.0.1,DNS:localhost";
    openssl(
        &pasta,
        &[
            "req",
            "-x509",
            "-newkey",
            "ec",
            "-pkeyopt",
            "ec_paramgen_curve:P-256",
            "-nodes",
            "-keyout",
            "auto.key",
            "-out",
            "auto.crt",
            "-days",
            "1",
            "-subj",
            "/CN=127.0.0.1",
            "-addext",
            san,
        ],
    );
    openssl(
        &pasta,
        &[
            "req",
            "-x509",
            "-newkey",
            "ec",
            "-pkeyopt",
            "ec_paramgen_curve:P-256",
            "-nodes",
            "-keyout",
            "ca.key",
            "-out",
            "ca.crt",
            "-days",
            "1",
            "-subj",
            "/CN=AuraFetch Teste CA",
            "-addext",
            "basicConstraints=critical,CA:TRUE",
            "-addext",
            "keyUsage=critical,keyCertSign",
        ],
    );
    openssl(
        &pasta,
        &[
            "req",
            "-newkey",
            "ec",
            "-pkeyopt",
            "ec_paramgen_curve:P-256",
            "-nodes",
            "-keyout",
            "srv.key",
            "-out",
            "srv.csr",
            "-subj",
            "/CN=127.0.0.1",
        ],
    );
    std::fs::write(
        pasta.join("ext.cnf"),
        format!("{san}\nbasicConstraints=CA:FALSE\nextendedKeyUsage=serverAuth\n"),
    )
    .unwrap();
    openssl(
        &pasta,
        &[
            "x509",
            "-req",
            "-in",
            "srv.csr",
            "-CA",
            "ca.crt",
            "-CAkey",
            "ca.key",
            "-CAcreateserial",
            "-out",
            "srv.crt",
            "-days",
            "1",
            "-extfile",
            "ext.cnf",
        ],
    );
    pasta
}

// Servidor wss de eco (uma conexão) com o certificado e a chave dados
fn servidor(crt: &Path, chave: &Path) -> u16 {
    let cadeia: Vec<CertificateDer<'static>> = CertificateDer::pem_file_iter(crt)
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let chave = PrivateKeyDer::from_pem_file(chave).unwrap();
    let config = Arc::new(
        rustls::ServerConfig::builder_with_provider(Arc::new(
            rustls::crypto::aws_lc_rs::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(cadeia, chave)
        .unwrap(),
    );
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let (tcp, _) = ouvinte.accept().unwrap();
        let conexao = rustls::ServerConnection::new(config).unwrap();
        let tls = rustls::StreamOwned::new(conexao, tcp);
        let Ok(mut ws) = tungstenite::accept(tls) else {
            return;
        };
        while let Ok(m) = ws.read() {
            if m.is_text() {
                let t = m.into_text().unwrap();
                let _ = ws.send(tungstenite::Message::text(format!("eco: {t}")));
            } else if m.is_close() {
                break;
            }
        }
    });
    porta
}

// Servidor HTTPS que responde 200 (uma conexão)
fn https_ok(crt: &Path, chave: &Path) -> u16 {
    let cadeia: Vec<CertificateDer<'static>> = CertificateDer::pem_file_iter(crt)
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let chave = PrivateKeyDer::from_pem_file(chave).unwrap();
    let config = Arc::new(
        rustls::ServerConfig::builder_with_provider(Arc::new(
            rustls::crypto::aws_lc_rs::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(cadeia, chave)
        .unwrap(),
    );
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let (tcp, _) = ouvinte.accept().unwrap();
        let mut tls = rustls::StreamOwned::new(rustls::ServerConnection::new(config).unwrap(), tcp);
        let mut b = [0u8; 2048];
        let _ = std::io::Read::read(&mut tls, &mut b);
        let _ = std::io::Write::write_all(
            &mut tls,
            b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
        );
        let _ = std::io::Write::flush(&mut tls);
        tls.conn.send_close_notify();
        let _ = std::io::Write::flush(&mut tls);
    });
    porta
}

// Próximo evento (até 10 s)
fn proximo(c: &websocket::Conexao) -> Evento {
    c.eventos
        .recv_timeout(Duration::from_secs(10))
        .expect("evento")
}
// #endregion

// #region Teste
// Autoassinado: erro claro; CA local confiável: conecta e ecoa
#[test]
fn wss_autoassinado_e_valido() {
    aura_fetch::compartilhado::tls::instalar_provedor();
    let pasta = certificados();
    // A CA local "instalada no sistema": o app lê os certificados do sistema (SSL_CERT_FILE
    // vale como o repositório do Fedora) além das raízes públicas
    unsafe { std::env::set_var("SSL_CERT_FILE", pasta.join("ca.crt")) };

    let porta = servidor(&pasta.join("auto.crt"), &pasta.join("auto.key"));
    let c = websocket::conectar(
        &format!("wss://127.0.0.1:{porta}/ws"),
        &[],
        Duration::from_secs(5),
    );
    match proximo(&c) {
        Evento::Erro(e) => assert!(
            e.starts_with("O certificado do servidor não é confiável (autoassinado"),
            "{e}"
        ),
        outro => panic!("esperava erro de certificado, veio {outro:?}"),
    }

    let mut raizes = rustls::RootCertStore::empty();
    for ca in CertificateDer::pem_file_iter(pasta.join("ca.crt")).unwrap() {
        raizes.add(ca.unwrap()).unwrap();
    }
    let cliente = Arc::new(
        rustls::ClientConfig::builder_with_provider(Arc::new(
            rustls::crypto::aws_lc_rs::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(raizes)
        .with_no_client_auth(),
    );
    let porta = servidor(&pasta.join("srv.crt"), &pasta.join("srv.key"));
    let c = websocket::conectar_com_tls(
        &format!("wss://127.0.0.1:{porta}/ws"),
        &[],
        Duration::from_secs(5),
        Some(cliente),
    );
    assert_eq!(
        proximo(&c),
        Evento::Conectada(format!("wss://127.0.0.1:{porta}/ws"))
    );
    c.comandos.send(Comando::Enviar("oi".into())).unwrap();
    assert_eq!(proximo(&c), Evento::Recebida("eco: oi".into()));
    c.comandos.send(Comando::Fechar).unwrap();

    // Sem configuração nenhuma: a CA do sistema vale no wss
    let porta = servidor(&pasta.join("srv.crt"), &pasta.join("srv.key"));
    let c = websocket::conectar(
        &format!("wss://127.0.0.1:{porta}/ws"),
        &[],
        Duration::from_secs(5),
    );
    assert_eq!(
        proximo(&c),
        Evento::Conectada(format!("wss://127.0.0.1:{porta}/ws"))
    );
    c.comandos.send(Comando::Fechar).unwrap();

    // E no HTTPS
    let porta = https_ok(&pasta.join("srv.crt"), &pasta.join("srv.key"));
    let pedido = aura_fetch::modulos::http::montagem::Pedido {
        metodo: "GET".into(),
        url: format!("https://127.0.0.1:{porta}/"),
        headers: vec![],
        corpo: vec![],
        sem_valor: vec![],
        opcoes: Default::default(),
        cookies: None,
    };
    let r = aura_fetch::modulos::http::envio::enviar(&pedido, Duration::from_secs(5))
        .expect("https com a CA do sistema");
    assert_eq!(r.status, 200);

    // wss numa porta sem TLS: mensagem em português
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let (mut tcp, _) = ouvinte.accept().unwrap();
        let mut b = [0u8; 512];
        let _ = std::io::Read::read(&mut tcp, &mut b);
        let _ = std::io::Write::write_all(
            &mut tcp,
            b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\n\r\n",
        );
    });
    let c = websocket::conectar(
        &format!("wss://127.0.0.1:{porta}/ws"),
        &[],
        Duration::from_secs(5),
    );
    match proximo(&c) {
        Evento::Erro(e) => assert_eq!(
            e,
            "O servidor não respondeu TLS nessa porta (é ws:// ou http://?)."
        ),
        outro => panic!("esperava erro de TLS, veio {outro:?}"),
    }

    // HTTPS (ureq) com o autoassinado: a mesma mensagem clara, não "Sem conexão"
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    let cadeia: Vec<CertificateDer<'static>> =
        CertificateDer::pem_file_iter(pasta.join("auto.crt"))
            .unwrap()
            .map(Result::unwrap)
            .collect();
    let chave = PrivateKeyDer::from_pem_file(pasta.join("auto.key")).unwrap();
    let config = Arc::new(
        rustls::ServerConfig::builder_with_provider(Arc::new(
            rustls::crypto::aws_lc_rs::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(cadeia, chave)
        .unwrap(),
    );
    std::thread::spawn(move || {
        let (tcp, _) = ouvinte.accept().unwrap();
        let mut tls = rustls::StreamOwned::new(rustls::ServerConnection::new(config).unwrap(), tcp);
        let mut b = [0u8; 512];
        let _ = std::io::Read::read(&mut tls, &mut b);
    });
    let pedido = aura_fetch::modulos::http::montagem::Pedido {
        metodo: "GET".into(),
        url: format!("https://127.0.0.1:{porta}/"),
        headers: vec![],
        corpo: vec![],
        sem_valor: vec![],
        opcoes: Default::default(),
        cookies: None,
    };
    let erro = aura_fetch::modulos::http::envio::enviar(&pedido, Duration::from_secs(5))
        .err()
        .expect("erro");
    assert!(
        erro.starts_with("O certificado do servidor não é confiável (autoassinado"),
        "{erro}"
    );
    std::fs::remove_dir_all(&pasta).ok();
}
// #endregion
