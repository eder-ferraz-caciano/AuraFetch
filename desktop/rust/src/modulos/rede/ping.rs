//! Ping pelo programa do sistema, com os argumentos certos para cada plataforma (o antigo
//! usava `-n`/`-w` do Windows em todo lugar) e o host validado antes (sem injeção de opção).
//! Mais o teste de porta TCP, que não depende de ICMP.

use std::net::{TcpStream, ToSocketAddrs};
use std::process::Command;
use std::time::{Duration, Instant};

use crate::compartilhado::rede::ler_host;

// #region Ping
// Manda `vezes` pings (1 a 10) e devolve a saída do sistema e o tempo médio
pub fn pingar(texto: &str, vezes: u32) -> Result<(String, Option<f64>), String> {
    let host = ler_host(texto)?;
    let vezes = vezes.clamp(1, 10).to_string();
    let argumentos: [&str; 4] = if cfg!(windows) {
        ["-n", &vezes, "-w", "5000"]
    } else {
        ["-c", &vezes, "-W", "5"]
    };
    let saida = Command::new("ping")
        .args(argumentos)
        .arg(&host)
        .output()
        .map_err(|e| format!("Não foi possível rodar o ping: {e}"))?;
    let texto = format!(
        "{}{}",
        String::from_utf8_lossy(&saida.stdout),
        String::from_utf8_lossy(&saida.stderr)
    );
    let tempos = tempos(&texto);
    let media = (!tempos.is_empty()).then(|| tempos.iter().sum::<f64>() / tempos.len() as f64);
    if !saida.status.success() && media.is_none() {
        return Err(format!("Sem resposta de {host}.\n\n{}", texto.trim()));
    }
    Ok((texto.trim().to_string(), media))
}

// Os tempos "time=12.3 ms" / "tempo=12ms" / "time<1ms" de cada resposta
fn tempos(saida: &str) -> Vec<f64> {
    let mut lista = Vec::new();
    for linha in saida.lines() {
        let posicao = ["time=", "tempo=", "time<", "tempo<"]
            .iter()
            .find_map(|chave| linha.find(chave).map(|i| i + chave.len()));
        if let Some(inicio) = posicao {
            let numero: String = linha[inicio..]
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
                .collect();
            if let Ok(valor) = numero.replace(',', ".").parse::<f64>() {
                lista.push(valor);
            }
        }
    }
    lista
}
// #endregion

// #region Porta TCP
// Tenta abrir a porta TCP e devolve o tempo da conexão em ms
pub fn testar_porta(texto: &str, porta: u16) -> Result<f64, String> {
    let host = ler_host(texto)?;
    let destino = (host.as_str(), porta)
        .to_socket_addrs()
        .map_err(|e| format!("Não achei {host}: {e}"))?
        .next()
        .ok_or_else(|| format!("Não achei {host}"))?;
    let inicio = Instant::now();
    TcpStream::connect_timeout(&destino, Duration::from_secs(5))
        .map_err(|e| format!("{host}:{porta} fechada ou filtrada ({e})"))?;
    Ok(inicio.elapsed().as_secs_f64() * 1000.0)
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_tempos_em_varios_idiomas() {
        let saida = "64 bytes from 1.1.1.1: icmp_seq=1 ttl=57 time=12.4 ms\nResposta de 1.1.1.1: bytes=32 tempo=10ms TTL=57\nReply: time<1ms";
        assert_eq!(tempos(saida), vec![12.4, 10.0, 1.0]);
    }

    #[test]
    fn recusa_opcao_no_host() {
        assert!(pingar("-f 127.0.0.1", 1).is_err());
    }

    #[test]
    fn porta_local_aberta() {
        let ouvinte = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = ouvinte.local_addr().unwrap().port();
        assert!(testar_porta("127.0.0.1", porta).is_ok());
    }
}
// #endregion
