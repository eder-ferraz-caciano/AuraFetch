//! Arquivos e respostas binárias contra um servidor local (só 127.0.0.1, dados fictícios):
//! multipart com arquivos (tipo pela extensão, bytes intactos), corpo binário, respostas
//! image/png, octet-stream, sem tipo, gzip, chunked, latin1, redirect, 4xx/5xx, cookies,
//! OAuth 2 client credentials, prazo e download grande em arquivo com progresso.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use aura_fetch::modulos::http::envio::{self, Progresso};
use aura_fetch::modulos::http::modelo::{ArquivoEscolhido, CampoForm, OAuth2, Opcoes, Requisicao};
use aura_fetch::modulos::http::montagem::{Escopo, montar_com};
use aura_fetch::modulos::http::{cookies, exibicao, oauth2};

// #region Servidor
/// Um PNG 1×1 de verdade.
const PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4,
    0x89, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0xf0,
    0x1f, 0x00, 0x05, 0x00, 0x01, 0xff, 0x89, 0x99, 0x3d, 0x1d, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45,
    0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

/// Tamanho do download grande (acima do limite de 50 MB da memória).
const GRANDE: u64 = 60 * 1024 * 1024;

// Um pedido recebido: linha, headers (minúsculos) e corpo
struct Recebido {
    linha: String,
    headers: HashMap<String, String>,
    corpo: Vec<u8>,
}

// Lê um pedido inteiro (Content-Length)
fn ler(c: &mut TcpStream) -> Option<Recebido> {
    let mut dados = Vec::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = c.read(&mut buf).ok()?;
        if n == 0 {
            return None;
        }
        dados.extend_from_slice(&buf[..n]);
        if let Some(fim) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
            let cabeca = String::from_utf8_lossy(&dados[..fim]).to_string();
            let mut linhas = cabeca.split("\r\n");
            let linha = linhas.next()?.to_string();
            let headers: HashMap<String, String> = linhas
                .filter_map(|l| l.split_once(':'))
                .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string()))
                .collect();
            let tamanho = headers
                .get("content-length")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(0);
            while dados.len() < fim + 4 + tamanho {
                let n = c.read(&mut buf).ok()?;
                if n == 0 {
                    break;
                }
                dados.extend_from_slice(&buf[..n]);
            }
            return Some(Recebido {
                linha,
                headers,
                corpo: dados[fim + 4..].to_vec(),
            });
        }
    }
}

// Responde com status, headers e corpo (Content-Length)
fn responder(c: &mut TcpStream, status: &str, headers: &[(&str, String)], corpo: &[u8]) {
    let mut cabeca = format!("HTTP/1.1 {status}\r\nConnection: close\r\n");
    for (k, v) in headers {
        cabeca.push_str(&format!("{k}: {v}\r\n"));
    }
    cabeca.push_str(&format!("Content-Length: {}\r\n\r\n", corpo.len()));
    let _ = c.write_all(cabeca.as_bytes());
    let _ = c.write_all(corpo);
}

