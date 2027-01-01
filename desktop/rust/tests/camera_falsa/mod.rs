//! A câmera RTSP falsa dos testes: H.265 interleaved, com as perdas e as manias pedidas.
//!
//! Cada conexão ganha uma thread, e criar thread espera a trava do carregador de bibliotecas:
//! enquanto o GStreamer carrega os plugins (dlopen), a câmera do mesmo processo fica calada.
//! Teste que mede o tempo da conversa RTSP vai em `rtsp_sessao.rs`, sem GStreamer.
#![allow(dead_code)]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// O vídeo sintético (90 quadros, um quadro-chave a cada 30).
pub const CENA: &[u8] = include_bytes!("../dados/cena_h265.h265");

// O endereço da câmera falsa
pub fn url(porta: u16) -> String {
    format!("rtsp://admin:teste@127.0.0.1:{porta}/onvif1")
}

// #region Câmera falsa
/// Como a câmera falsa se comporta.
#[derive(Clone)]
pub struct Camera {
    /// Recusa o DESCRIBE com 400 e não responde ao PLAY (Yoosee 38.x).
    pub sem_describe: bool,
    /// Pede Digest (admin / teste).
    pub com_senha: bool,
    /// Quadros que se perdem inteiros (posição no vídeo).
    pub perdidos: Vec<usize>,
    /// Quadros que perdem um pacote do meio.
    pub furados: Vec<usize>,
    /// O buraco aparece na numeração do RTP (perda na rede) ou não (perda na câmera).
    pub na_rede: bool,
    /// Pausa entre os quadros.
    pub pausa: Duration,
    /// Repete o vídeo sem parar.
    pub repete: bool,
    /// O vídeo servido.
    pub cena: Arc<Vec<u8>>,
    /// Quantos avisos de sessão viva e TEARDOWN chegaram.
    pub vivos: Arc<AtomicUsize>,
    pub encerradas: Arc<AtomicUsize>,
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            sem_describe: false,
            com_senha: false,
            perdidos: vec![],
            furados: vec![],
            na_rede: false,
            pausa: Duration::from_millis(4),
            repete: false,
            cena: Arc::new(CENA.to_vec()),
            vivos: Arc::default(),
            encerradas: Arc::default(),
        }
    }
}

impl Camera {
    // Põe a câmera no ar e devolve a porta
    pub fn ligar(&self, porta: u16) -> u16 {
        let ouvinte = TcpListener::bind(("127.0.0.1", porta)).unwrap();
        let porta = ouvinte.local_addr().unwrap().port();
        let camera = self.clone();
        thread::spawn(move || {
            for c in ouvinte.incoming().flatten() {
                let camera = camera.clone();
                thread::spawn(move || camera.atender(c));
            }
        });
        porta
    }

    // Conversa RTSP com quem conectou
    fn atender(&self, mut c: TcpStream) {
        let saida = Arc::new(Mutex::new(c.try_clone().unwrap()));
        let mut pendente = Vec::new();
        let mut b = [0u8; 4096];
        while let Ok(n) = c.read(&mut b) {
            if n == 0 {
                break;
            }
            pendente.extend_from_slice(&b[..n]);
            loop {
                // RTCP do player: pula
                if pendente.first() == Some(&b'$') {
                    if pendente.len() < 4 {
                        break;
                    }
                    let t = 4 + u16::from_be_bytes([pendente[2], pendente[3]]) as usize;
                    if pendente.len() < t {
                        break;
                    }
                    pendente.drain(..t);
                    continue;
                }
                let Some(fim) = pendente.windows(4).position(|j| j == b"\r\n\r\n") else {
                    break;
                };
                let pedido = String::from_utf8_lossy(&pendente[..fim]).to_string();
                pendente.drain(..fim + 4);
                if let Some(r) = self.responder(&pedido) {
                    // A ponte fecha logo depois do TEARDOWN: no Windows, a resposta já dá "conexão
                    // encerrada" aqui (como numa câmera de verdade), e a conversa acabou
                    if saida.lock().unwrap().write_all(r.as_bytes()).is_err() {
                        return;
                    }
                }
                if pedido.starts_with("PLAY") {
                    let (camera, saida) = (self.clone(), saida.clone());
                    thread::spawn(move || camera.transmitir(&saida));
                }
            }
        }
    }

