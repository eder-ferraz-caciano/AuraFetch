//! PTZ das câmeras Yoosee/GWIPC, que não falam ONVIF de verdade: um `SET_PARAMETER` RTSP com
//! `ptzCmd` no cabeçalho, na mesma porta do vídeo. Cada comando dá um passo (sem parar).

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use super::endereco::Endereco;

// #region Comando
// O nome do comando de cada direção (diagonal vira dois passos)
pub fn comandos(x: f64, y: f64) -> Vec<&'static str> {
    let mut lista = Vec::new();
    if x < 0.0 {
        lista.push("left");
    } else if x > 0.0 {
        lista.push("right");
    }
    if y > 0.0 {
        lista.push("up");
    } else if y < 0.0 {
        lista.push("down");
    }
    lista
}

// O pedido SET_PARAMETER (o formato que essas câmeras aceitam)
pub fn pedido(endereco: &Endereco, comando: &str) -> String {
    format!(
        "SET_PARAMETER {} RTSP/1.0\r\nCSeq: 1\r\nUser-Agent: AuraFetch\r\nAccept: application/sdp\r\nContent-Length: 0\r\nContent-Type: ptzCmd:{comando}\r\n\r\n",
        endereco.completo()
    )
}

// Manda os passos da direção; câmera calada também conta como enviado
pub fn mover(endereco: &Endereco, x: f64, y: f64) -> Result<String, String> {
    let mut respostas = Vec::new();
    for comando in comandos(x, y) {
        respostas.push(enviar(endereco, &pedido(endereco, comando))?);
    }
    Ok(respostas.join("; "))
}
// #endregion

// #region Auxiliares
// Abre a conexão, manda o pedido e lê a primeira linha da resposta
fn enviar(endereco: &Endereco, pedido: &str) -> Result<String, String> {
    let alvo = (endereco.host.as_str(), endereco.porta)
        .to_socket_addrs()
        .map_err(|e| {
            format!(
                "Não achei {}: {}",
                endereco.host,
                crate::compartilhado::rede::erro_pt(&e.to_string())
            )
        })?
        .next()
        .ok_or("Endereço sem IP")?;
    let mut conexao = TcpStream::connect_timeout(&alvo, Duration::from_secs(3)).map_err(|e| {
        format!(
            "A câmera não aceitou a conexão: {}",
            crate::compartilhado::rede::erro_pt(&e.to_string())
        )
    })?;
    conexao
        .set_read_timeout(Some(Duration::from_secs(3)))
        .map_err(|e| e.to_string())?;
    conexao.write_all(pedido.as_bytes()).map_err(|e| {
        format!(
            "Falhou ao enviar: {}",
            crate::compartilhado::rede::erro_pt(&e.to_string())
        )
    })?;
    let mut bytes = [0u8; 1024];
    let n = conexao.read(&mut bytes).unwrap_or(0);
    let resposta = String::from_utf8_lossy(&bytes[..n]);
    let linha = resposta.lines().next().unwrap_or_default().to_string();
    match linha.as_str() {
        "" => Ok("enviado (sem resposta)".into()),
        l if l.contains(" 200 ") => Ok("200 OK".into()),
        l => Err(format!("A câmera recusou: {l}")),
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::rtsp::endereco;
    use std::net::TcpListener;

    #[test]
    fn direcoes_e_pedido() {
        assert_eq!(comandos(-1.0, 1.0), ["left", "up"]);
        assert_eq!(comandos(0.0, -1.0), ["down"]);
        let e = endereco::ler("rtsp://admin:x@127.0.0.1:554/onvif1").unwrap();
        let p = pedido(&e, "up");
        assert!(p.starts_with("SET_PARAMETER rtsp://admin:x@127.0.0.1:554/onvif1 RTSP/1.0\r\n"));
        assert!(p.contains("Content-Type: ptzCmd:up\r\n") && p.ends_with("\r\n\r\n"));
    }

    #[test]
    fn envia_e_le_a_resposta() {
        let servidor = TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = servidor.local_addr().unwrap().port();
        let atende = std::thread::spawn(move || {
            let (mut c, _) = servidor.accept().unwrap();
            let mut b = [0u8; 512];
            let n = c.read(&mut b).unwrap();
            c.write_all(b"RTSP/1.0 200 OK\r\nCSeq: 1\r\n\r\n").unwrap();
            String::from_utf8_lossy(&b[..n]).to_string()
        });
        let e = endereco::ler(&format!("rtsp://127.0.0.1:{porta}/onvif1")).unwrap();
        assert_eq!(mover(&e, 1.0, 0.0).unwrap(), "200 OK");
        assert!(atende.join().unwrap().contains("ptzCmd:right"));
    }
}
// #endregion