// CRC-32 (para montar um gzip à mão)
fn crc32(dados: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &b in dados {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

// gzip com um bloco deflate "stored" (sem compressão, mas válido)
fn gzip(dados: &[u8]) -> Vec<u8> {
    let mut g = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 0xff, 1];
    let n = dados.len() as u16;
    g.extend(n.to_le_bytes());
    g.extend((!n).to_le_bytes());
    g.extend(dados);
    g.extend(crc32(dados).to_le_bytes());
    g.extend((dados.len() as u32).to_le_bytes());
    g
}

// Atende cada conexão numa thread, pelo caminho
fn atender(mut c: TcpStream) {
    let Some(r) = ler(&mut c) else {
        return;
    };
    let caminho = r.linha.split(' ').nth(1).unwrap_or("/").to_string();
    let json = |v: serde_json::Value| v.to_string().into_bytes();
    let ct = |t: &str| ("Content-Type", t.to_string());
    match caminho.as_str() {
        // Devolve o pedido como veio (o corpo em hex, para conferir os bytes)
        "/eco" => {
            let corpo = json(serde_json::json!({
                "linha": r.linha,
                "contentType": r.headers.get("content-type").cloned().unwrap_or_default(),
                "cookie": r.headers.get("cookie").cloned().unwrap_or_default(),
                "corpoHex": r.corpo.iter().map(|b| format!("{b:02x}")).collect::<String>(),
            }));
            responder(&mut c, "200 OK", &[ct("application/json")], &corpo);
        }
        "/png" => responder(&mut c, "200 OK", &[ct("image/png")], PNG),
        "/png-sem-tipo" => responder(&mut c, "200 OK", &[], PNG),
        "/png-octet" => responder(&mut c, "200 OK", &[ct("application/octet-stream")], PNG),
        "/bin" => {
            let bytes: Vec<u8> = (0..=255u8).collect();
            responder(&mut c, "200 OK", &[ct("application/octet-stream")], &bytes);
        }
        "/pdf" => responder(
            &mut c,
            "200 OK",
            &[ct("application/pdf")],
            b"%PDF-1.4\n%fim\n",
        ),
        "/audio" => responder(
            &mut c,
            "200 OK",
            &[ct("audio/mpeg")],
            b"ID3\x04\0\0\0\0\0\0",
        ),
        "/gzip" => responder(
            &mut c,
            "200 OK",
            &[ct("application/json"), ("Content-Encoding", "gzip".into())],
            &gzip(r#"{"compactado":true,"texto":"olá"}"#.as_bytes()),
        ),
        "/latin1" => responder(
            &mut c,
            "200 OK",
            &[ct("text/plain; charset=ISO-8859-1")],
            b"a\xe7\xe3o",
        ),
        "/chunked" => {
            let _ = c.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n",
            );
            for parte in ["primeiro-", "segundo-", "terceiro"] {
                let _ = write!(c, "{:x}\r\n{parte}\r\n", parte.len());
                let _ = c.flush();
                std::thread::sleep(Duration::from_millis(20));
            }
            let _ = c.write_all(b"0\r\n\r\n");
        }
        "/redir" => responder(&mut c, "302 Found", &[("Location", "/png".into())], b""),
        "/redir-loop" => responder(
            &mut c,
            "302 Found",
            &[("Location", "/redir-loop".into())],
            b"",
        ),
        "/404" => responder(
            &mut c,
            "404 Not Found",
            &[ct("application/json")],
            br#"{"erro":"nao achei"}"#,
        ),
        "/500" => responder(
            &mut c,
            "500 Internal Server Error",
            &[ct("text/plain")],
            b"falhou",
        ),
        "/login" => responder(
            &mut c,
            "302 Found",
            &[
                ("Set-Cookie", "sessao=s3cr3t0; Path=/; HttpOnly".into()),
                ("Location", "/eco".into()),
            ],
            b"",
        ),
        "/lento" => {
            std::thread::sleep(Duration::from_secs(3));
            responder(&mut c, "200 OK", &[], b"tarde");
        }
        "/token" => {
            let auth = r.headers.get("authorization").cloned().unwrap_or_default();
            let corpo = String::from_utf8_lossy(&r.corpo).to_string();
            // Basic de "cliente:segredo" e grant_type certo
            if auth == "Basic Y2xpZW50ZTpzZWdyZWRv"
                && corpo.contains("grant_type=client_credentials")
            {
                responder(
                    &mut c,
                    "200 OK",
                    &[ct("application/json")],
                    br#"{"access_token":"tok-123","token_type":"Bearer","expires_in":3600}"#,
                );
            } else {
                responder(
                    &mut c,
                    "401 Unauthorized",
                    &[ct("application/json")],
                    br#"{"error":"invalid_client"}"#,
                );
            }
        }
        "/grande" => {
            let _ = write!(
                c,
                "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {GRANDE}\r\nConnection: close\r\n\r\n"
            );
            let bloco = vec![0xabu8; 1024 * 1024];
            for _ in 0..(GRANDE / bloco.len() as u64) {
                if c.write_all(&bloco).is_err() {
                    return;
                }
            }
        }
        _ => responder(&mut c, "404 Not Found", &[], b""),
    }
}

// Sobe o servidor numa porta livre de 127.0.0.1
fn servidor() -> String {
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for c in ouvinte.incoming().flatten() {
            std::thread::spawn(move || atender(c));
        }
    });
    format!("http://127.0.0.1:{porta}")
}
// #endregion

// #region Auxiliares
// Monta e envia uma requisição sem variáveis
fn enviar(r: &Requisicao) -> envio::Resposta {
    let pedido = montar_com(r, &Escopo::default(), &r.auth, &[]).expect("montar");
    envio::enviar(&pedido, Duration::from_secs(10)).expect("enviar")
}

// GET simples
fn get(url: String) -> envio::Resposta {
    enviar(&Requisicao {
        method: "GET".into(),
        url,
        headers: vec![],
        ..Requisicao::default()
    })
}

