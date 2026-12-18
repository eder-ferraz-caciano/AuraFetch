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
    let rodar = |extra: &[&str]| {
        Command::new("ping")
            .args(extra)
            .args(argumentos)
            .arg(&host)
            .output()
            .map_err(|e| format!("Não foi possível rodar o ping: {e}"))
    };
    let mut saida = rodar(&[])?;
    // `localhost` e nomes com IPv6 e IPv4: sem resposta pelo primeiro, tenta o IPv4
    if !saida.status.success() && !cfg!(windows) {
        if let Ok(v4) = rodar(&["-4"]) {
            if v4.status.success() {
                saida = v4;
            }
        }
    }
    let texto = format!(
        "{}{}",
        String::from_utf8_lossy(&saida.stdout),
        String::from_utf8_lossy(&saida.stderr)
    );
    let tempos = tempos(&texto);
    let media = (!tempos.is_empty()).then(|| tempos.iter().sum::<f64>() / tempos.len() as f64);
    if !saida.status.success() && media.is_none() {
        let minusculo = texto.to_lowercase();
        let sem_nome = [
            "not known",
            "desconhecido",
            "could not find host",
            "unknown host",
            "não conhecido",
        ]
        .iter()
        .any(|t| minusculo.contains(t));
        if sem_nome {
            return Err(format!(
                "Nome não encontrado: {host} (o DNS não conhece esse nome)."
            ));
        }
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
    if porta == 0 {
        return Err("A porta 0 não existe: use de 1 a 65535.".into());
    }
    let destinos: Vec<_> = (host.as_str(), porta)
        .to_socket_addrs()
        .map_err(|_| format!("Nome não encontrado: {host}."))?
        .collect();
    if destinos.is_empty() {
        return Err(format!("Nome não encontrado: {host}."));
    }
    // Tenta cada endereço (o IPv6 e o IPv4 do localhost, por exemplo) até um aceitar
    let mut ultimo = String::new();
    for destino in destinos {
        let inicio = Instant::now();
        match TcpStream::connect_timeout(&destino, Duration::from_secs(5)) {
            Ok(_) => return Ok(inicio.elapsed().as_secs_f64() * 1000.0),
            Err(e) => ultimo = traduzir_erro(&e),
        }
    }
    Err(format!(
        "{} fechada ou filtrada ({ultimo}).",
        crate::compartilhado::rede::host_porta(&host, porta)
    ))
}

// O erro de conexão em português
fn traduzir_erro(erro: &std::io::Error) -> String {
    use std::io::ErrorKind::*;
    match erro.kind() {
        ConnectionRefused => "conexão recusada".into(),
        TimedOut | WouldBlock => "sem resposta em 5 s".into(),
        HostUnreachable | NetworkUnreachable => "destino inalcançável".into(),
        PermissionDenied => "sem permissão".into(),
        _ => erro.to_string(),
    }
}

// Lê a porta digitada: número de 1 a 65535
pub fn ler_porta(texto: &str) -> Result<u16, String> {
    // Como i64, o "-1" e o 99999999999 são números fora da faixa, não "não é um número"
    match texto.trim().parse::<i64>() {
        Ok(p @ 1..=65535) => Ok(p as u16),
        Ok(_) => Err(format!(
            "Porta fora do intervalo: {} (use de 1 a 65535).",
            crate::compartilhado::texto::valor(texto.trim())
        )),
        Err(_) if texto.trim().is_empty() => Err("Informe a porta (de 1 a 65535).".into()),
        Err(_) => Err(format!(
            "Porta inválida: \"{}\" não é um número.",
            crate::compartilhado::texto::valor(texto.trim())
        )),
    }
}

// Milissegundos com vírgula decimal (pt-BR): 0,4 ms
pub fn ms(valor: f64) -> String {
    // Abaixo de 1 ms, uma casa só dá "0,0": mostra três
    let texto = if valor < 1.0 {
        format!("{valor:.3} ms")
    } else {
        format!("{valor:.1} ms")
    };
    texto.replace('.', ",")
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

    #[test]
    fn porta_e_ms() {
        assert_eq!(ler_porta("443"), Ok(443));
        for ruim in ["", "abc", "0", "99999", "-5"] {
            assert!(ler_porta(ruim).is_err(), "{ruim}");
        }
        assert_eq!(ms(0.03), "0,030 ms");
        assert_eq!(ms(12.34), "12,3 ms");
    }
}
// #endregion
