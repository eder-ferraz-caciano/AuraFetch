//! Torneira de quadros: um decodificador registrado no Aylis (o de `gstreamer.rs`) que
//! guarda o último quadro decodificado do vídeo RTSP. A foto e a detecção de objetos leem
//! daqui, sem abrir outra sessão na câmera (a Yoosee aceita uma só). Guardar é clonar um
//! `Arc`: o player não espera ninguém, e quem lê sempre pega o quadro mais novo (os que
//! ninguém leu a tempo ficam para trás, que é o descarte sob carga).

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use aylis::media::{Frame, MediaSource, VideoDecoder, VideoDecoderFactory, VideoInfo};

use super::gstreamer::VideoRtsp;

// #region Estado
/// O último quadro e o número dele (cresce a cada quadro, para quem lê saber se é novo).
static ULTIMO: Mutex<Option<(u64, Frame)>> = Mutex::new(None);
/// O contador dos quadros: nunca volta, nem quando o vídeo troca (quem leu o quadro 220 do
/// vídeo anterior e pede "depois do 220" tem de receber o primeiro do vídeo novo).
static CONTADOR: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// O tamanho do vídeo aberto (largura nos 32 bits de cima; 0: ainda sem imagem).
static TAMANHO: AtomicU64 = AtomicU64::new(0);
// #endregion

// #region Leitura
// A largura e a altura do vídeo aberto; None sem imagem
pub fn tamanho() -> Option<(u32, u32)> {
    let t = TAMANHO.load(Ordering::SeqCst);
    (t != 0).then_some(((t >> 32) as u32, t as u32))
}

/// Um quadro em RGBA, pronto para a foto ou para a detecção.
#[derive(Clone)]
pub struct Quadro {
    pub numero: u64,
    pub largura: u32,
    pub altura: u32,
    pub rgba: Vec<u8>,
}

// O último quadro, se for mais novo que `depois_de` (None: nenhum novo desde então)
pub fn ultimo(depois_de: u64) -> Option<Quadro> {
    let (numero, frame) = {
        let guarda = ULTIMO.lock().ok()?;
        let (numero, frame) = guarda.as_ref()?;
        if *numero <= depois_de {
            return None;
        }
        (*numero, frame.clone())
    };
    // A conversão fica fora da trava: o player não espera por ela
    let (largura, altura, pixels) = frame.image.source().to_rgba8()?;
    Some(Quadro {
        numero,
        largura,
        altura,
        rgba: pixels.into_owned(),
    })
}

// Quantos quadros o vídeo já entregou (o vigia vê se a imagem parou com o relógio andando)
pub fn contagem() -> u64 {
    CONTADOR.load(std::sync::atomic::Ordering::SeqCst)
}

// Esquece o quadro guardado (o vídeo parou: a foto não pode sair de um vídeo antigo)
pub fn esquecer() {
    if let Ok(mut guarda) = ULTIMO.lock() {
        *guarda = None;
    }
    TAMANHO.store(0, Ordering::SeqCst);
}

// Guarda um quadro (a torneira chama; público para os testes)
pub fn guardar(frame: &Frame) {
    if frame.gpu.is_some() {
        return;
    }
    if let Ok(mut guarda) = ULTIMO.lock() {
        let numero = CONTADOR.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
        *guarda = Some((numero, frame.clone()));
    }
}
// #endregion

// #region Decodificador
// Registra a torneira no Aylis (uma vez, na abertura do app)
pub fn instalar() {
    static FEITO: std::sync::Once = std::sync::Once::new();
    FEITO.call_once(|| aylis::media::register_decoder(Torneira));
}

/// A fábrica: só aceita RTSP; o resto segue para o decodificador do sistema.
struct Torneira;

impl VideoDecoderFactory for Torneira {
    fn name(&self) -> &str {
        "AuraFetch (quadros do RTSP)"
    }