// Um arquivo temporário com o conteúdo
fn temporario(nome: &str, dados: &[u8]) -> String {
    let pasta = std::env::temp_dir().join(format!("aurafetch-teste-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&pasta).unwrap();
    let caminho = pasta.join(nome);
    std::fs::write(&caminho, dados).unwrap();
    caminho.to_string_lossy().to_string()
}

// O eco do servidor como JSON
fn eco(r: &envio::Resposta) -> serde_json::Value {
    serde_json::from_slice(&r.corpo).unwrap()
}

// Bytes em hex
fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
// #endregion

// #region Envio de arquivos
#[test]
fn multipart_com_varios_arquivos_e_texto() {
    let base = servidor();
    let png = temporario("foto.png", PNG);
    let binario: Vec<u8> = (0..=255u8).rev().collect();
    let pdf = temporario("contrato.PDF", &binario);
    let campo = |key: &str, tipo: &str, value: &str, arquivo: Option<(&str, &str)>| CampoForm {
        id: key.into(),
        key: key.into(),
        value: value.into(),
        tipo: tipo.into(),
        enabled: true,
        file_info: arquivo.map(|(name, path)| ArquivoEscolhido {
            name: name.into(),
            path: path.into(),
        }),
    };
    let r = enviar(&Requisicao {
        method: "POST".into(),
        url: format!("{base}/eco"),
        headers: vec![],
        body_type: "form-data".into(),
        form_data: vec![
            campo("descricao", "text", "Foto de teste ção", None),
            campo("arquivos", "file", "", Some(("foto.png", &png))),
            campo("arquivos", "file", "", Some(("contrato.PDF", &pdf))),
        ],
        ..Requisicao::default()
    });
    let e = eco(&r);
    let ct = e["contentType"].as_str().unwrap();
    assert!(ct.starts_with("multipart/form-data; boundary="), "{ct}");
    let corpo_hex = e["corpoHex"].as_str().unwrap();
    let corpo = (0..corpo_hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&corpo_hex[i..i + 2], 16).unwrap())
        .collect::<Vec<u8>>();
    let texto = String::from_utf8_lossy(&corpo);
    assert!(texto.contains("name=\"descricao\"\r\n\r\nFoto de teste ção\r\n"));
    assert!(
        texto.contains(
            "name=\"arquivos\"; filename=\"foto.png\"\r\nContent-Type: image/png\r\n\r\n"
        )
    );
    assert!(texto.contains("filename=\"contrato.PDF\"\r\nContent-Type: application/pdf\r\n\r\n"));
    // Os bytes de cada arquivo chegam intactos
    assert!(corpo_hex.contains(&hex(PNG)));
    assert!(corpo_hex.contains(&hex(&binario)));
    // A fronteira fecha o corpo
    let fronteira = ct.split("boundary=").nth(1).unwrap();
    assert!(texto.ends_with(&format!("--{fronteira}--\r\n")));
}

#[test]
fn corpo_binario_com_tipo_pela_extensao() {
    let base = servidor();
    let png = temporario("imagem.png", PNG);
    let r = enviar(&Requisicao {
        method: "PUT".into(),
        url: format!("{base}/eco"),
        headers: vec![],
        body_type: "binary".into(),
        binary_file: Some(ArquivoEscolhido {
            name: "imagem.png".into(),
            path: png,
        }),
        ..Requisicao::default()
    });
    let e = eco(&r);
    assert_eq!(e["contentType"], "image/png");
    assert_eq!(e["corpoHex"].as_str().unwrap(), hex(PNG));
}

#[test]
fn arquivo_que_sumiu_da_mensagem_clara() {
    let r = Requisicao {
        method: "POST".into(),
        url: "http://127.0.0.1:9/eco".into(),
        body_type: "binary".into(),
        binary_file: Some(ArquivoEscolhido {
            name: "sumiu.png".into(),
            path: "/tmp/aurafetch-nao-existe/sumiu.png".into(),
        }),
        ..Requisicao::default()
    };
    let erro = montar_com(&r, &Escopo::default(), &r.auth, &[]).unwrap_err();
    assert!(erro.contains("sumiu.png"), "{erro}");
}
// #endregion

// #region Respostas
#[test]
fn imagem_binario_e_sem_tipo() {
    let base = servidor();
    let png = get(format!("{base}/png"));
    assert_eq!((png.status, png.tipo), (200, "image"));
    assert_eq!(png.corpo, PNG);
    assert_eq!(exibicao::extensao(&png), "png");
    // Sem Content-Type, ou com octet-stream: a assinatura diz que é PNG
    assert_eq!(get(format!("{base}/png-sem-tipo")).tipo, "image");
    assert_eq!(get(format!("{base}/png-octet")).tipo, "image");
    let bin = get(format!("{base}/bin"));
    assert_eq!(bin.tipo, "binary");
    assert_eq!(bin.corpo, (0..=255u8).collect::<Vec<_>>());
    let tela = exibicao::corpo(&bin);
    assert!(tela.contains("00000000  00 01 02 03"), "{tela}");
    assert_eq!(exibicao::extensao(&bin), "bin");
    let pdf = get(format!("{base}/pdf"));
    assert_eq!((pdf.tipo, exibicao::extensao(&pdf)), ("pdf", "pdf"));
    let audio = get(format!("{base}/audio"));
    assert_eq!((audio.tipo, exibicao::extensao(&audio)), ("audio", "mp3"));
}

#[test]
fn gzip_chunked_e_charset() {
    let base = servidor();
    let g = get(format!("{base}/gzip"));
    assert_eq!(g.tipo, "json");
    assert!(exibicao::corpo(&g).contains("\"texto\": \"olá\""));
    let c = get(format!("{base}/chunked"));
    assert_eq!(
        String::from_utf8_lossy(&c.corpo),
        "primeiro-segundo-terceiro"
    );
    let l = get(format!("{base}/latin1"));
    assert_eq!(exibicao::corpo(&l), "ação");
}

#[test]
fn redirect_seguido_desligado_e_em_laco() {
    let base = servidor();
    let seguido = get(format!("{base}/redir"));
    assert_eq!((seguido.status, seguido.tipo), (200, "image"));
    let mut r = Requisicao {
        method: "GET".into(),
        url: format!("{base}/redir"),
        headers: vec![],
        ..Requisicao::default()
    };
    r.options = Opcoes {
        follow_redirects: Some(false),
        ..Opcoes::default()
    };
    let parado = enviar(&r);
    assert_eq!(parado.status, 302);
    assert!(
        parado
            .headers
            .iter()
            .any(|(k, v)| k == "location" && v == "/png")
    );
    // Em laço: para no máximo e mostra o último 302
    r.url = format!("{base}/redir-loop");
    r.options = Opcoes {
        max_redirects: Some(2),
        ..Opcoes::default()
    };
    assert_eq!(enviar(&r).status, 302);
}

#[test]
fn erros_4xx_e_5xx_sao_resposta() {
    let base = servidor();
    let n = get(format!("{base}/404"));
    assert_eq!((n.status, n.tipo), (404, "json"));
    assert!(exibicao::status(&n).starts_with("✖ 404 Not Found"));
    let s = get(format!("{base}/500"));
    assert_eq!(s.status, 500);
    assert_eq!(exibicao::corpo(&s), "falhou");
}
// #endregion

// #region Opções, cookies e OAuth
#[test]
fn prazo_da_requisicao() {
    let base = servidor();
    let mut r = Requisicao {
        method: "GET".into(),
        url: format!("{base}/lento"),
        headers: vec![],
        ..Requisicao::default()
    };
    r.options.timeout_ms = Some(500);
    let pedido = montar_com(&r, &Escopo::default(), &r.auth, &[]).unwrap();
    let inicio = std::time::Instant::now();
    let erro = envio::enviar(&pedido, Duration::from_secs(30)).unwrap_err();
    assert!(inicio.elapsed() < Duration::from_secs(2));
    assert!(erro.contains("Sem resposta"), "{erro}");
}

#[test]
fn proxy_socks_e_recusado() {
    let mut r = Requisicao {
        method: "GET".into(),
        url: "http://127.0.0.1:9/".into(),
        ..Requisicao::default()
    };
    r.options.proxy = Some("socks5://127.0.0.1:1080".into());
    let pedido = montar_com(&r, &Escopo::default(), &r.auth, &[]).unwrap();
    let erro = envio::enviar(&pedido, Duration::from_secs(5)).unwrap_err();
    assert!(erro.contains("SOCKS e outros esquemas não são suportados"), "{erro}");
}

#[test]
fn cookie_do_login_vai_no_redirect_e_fica_no_pote() {
    let base = servidor();
    let r = Requisicao {
        method: "GET".into(),
        url: format!("{base}/login"),
        headers: vec![],
        ..Requisicao::default()
    };
    let mut pedido = montar_com(&r, &Escopo::default(), &r.auth, &[]).unwrap();
    pedido.cookies = Some(cookies::Pote::default());
    let resposta = envio::enviar(&pedido, Duration::from_secs(5)).unwrap();
    assert_eq!(eco(&resposta)["cookie"], "sessao=s3cr3t0");
    let pote = resposta.cookies.unwrap();
    assert_eq!(pote.cookies.len(), 1);
    // A requisição seguinte leva o cookie
    pedido.url = format!("{base}/eco");
    pedido.cookies = Some(pote);
    let depois = envio::enviar(&pedido, Duration::from_secs(5)).unwrap();
    assert_eq!(eco(&depois)["cookie"], "sessao=s3cr3t0");
}

#[test]
fn oauth2_client_credentials() {
    let base = servidor();
    let config = OAuth2 {
        client_id: "{{id}}".into(),
        client_secret: "segredo".into(),
        access_token_url: format!("{base}/token"),
        ..OAuth2::default()
    };
    let v = |t: &str| t.replace("{{id}}", "cliente");
    let token = oauth2::obter_token(&config, &v, Duration::from_secs(5)).unwrap();
    assert_eq!(token.access_token, "tok-123");
    assert_eq!(token.expira_em, Some(3600));
    let errado = OAuth2 {
        client_secret: "outro".into(),
        ..config
    };
    let erro = oauth2::obter_token(&errado, &v, Duration::from_secs(5)).unwrap_err();
    assert!(
        erro.contains("Client ID ou Client Secret recusados"),
        "{erro}"
    );
}
// #endregion

// #region Download
#[test]
fn download_grande_em_arquivo_com_progresso_e_cancelar() {
    let base = servidor();
    let r = Requisicao {
        method: "GET".into(),
        url: format!("{base}/grande"),
        headers: vec![],
        ..Requisicao::default()
    };
    let pedido = montar_com(&r, &Escopo::default(), &r.auth, &[]).unwrap();
    let destino = temporario("grande.bin", b"");
    let mut arquivo = std::fs::File::create(&destino).unwrap();
    let progresso = Progresso::default();
    let cancelar = AtomicBool::new(false);
    let resposta = envio::baixar(
        &pedido,
        Duration::from_secs(60),
        &cancelar,
        &mut arquivo,
        &progresso,
    )
    .unwrap();
    assert_eq!(std::fs::metadata(&destino).unwrap().len(), GRANDE);
    assert_eq!(progresso.baixados.load(Ordering::SeqCst), GRANDE);
    assert_eq!(progresso.total.load(Ordering::SeqCst), GRANDE);
    assert_eq!(resposta.corpo.len(), envio::PREVIA_DOWNLOAD);
    assert!(!resposta.cortado);

    // Cancelar no meio solta o download
    let mut outro = std::fs::File::create(temporario("parcial.bin", b"")).unwrap();
    let progresso = Progresso::default();
    let cancelar = AtomicBool::new(false);
    let erro = std::thread::scope(|s| {
        s.spawn(|| {
            while progresso.baixados.load(Ordering::SeqCst) < 4 * 1024 * 1024 {
                std::thread::sleep(Duration::from_millis(5));
            }
            cancelar.store(true, Ordering::SeqCst);
        });
        envio::baixar(
            &pedido,
            Duration::from_secs(60),
            &cancelar,
            &mut outro,
            &progresso,
        )
    })
    .unwrap_err();
    assert_eq!(erro, envio::CANCELADO);
    assert!(progresso.baixados.load(Ordering::SeqCst) < GRANDE);
}
// #endregion

// Proxy HTTP com URL http://: vai direto ao proxy com a URL inteira (sem CONNECT)
#[test]
fn proxy_http_sem_connect() {
    use std::io::{Read, Write};
    let ouvinte = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    std::thread::spawn(move || {
        if let Ok((mut c, _)) = ouvinte.accept() {
            let mut buf = [0u8; 4096];
            let n = c.read(&mut buf).unwrap_or(0);
            let linha = String::from_utf8_lossy(&buf[..n]).lines().next().unwrap_or("").to_string();
            let _ = write!(c, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{linha}", linha.len());
        }
    });
    let mut r = Requisicao {
        method: "GET".into(),
        url: "http://exemplo.invalid:8080/x?y=1".into(),
        ..Requisicao::default()
    };
    r.options.proxy = Some(format!("127.0.0.1:{porta}"));
    let pedido = montar_com(&r, &Escopo::default(), &r.auth, &[]).unwrap();
    let resposta = envio::enviar(&pedido, Duration::from_secs(5)).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&resposta.corpo),
        "GET http://exemplo.invalid:8080/x?y=1 HTTP/1.1"
    );
}