    // A resposta a um pedido; None quando a câmera fica calada
    fn responder(&self, pedido: &str) -> Option<String> {
        let metodo = pedido.split_whitespace().next().unwrap_or_default();
        let campo = |nome: &str| {
            pedido
                .lines()
                .find_map(|l| l.strip_prefix(nome))
                .map(|v| v.trim().to_string())
        };
        let cseq = campo("CSeq:").unwrap_or_default();
        let resposta = |codigo: &str, extras: &str, corpo: &str| {
            Some(format!(
                "RTSP/1.0 {codigo}\r\nCSeq: {cseq}\r\n{extras}\r\n{corpo}"
            ))
        };
        let uri = pedido.split_whitespace().nth(1).unwrap_or_default();
        let autorizado = campo("Authorization:")
            .is_some_and(|a| a.contains(&format!("response=\"{}\"", digest(metodo, uri))));
        match metodo {
            "OPTIONS" => {
                return resposta(
                    "200 OK",
                    "Public: OPTIONS, DESCRIBE, SETUP, PLAY, TEARDOWN, GET_PARAMETER\r\n",
                    "",
                );
            }
            "DESCRIBE" if self.sem_describe => return resposta("400 Bad Request", "", ""),
            _ if self.com_senha && !autorizado => {
                return resposta(
                    "401 Unauthorized",
                    "WWW-Authenticate: Digest realm=\"teste\", nonce=\"abc\"\r\n",
                    "",
                );
            }
            _ => {}
        }
        match metodo {
            "DESCRIBE" if !uri.ends_with("/onvif1") => resposta("404 Not Found", "", ""),
            "DESCRIBE" => {
                let sdp = "v=0\r\no=- 0 0 IN IP4 127.0.0.1\r\ns=teste\r\nt=0 0\r\nm=video 0 RTP/AVP 98\r\na=rtpmap:98 H265/90000\r\na=control:trackID=1\r\n";
                resposta(
                    "200 OK",
                    &format!(
                        "Content-Type: application/sdp\r\nContent-Length: {}\r\n",
                        sdp.len()
                    ),
                    sdp,
                )
            }
            "SETUP" => match campo("Transport:") {
                Some(t) if t.contains("TCP") => resposta(
                    "200 OK",
                    &format!("Session: 77;timeout=9\r\nTransport: {t}\r\n"),
                    "",
                ),
                _ => resposta("461 Unsupported Transport", "", ""),
            },
            "PLAY" if self.sem_describe => None,
            "PLAY" => resposta("200 OK", "Session: 77\r\n", ""),
            "GET_PARAMETER" => {
                self.vivos.fetch_add(1, Ordering::SeqCst);
                resposta("200 OK", "Session: 77\r\n", "")
            }
            "TEARDOWN" => {
                self.encerradas.fetch_add(1, Ordering::SeqCst);
                resposta("200 OK", "", "")
            }
            _ => resposta("200 OK", "", ""),
        }
    }

    // Manda o vídeo em RTP interleaved, com as perdas pedidas
    fn transmitir(&self, saida: &Mutex<TcpStream>) {
        let quadros = quadros(&self.cena);
        let carga = if self.sem_describe { 96 } else { 98 };
        let (mut sequencia, mut tempo) = (65500u16, 0u32);
        loop {
            for (i, quadro) in quadros.iter().enumerate() {
                tempo = tempo.wrapping_add(6000);
                thread::sleep(self.pausa);
                let partes = pacotes(quadro);
                let ultimo = partes.len() - 1;
                let meio = partes.len() / 2;
                let mut fora = Vec::new();
                for (k, conteudo) in partes.iter().enumerate() {
                    let perdido =
                        self.perdidos.contains(&i) || (self.furados.contains(&i) && k == meio);
                    if !perdido || self.na_rede {
                        sequencia = sequencia.wrapping_add(1);
                    }
                    if perdido {
                        continue;
                    }
                    let marcador = if k == ultimo { 0x80 } else { 0 };
                    fora.extend([b'$', 0]);
                    fora.extend((conteudo.len() as u16 + 12).to_be_bytes());
                    fora.extend([0x80, carga | marcador]);
                    fora.extend(sequencia.to_be_bytes());
                    fora.extend(tempo.to_be_bytes());
                    fora.extend([9, 9, 9, 9]);
                    fora.extend(conteudo);
                }
                if saida.lock().unwrap().write_all(&fora).is_err() {
                    return;
                }
            }
            if !self.repete {
                // O fim do vídeo fecha a conexão: o player termina
                thread::sleep(Duration::from_millis(300));
                let _ = saida.lock().unwrap().shutdown(std::net::Shutdown::Both);
                return;
            }
        }
    }
}

// A resposta Digest certa para admin / teste
fn digest(metodo: &str, uri: &str) -> String {
    use md5::{Digest, Md5};
    let md5 = |t: String| -> String {
        Md5::digest(t.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    let (ha1, ha2) = (
        md5("admin:teste:teste".into()),
        md5(format!("{metodo}:{uri}")),
    );
    md5(format!("{ha1}:abc:{ha2}"))
}

// Os quadros do vídeo: os NALs de cada um (os parâmetros vão com o quadro seguinte)
pub fn quadros(cena: &[u8]) -> Vec<Vec<Vec<u8>>> {
    let inicios: Vec<usize> = (0..cena.len() - 2)
        .filter(|&i| cena[i..i + 3] == [0, 0, 1])
        .collect();
    let mut quadros: Vec<Vec<Vec<u8>>> = Vec::new();
    let mut atual: Vec<Vec<u8>> = Vec::new();
    let mut tem_slice = false;
    for (k, &i) in inicios.iter().enumerate() {
        let mut fim = inicios.get(k + 1).copied().unwrap_or(cena.len());
        while k + 1 < inicios.len() && cena[fim - 1] == 0 {
            fim -= 1;
        }
        let nal = cena[i + 3..fim].to_vec();
        let slice = (nal[0] >> 1) & 0x3F <= 31;
        if tem_slice && (!slice || nal[2] & 0x80 != 0) {
            quadros.push(std::mem::take(&mut atual));
            tem_slice = false;
        }
        tem_slice |= slice;
        atual.push(nal);
    }
    quadros.push(atual);
    quadros
}

// Os conteúdos RTP de um quadro: NAL inteiro, ou FU em pedaços de até 600 bytes
fn pacotes(nals: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let mut fora = Vec::new();
    for nal in nals {
        if nal.len() <= 600 {
            fora.push(nal.clone());
            continue;
        }
        let tipo = (nal[0] >> 1) & 0x3F;
        let pedacos: Vec<&[u8]> = nal[2..].chunks(600).collect();
        for (k, p) in pedacos.iter().enumerate() {
            let marca =
                if k == 0 { 0x80 } else { 0 } | if k + 1 == pedacos.len() { 0x40 } else { 0 };
            let mut c = vec![(nal[0] & 0x81) | (49 << 1), nal[1], marca | tipo];
            c.extend_from_slice(p);
            fora.push(c);
        }
    }
    fora
}
// #endregion
