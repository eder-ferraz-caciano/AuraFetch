//! O caminho padrão (DESCRIBE → SETUP → PLAY) da ponte: a câmera H.265 que aceita o DESCRIBE
//! também passa pela ponte local, para o vídeo dela ganhar a emenda dos quadros perdidos
//! (`emenda_rtp.rs`). A ponte faz a autenticação e mantém a sessão viva; o player só vê
//! 127.0.0.1, sem a senha.

use std::io::Write;
use std::net::{Shutdown, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use base64::Engine;

use super::endereco::Endereco;
use super::ponte;
use super::sonda::{Resposta, autorizar_pedido, ler_resposta};

// #region Tipos
/// O vídeo H.265 que o SDP da câmera descreve.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Video {
    pub payload: u8,
    /// Os parâmetros do `a=fmtp`, como vieram.
    pub fmtp: String,
    /// O endereço da trilha (SETUP) e o do conjunto (PLAY, TEARDOWN).
    pub trilha: String,
    pub conjunto: String,
    /// VPS, SPS e PPS que vieram no SDP.
    pub parametros: Vec<Vec<u8>>,
}

/// Uma sessão aberta na câmera pelo caminho padrão. Soltar manda o TEARDOWN.
pub struct Sessao {
    conexao: TcpStream,
    endereco: Endereco,
    pub video: Video,
    /// Os canais interleaved que a câmera vai usar.
    pub canais: (u8, u8),
    id: String,
    /// O último WWW-Authenticate (o nonce muda no meio da sessão em algumas câmeras).
    pub desafio: Arc<Mutex<String>>,
    cseq: u32,
    metodo_vivo: &'static str,
    intervalo: Duration,
    ultimo_vivo: Instant,
}
// #endregion

// #region Sessão
impl Sessao {
    // Descreve o vídeo e reserva a trilha por TCP (OPTIONS, DESCRIBE, SETUP); o PLAY fica
    // para quando o player pedir
    pub fn preparar(endereco: &Endereco) -> Result<Sessao, String> {
        let base = endereco.sem_credenciais();
        let mut s = Sessao {
            conexao: ponte::conectar(&endereco.host, endereco.porta)?,
            endereco: endereco.clone(),
            video: Video {
                payload: 96,
                fmtp: String::new(),
                trilha: base.clone(),
                conjunto: base.clone(),
                parametros: Vec::new(),
            },
            canais: (0, 1),
            id: String::new(),
            desafio: Arc::default(),
            cseq: 0,
            metodo_vivo: "OPTIONS",
            intervalo: Duration::from_secs(20),
            ultimo_vivo: Instant::now(),
        };
        ponte::contar(endereco, true);
        let (opcoes, _) = s.pedir("OPTIONS", &base, "")?;
        if opcoes
            .cabecalho("Public")
            .is_some_and(|p| p.contains("GET_PARAMETER"))
        {
            s.metodo_vivo = "GET_PARAMETER";
        }
        let (descricao, _) = s.pedir("DESCRIBE", &base, "Accept: application/sdp\r\n")?;
        let raiz = descricao
            .cabecalho("Content-Base")
            .or(descricao.cabecalho("Content-Location"))
            .filter(|b| b.to_ascii_lowercase().starts_with("rtsp://"))
            .unwrap_or(&base)
            .to_string();
        s.video = ler_video(&descricao.corpo, &raiz)
            .ok_or("O SDP da câmera não traz um vídeo H.265 que a ponte entenda.")?;
        let trilha = s.video.trilha.clone();
        let (setup, _) = s.pedir(
            "SETUP",
            &trilha,
            "Transport: RTP/AVP/TCP;unicast;interleaved=0-1\r\n",
        )?;
        let mut partes = setup.cabecalho("Session").unwrap_or_default().split(';');
        s.id = partes.next().unwrap_or_default().trim().to_string();
        let prazo = partes
            .find_map(|p| p.trim().strip_prefix("timeout="))
            .and_then(|t| t.trim().parse().ok())
            .unwrap_or(60u64);
        // Três avisos por prazo: um que falhe não derruba a sessão
        s.intervalo = Duration::from_secs((prazo / 3).clamp(3, 20));
        if let Some(t) = setup.cabecalho("Transport") {
            s.canais = ponte::canais_tcp(t).ok_or("A câmera não aceitou o vídeo por TCP.")?;
        }
        Ok(s)
    }

