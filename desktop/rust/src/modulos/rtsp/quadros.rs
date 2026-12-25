//! Torneira de quadros: um decodificador registrado no Aylis que embrulha o do GStreamer e
//! guarda o último quadro decodificado do vídeo RTSP. A foto e a detecção de objetos leem
//! daqui, sem abrir outra sessão na câmera (a Yoosee aceita uma só). Guardar é clonar um
//! `Arc`: o player não espera ninguém, e quem lê sempre pega o quadro mais novo (os que
//! ninguém leu a tempo ficam para trás, que é o descarte sob carga).

use std::sync::Mutex;

use aylis::media::{Frame, MediaSource, VideoDecoder, VideoDecoderFactory, VideoInfo};

// #region Estado
/// O último quadro e o número dele (cresce a cada quadro, para quem lê saber se é novo).
static ULTIMO: Mutex<Option<(u64, Frame)>> = Mutex::new(None);
// #endregion

// #region Leitura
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

// Esquece o quadro guardado (o vídeo parou: a foto não pode sair de um vídeo antigo)
pub fn esquecer() {
    if let Ok(mut guarda) = ULTIMO.lock() {
        *guarda = None;
    }
}

// Guarda um quadro (a torneira chama; público para os testes)
pub fn guardar(frame: &Frame) {
    if frame.gpu.is_some() {
        return;
    }
    if let Ok(mut guarda) = ULTIMO.lock() {
        let numero = guarda.as_ref().map_or(0, |(n, _)| *n) + 1;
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
        esquecer();
        let interno = aylis::media::gst::GStreamer.open(source)?;
        Ok(Box::new(Embrulho { interno }))
    }
}

/// O decodificador do GStreamer, guardando cada quadro na saída.
struct Embrulho {
    interno: Box<dyn VideoDecoder>,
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
        guardar(&frame);
        Some(frame)
    }
    fn set_output_size(&mut self, width: u32, height: u32) {
        self.interno.set_output_size(width, height);
    }
    fn seek_keyframe(&mut self, seconds: f64) {
        self.interno.seek_keyframe(seconds);
    }
    fn skip_until(&mut self, seconds: f64) {
        self.interno.skip_until(seconds);
    }
    fn set_decode(&mut self, decode: aylis::media::VideoDecode) {
        self.interno.set_decode(decode);
    }
    fn max_queued(&self) -> Option<usize> {
        self.interno.max_queued()
    }
    fn audio(&mut self) -> Option<aylis::media::AudioOpener> {
        self.interno.audio()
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
    #[test]
    fn ultimo_quadro_uma_vez() {
        esquecer();
        let f = Frame::rgba(2, 1, vec![1, 2, 3, 255, 4, 5, 6, 255], 0.0);
        guardar(&f);
        guardar(&f);
        let q = ultimo(0).expect("quadro");
        assert_eq!((q.numero, q.largura, q.altura), (2, 2, 1));
        assert!(ultimo(q.numero).is_none());
        esquecer();
        assert!(ultimo(0).is_none());
    }
}
// #endregion