    fn open(&self, source: &MediaSource) -> Result<Box<dyn VideoDecoder>, String> {
        let rtsp = matches!(source, MediaSource::File(p)
            if p.to_string_lossy().to_ascii_lowercase().starts_with("rtsp://"));
        if !rtsp {
            return Err("não é RTSP".into());
        }
        let geracao = GERACAO.load(Ordering::SeqCst);
        let cancelado = move || GERACAO.load(Ordering::SeqCst) != geracao;
        // Espera o vídeo anterior terminar. O player do Aylis usa a mesma fila para os dois: o
        // antigo, terminando depois, marcava "fim" no novo, que congelava no primeiro quadro
        let limite = Instant::now() + Duration::from_secs(3);
        while ABERTOS.load(Ordering::SeqCst) > 0 && Instant::now() < limite && !cancelado() {
            std::thread::sleep(Duration::from_millis(10));
        }
        // Daqui em diante, falhar também é "abrir": com um erro, o Aylis tentaria o decodificador
        // dele, que abre outra sessão na câmera e espera a imagem para sempre
        if cancelado() {
            return Ok(Box::new(Fechado("cancelado".into())));
        }
        let aberto = Aberto::novo();
        esquecer();
        match VideoRtsp::abrir(&endereco_da_fonte(source), Box::new(cancelado)) {
            Ok(interno) => Ok(Box::new(Embrulho {
                interno,
                _aberto: aberto,
            })),
            Err(erro) => Ok(Box::new(Fechado(erro))),
        }
    }
}

// O endereço da fonte
fn endereco_da_fonte(fonte: &MediaSource) -> String {
    match fonte {
        MediaSource::File(p) => p.to_string_lossy().into_owned(),
        MediaSource::Bytes { .. } => String::new(),
    }
}

/// Quantos vídeos RTSP ainda não foram soltos (abrindo ou tocando).
static ABERTOS: AtomicUsize = AtomicUsize::new(0);
/// Muda a cada Parar: quem abriu antes desiste.
static GERACAO: AtomicU64 = AtomicU64::new(0);

/// Conta um vídeo aberto enquanto existir.
struct Aberto;

impl Aberto {
    // Mais um vídeo aberto
    fn novo() -> Self {
        ABERTOS.fetch_add(1, Ordering::SeqCst);
        Aberto
    }
}

impl Drop for Aberto {
    fn drop(&mut self) {
        ABERTOS.fetch_sub(1, Ordering::SeqCst);
    }
}

// Cancela os vídeos abertos ou abrindo (o Parar)
pub fn cancelar() {
    GERACAO.fetch_add(1, Ordering::SeqCst);
}

// Quantos vídeos ainda não foram soltos (para os testes)
pub fn abertos() -> usize {
    ABERTOS.load(Ordering::SeqCst)
}

/// Um vídeo que não abriu: termina na hora, com o motivo.
struct Fechado(String);

impl VideoDecoder for Fechado {
    fn info(&self) -> VideoInfo {
        VideoInfo::default()
    }
    fn seek(&mut self, _segundos: f64) {}
    fn next_frame(&mut self) -> Option<Frame> {
        None
    }
    fn error(&self) -> Option<String> {
        Some(self.0.clone())
    }
}

/// O decodificador do RTSP, guardando cada quadro na saída. O `interno` é solto antes da conta.
struct Embrulho {
    interno: VideoRtsp,
    _aberto: Aberto,
}

impl VideoDecoder for Embrulho {
    fn info(&self) -> VideoInfo {
        self.interno.info()
    }
    fn seek(&mut self, seconds: f64) {
        self.interno.seek(seconds);
    }
    fn next_frame(&mut self) -> Option<Frame> {
        let frame = self.interno.next_frame()?;
        let info = self.interno.info();
        TAMANHO.store(
            (u64::from(info.width) << 32) | u64::from(info.height),
            Ordering::SeqCst,
        );
        guardar(&frame);
        Some(frame)
    }
    fn error(&self) -> Option<String> {
        self.interno.error()
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // Quem lê pega o quadro mais novo uma vez; sem quadro novo, nada
    // O quadro novo sai uma vez; o vídeo trocado (esquecer) continua a contagem: quem leu o
    // quadro N do vídeo anterior recebe o primeiro do vídeo novo (a detecção congelava aqui)
    #[test]
    fn ultimo_quadro_uma_vez_e_contagem_sem_voltar() {
        esquecer();
        let f = Frame::rgba(2, 1, vec![1, 2, 3, 255, 4, 5, 6, 255], 0.0);
        guardar(&f);
        guardar(&f);
        let q = ultimo(0).expect("quadro");
        assert_eq!((q.largura, q.altura), (2, 1));
        assert!(ultimo(q.numero).is_none());
        esquecer();
        assert!(ultimo(0).is_none());
        guardar(&f);
        let novo = ultimo(q.numero).expect("o primeiro quadro do vídeo novo");
        assert!(novo.numero > q.numero);
    }
}
// #endregion