    // Começa o vídeo: devolve o que já veio junto da resposta
    pub fn tocar(&mut self) -> Result<Vec<u8>, String> {
        let conjunto = self.video.conjunto.clone();
        let (_, sobra) = self.pedir("PLAY", &conjunto, "Range: npt=0.000-\r\n")?;
        self.ultimo_vivo = Instant::now();
        Ok(sobra)
    }

    // Outra ponta da conexão, para ler o vídeo
    pub fn leitura(&self) -> std::io::Result<TcpStream> {
        self.conexao.try_clone()
    }

    // Avisa a câmera, de tempos em tempos, que ainda tem alguém vendo (a resposta chega no
    // meio do vídeo e fica na ponte)
    pub fn manter_viva(&mut self) {
        if self.ultimo_vivo.elapsed() < self.intervalo {
            return;
        }
        self.ultimo_vivo = Instant::now();
        let conjunto = self.video.conjunto.clone();
        if let Ok(texto) = self.montar(self.metodo_vivo, &conjunto, "") {
            let _ = self.conexao.write_all(texto.as_bytes());
        }
    }

    // Manda um pedido, respondendo o desafio de senha uma vez, e exige 2xx
    fn pedir(
        &mut self,
        metodo: &'static str,
        uri: &str,
        extras: &str,
    ) -> Result<(Resposta, Vec<u8>), String> {
        for tentativa in 0..2 {
            let texto = self.montar(metodo, uri, extras)?;
            let (resposta, sobra) = ponte::trocar_com_sobra(&mut self.conexao, &texto)?;
            if resposta.codigo == 401 && tentativa == 0 && guardar_desafio(&self.desafio, &resposta)
            {
                continue;
            }
            if resposta.codigo / 100 != 2 {
                return Err(format!(
                    "A câmera respondeu {} ao {metodo}.",
                    resposta.codigo
                ));
            }
            return Ok((resposta, sobra));
        }
        Err(format!("A câmera recusou a senha no {metodo}."))
    }

    // O texto do próximo pedido, com a autorização e a sessão
    fn montar(&mut self, metodo: &str, uri: &str, extras: &str) -> Result<String, String> {
        self.cseq += 1;
        let desafio = self.desafio.lock().map(|d| d.clone()).unwrap_or_default();
        let autorizacao = if desafio.is_empty() || self.endereco.usuario.is_empty() {
            String::new()
        } else {
            autorizar_pedido(&desafio, &self.endereco, metodo, uri)?
        };
        let sessao = if self.id.is_empty() {
            String::new()
        } else {
            format!("Session: {}\r\n", self.id)
        };
        Ok(ponte::pedido(
            metodo,
            uri,
            self.cseq,
            &autorizacao,
            &format!("{sessao}{extras}"),
        ))
    }
}

impl Drop for Sessao {
    // Encerra a sessão na câmera e libera a vez da próxima
    fn drop(&mut self) {
        if !self.id.is_empty() {
            let conjunto = self.video.conjunto.clone();
            if let Ok(mut conexao) = self.conexao.try_clone() {
                ponte::despedir(&mut conexao, |desafio| {
                    // Um desafio novo (o nonce venceu) troca o guardado
                    if let (Some(d), Ok(mut guardado)) = (desafio, self.desafio.lock()) {
                        *guardado = d.to_string();
                    }
                    let texto = self.montar("TEARDOWN", &conjunto, "").ok()?;
                    Some((texto, self.cseq))
                });
            }
        }
        let _ = self.conexao.shutdown(Shutdown::Both);
        ponte::contar(&self.endereco, false);
    }
}

// Guarda o WWW-Authenticate de um 401; false se a resposta não trouxe nenhum
fn guardar_desafio(desafio: &Mutex<String>, resposta: &Resposta) -> bool {
    // Com Basic e Digest oferecidos, fica o Digest
    let ofertas: Vec<&str> = resposta
        .cabecalhos
        .iter()
        .filter(|(n, _)| n.eq_ignore_ascii_case("WWW-Authenticate"))
        .map(|(_, v)| v.as_str())
        .collect();
    let escolhido = ofertas
        .iter()
        .find(|v| v.to_ascii_lowercase().starts_with("digest"))
        .or(ofertas.first());
    match (escolhido, desafio.lock()) {
        (Some(v), Ok(mut d)) => {
            *d = v.to_string();
            true
        }
        _ => false,
    }
}

