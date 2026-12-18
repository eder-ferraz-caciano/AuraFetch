//! Mandar a etiqueta para a impressora (TCP cru na porta 9100, como as Zebra e Datamax
//! esperam; o app antigo usava um POST HTTP) e a prévia exata do ZPL pelo Labelary, só quando
//! o usuário pede (o código da etiqueta sai da máquina).

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use crate::compartilhado::rede::ler_host;

// #region Impressão
// Envia o código para host:porta e devolve quantos bytes foram
pub fn imprimir(host: &str, porta: u16, codigo: &str) -> Result<usize, String> {
    let host = ler_host(host)?;
    if codigo.trim().is_empty() {
        return Err("Não há código para imprimir.".into());
    }
    let endereco = (host.as_str(), porta)
        .to_socket_addrs()
        .map_err(|e| {
            format!(
                "Não achei {host}: {}",
                crate::compartilhado::rede::erro_pt(&e.to_string())
            )
        })?
        .next()
        .ok_or_else(|| format!("Não achei {host}"))?;
    let mut conexao =
        TcpStream::connect_timeout(&endereco, Duration::from_secs(3)).map_err(|e| {
            format!(
                "A impressora {host}:{porta} não respondeu: {}",
                crate::compartilhado::rede::erro_pt(&e.to_string())
            )
        })?;
    conexao
        .set_write_timeout(Some(Duration::from_secs(5)))
        .map_err(|e| crate::compartilhado::rede::erro_pt(&e.to_string()))?;
    let bytes = codigo.replace("\r\n", "\n").replace('\n', "\r\n");
    conexao.write_all(bytes.as_bytes()).map_err(|e| {
        format!(
            "Falhou ao enviar: {}",
            crate::compartilhado::rede::erro_pt(&e.to_string())
        )
    })?;
    conexao
        .flush()
        .map_err(|e| crate::compartilhado::rede::erro_pt(&e.to_string()))?;
    Ok(bytes.len())
}
// #endregion

// #region Prévia exata (Labelary)
// O PNG da etiqueta ZPL renderizado pelo Labelary (8 dpmm, tamanho em cm)
pub fn previa_labelary(codigo: &str, largura_cm: f64, altura_cm: f64) -> Result<Vec<u8>, String> {
    let url = format!(
        "https://api.labelary.com/v1/printers/8dpmm/labels/{:.2}x{:.2}/0/",
        largura_cm / 2.54,
        altura_cm / 2.54
    );
    let resposta = ureq::post(&url)
        .timeout(Duration::from_secs(15))
        .set("Accept", "image/png")
        .set("Content-Type", "application/x-www-form-urlencoded")
        .send_string(codigo)
        .map_err(|e| format!("O Labelary recusou: {e}"))?;
    let mut png = Vec::new();
    resposta
        .into_reader()
        .take(10 * 1024 * 1024)
        .read_to_end(&mut png)
        .map_err(|e| crate::compartilhado::rede::erro_pt(&e.to_string()))?;
    Ok(png)
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn envia_por_tcp_com_crlf() {
        let servidor = TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = servidor.local_addr().unwrap().port();
        let recebe = std::thread::spawn(move || {
            let (mut c, _) = servidor.accept().unwrap();
            let mut texto = String::new();
            c.read_to_string(&mut texto).unwrap();
            texto
        });
        assert_eq!(imprimir("127.0.0.1", porta, "^XA\n^XZ").unwrap(), 8);
        assert_eq!(recebe.join().unwrap(), "^XA\r\n^XZ");
        assert!(imprimir("-oProxy", 9100, "x").is_err());
        assert!(imprimir("127.0.0.1", porta, "  ").is_err());
    }
}
// #endregion
