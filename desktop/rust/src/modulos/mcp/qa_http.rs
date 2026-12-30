//! Só em builds de QA (`--features qa`): as mesmas ferramentas por HTTP em 127.0.0.1, com token
//! (AURAFETCH_QA_TOKEN), para o testador às cegas. O app publicado não tem este código.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};

use super::ferramentas;

// #region Servidor
// `aura_fetch --mcp-http-qa PORTA`: GET /ferramentas e POST /chamar {"nome", "argumentos"}
pub fn rodar(porta: &str) -> i32 {
    let token = std::env::var("AURAFETCH_QA_TOKEN").unwrap_or_default();
    if token.trim().len() < 16 {
        eprintln!("aura_fetch --mcp-http-qa: defina AURAFETCH_QA_TOKEN (16+ caracteres)");
        return 1;
    }
    let Ok(porta) = porta.parse::<u16>() else {
        eprintln!("aura_fetch --mcp-http-qa: porta inválida");
        return 1;
    };
    let ouvinte = match TcpListener::bind(("127.0.0.1", porta)) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("aura_fetch --mcp-http-qa: {e}");
            return 1;
        }
    };
    for conexao in ouvinte.incoming().flatten() {
        let _ = atender(conexao, &token);
    }
    0
}

// Uma requisição (uma por conexão, corpo até 64 KB)
fn atender(mut c: TcpStream, token: &str) -> std::io::Result<()> {
    c.set_read_timeout(Some(std::time::Duration::from_secs(2)))?;
    let mut leitor = BufReader::new(c.try_clone()?);
    let mut linha = String::new();
    leitor.read_line(&mut linha)?;
    let (metodo, caminho) = {
        let mut p = linha.split_whitespace();
        (p.next().unwrap_or("").to_string(), p.next().unwrap_or("").to_string())
    };
    let mut tamanho = 0usize;
    let mut autorizado = false;
    let mut host_ok = false;
    let porta = c.local_addr().map(|a| a.port()).unwrap_or(0);
    loop {
        let mut h = String::new();
        if leitor.read_line(&mut h)? == 0 || h.trim().is_empty() {
            break;
        }
        let (k, v) = h.split_once(':').unwrap_or((&h, ""));
        match k.trim().to_ascii_lowercase().as_str() {
            "host" => host_ok = [format!("127.0.0.1:{porta}"), format!("localhost:{porta}")].contains(&v.trim().to_ascii_lowercase()),
            "content-length" => tamanho = v.trim().parse().unwrap_or(0),
            "authorization" => {
                let v = v.trim();
                let valor = v.get(..7).filter(|p| p.eq_ignore_ascii_case("bearer ")).map(|_| &v[7..]).unwrap_or("");
                autorizado = igual(valor.trim(), token);
            }
            _ => {}
        }
    }
    if !host_ok {
        return responder(&mut c, 421, "{\"erro\":\"host\"}");
    }
    if !autorizado {
        return responder(&mut c, 401, "{\"erro\":\"token\"}");
    }
    if tamanho > 64 * 1024 {
        return responder(&mut c, 413, "{\"erro\":\"grande demais\"}");
    }
    let mut corpo = vec![0u8; tamanho];
    leitor.read_exact(&mut corpo)?;
    match (metodo.as_str(), caminho.as_str()) {
        ("GET", "/ferramentas") => {
            let lista: Vec<_> = ferramentas::definicoes()
                .into_iter()
                .map(|d| serde_json::json!({"nome": d.nome, "descricao": d.descricao, "esquema": d.esquema, "so_leitura": d.so_leitura}))
                .collect();
            responder(&mut c, 200, &serde_json::Value::Array(lista).to_string())
        }
        ("POST", "/chamar") => {
            let Ok(pedido) = serde_json::from_slice::<serde_json::Value>(&corpo) else {
                return responder(&mut c, 400, "{\"erro\":\"JSON inválido\"}");
            };
            if pedido.as_object().is_none_or(|m| m.keys().any(|k| k != "nome" && k != "argumentos")) {
                return responder(&mut c, 400, "{\"erro\":\"envelope: só nome e argumentos\"}");
            }
            let nome = pedido["nome"].as_str().unwrap_or("").to_string();
            let r = match ferramentas::chamar(&nome, &pedido["argumentos"]) {
                Ok(v) => serde_json::json!({"ok": true, "resultado": v}),
                Err(e) => serde_json::json!({"ok": false, "erro": e}),
            };
            responder(&mut c, 200, &r.to_string())
        }
        _ => responder(&mut c, 404, "{\"erro\":\"rota\"}"),
    }
}

// Compara sem atalho (o tempo não revela o token)
fn igual(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

// Escreve a resposta JSON e fecha
fn responder(c: &mut TcpStream, status: u16, corpo: &str) -> std::io::Result<()> {
    write!(
        c,
        "HTTP/1.1 {status} X\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    )
}
// #endregion