// Uma resposta que chegou no meio do vídeo: 401 traz o nonce novo para o próximo aviso
pub fn resposta_no_video(desafio: &Mutex<String>, texto: &str) {
    if let Ok(r) = ler_resposta(texto)
        && r.codigo == 401
    {
        guardar_desafio(desafio, &r);
    }
}
// #endregion

// #region SDP
// O primeiro vídeo do SDP, se for H.265
pub fn ler_video(sdp: &str, raiz: &str) -> Option<Video> {
    let linhas: Vec<&str> = sdp.lines().map(str::trim).collect();
    let comeco = linhas.iter().position(|l| l.starts_with("m=video"))?;
    let fim = linhas[comeco + 1..]
        .iter()
        .position(|l| l.starts_with("m="))
        .map_or(linhas.len(), |i| comeco + 1 + i);
    let midia = &linhas[comeco..fim];
    let payload: u8 = midia[0].split_whitespace().nth(3)?.parse().ok()?;
    // O valor de `a=nome:payload valor` desta mídia
    let atributo = |nome: &str| {
        midia.iter().find_map(|l| {
            let (p, v) = l
                .strip_prefix("a=")?
                .strip_prefix(nome)?
                .strip_prefix(':')?
                .split_once(' ')?;
            (p.trim().parse() == Ok(payload)).then(|| v.trim())
        })
    };
    if !atributo("rtpmap")?.eq_ignore_ascii_case("H265/90000") {
        return None;
    }
    let fmtp = atributo("fmtp").unwrap_or_default().to_string();
    let mut parametros = Vec::new();
    for p in fmtp.split(';') {
        let Some((nome, valor)) = p.trim().split_once('=') else {
            continue;
        };
        match nome.trim().to_ascii_lowercase().as_str() {
            // Com pacotes fora de ordem de decodificação, a emenda não sabe ler os NALs
            "sprop-max-don-diff" if valor.trim() != "0" => return None,
            "sprop-vps" | "sprop-sps" | "sprop-pps" => parametros.extend(
                valor
                    .split(',')
                    .filter_map(|v| {
                        base64::engine::general_purpose::STANDARD
                            .decode(v.trim())
                            .ok()
                    })
                    .filter(|n| !n.is_empty()),
            ),
            _ => {}
        }
    }
    let controle = |linhas: &[&str]| {
        linhas
            .iter()
            .find_map(|l| l.strip_prefix("a=control:"))
            .map(|c| c.trim().to_string())
    };
    let conjunto = juntar(raiz, controle(&linhas[..comeco]).as_deref().unwrap_or("*"));
    let trilha = juntar(raiz, controle(midia).as_deref().unwrap_or("*"));
    Some(Video {
        payload,
        fmtp,
        trilha,
        conjunto,
        parametros,
    })
}

// O endereço de um `a=control`: absoluto, `*` (a própria raiz) ou relativo à raiz
fn juntar(raiz: &str, controle: &str) -> String {
    if controle == "*" || controle.is_empty() {
        raiz.to_string()
    } else if controle.to_ascii_lowercase().starts_with("rtsp://") {
        controle.to_string()
    } else {
        format!("{}/{}", raiz.trim_end_matches('/'), controle)
    }
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_o_video_h265_do_sdp() {
        let sdp = "v=0\r\na=control:*\r\nm=audio 0 RTP/AVP 8\r\na=control:trackID=2\r\nm=video 0 RTP/AVP 98\r\na=rtpmap:98 H265/90000\r\na=fmtp:98 profile-id=1; sprop-sps=QgEB; sprop-pps=RAE=\r\na=control:trackID=1\r\n";
        let v = ler_video(sdp, "rtsp://c:554/live/").unwrap();
        assert_eq!(v.payload, 98);
        assert_eq!(v.trilha, "rtsp://c:554/live/trackID=1");
        assert_eq!(v.conjunto, "rtsp://c:554/live/");
        assert_eq!(v.parametros, vec![vec![0x42, 1, 1], vec![0x44, 1]]);
        // H.264 e pacotes fora de ordem ficam com o player direto
        assert!(ler_video(&sdp.replace("H265", "H264"), "rtsp://c/").is_none());
        assert!(
            ler_video(
                &sdp.replace("profile-id=1", "sprop-max-don-diff=2"),
                "rtsp://c/"
            )
            .is_none()
        );
        assert!(ler_video("", "rtsp://c/").is_none());
        assert_eq!(juntar("rtsp://c/a", "rtsp://c/a/t1"), "rtsp://c/a/t1");
    }
}
