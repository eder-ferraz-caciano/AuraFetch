//! O decodificador do RTSP: o GStreamer do sistema, aberto na hora (`biblioteca`), com o mesmo
//! pipeline do Aylis (`uridecodebin ! videoconvert ! RGBA ! appsink`).
//!
//! O do Aylis espera um quadro para sempre: quando a conexão cai antes da primeira imagem (o
//! Parar no meio da abertura, a senha errada), a thread, o pipeline e as conexões ficavam
//! presos. Este desiste quando o vídeo é cancelado e lê os erros do GStreamer.
//!
//! Adaptado de `src/gst.rs` do aylis-media 0.26 (https://github.com/e-rust/aylis, licença MIT
//! declarada no pacote; veja o arquivo NOTICE).

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::sync::OnceLock;

use crate::compartilhado::biblioteca;
use aylis::core::PixelPool;
use aylis::media::{Frame, VideoDecoder, VideoInfo};

type Ptr = *mut c_void;

// #region Biblioteca
const ESTADO_NULO: c_int = 1;
const ESTADO_PAUSADO: c_int = 3;
const ESTADO_TOCANDO: c_int = 4;
const FALHOU: c_int = 0;
const AINDA_MUDANDO: c_int = 2;
const MENSAGEM_ERRO: c_int = 1 << 1;
const LER: c_int = 1;
const MS: u64 = 1_000_000;

/// `GstMapInfo` (com folga no fim para os campos reservados).
#[repr(C)]
struct Mapa {
    memoria: Ptr,
    modo: c_int,
    dados: *mut u8,
    tamanho: usize,
    maximo: usize,
    reservado: [Ptr; 8],
}

/// `GError`.
#[repr(C)]
struct Erro {
    dominio: u32,
    codigo: c_int,
    mensagem: *const c_char,
}

/// As funções do GStreamer que o vídeo usa.
struct Gst {
    parse_launch: unsafe extern "C" fn(*const c_char, *mut *mut Erro) -> Ptr,
    bin_get_by_name: unsafe extern "C" fn(Ptr, *const c_char) -> Ptr,
    bin_iterate_por_fabrica: unsafe extern "C" fn(Ptr, *const c_char) -> Ptr,
    iterator_foreach: unsafe extern "C" fn(Ptr, unsafe extern "C" fn(Ptr, Ptr), Ptr) -> c_int,
    iterator_free: unsafe extern "C" fn(Ptr),
    value_get_object: unsafe extern "C" fn(Ptr) -> Ptr,
    set_state: unsafe extern "C" fn(Ptr, c_int) -> c_int,
    get_state: unsafe extern "C" fn(Ptr, *mut c_int, *mut c_int, u64) -> c_int,
    get_bus: unsafe extern "C" fn(Ptr) -> Ptr,
    bus_pop_filtered: unsafe extern "C" fn(Ptr, c_int) -> Ptr,
    message_parse_error: unsafe extern "C" fn(Ptr, *mut *mut Erro, *mut *mut c_char),
    object_unref: unsafe extern "C" fn(Ptr),
    mini_object_unref: unsafe extern "C" fn(Ptr),
    sample_get_buffer: unsafe extern "C" fn(Ptr) -> Ptr,
    sample_get_caps: unsafe extern "C" fn(Ptr) -> Ptr,
    caps_get_structure: unsafe extern "C" fn(Ptr, u32) -> Ptr,
    structure_get_int: unsafe extern "C" fn(Ptr, *const c_char, *mut c_int) -> c_int,
    structure_get_fraction:
        unsafe extern "C" fn(Ptr, *const c_char, *mut c_int, *mut c_int) -> c_int,
    buffer_map: unsafe extern "C" fn(Ptr, *mut Mapa, c_int) -> c_int,
    buffer_unmap: unsafe extern "C" fn(Ptr, *mut Mapa),
    try_pull_sample: unsafe extern "C" fn(Ptr, u64) -> Ptr,
    is_eos: unsafe extern "C" fn(Ptr) -> c_int,
    error_free: unsafe extern "C" fn(*mut Erro),
}

// Abre uma biblioteca do GStreamer pelo nome sem prefixo nem versão ("gstreamer-1.0")
#[cfg(unix)]
fn abrir(nome: &str) -> Result<Ptr, String> {
    let arquivo = CString::new(format!("lib{nome}.so.0")).map_err(|e| e.to_string())?;
    biblioteca::abrir(&arquivo)
        .ok_or_else(|| format!("GStreamer não instalado ({})", arquivo.to_string_lossy()))
}

// As pastas onde o instalador oficial (MSVC, 64 bits) põe o GStreamer
#[cfg(windows)]
fn pastas() -> Vec<std::path::PathBuf> {
    let var = |n: &str| std::env::var_os(n).filter(|v| !v.is_empty()).map(std::path::PathBuf::from);
    var("GSTREAMER_1_0_ROOT_MSVC_X86_64")
        .into_iter()
        .chain(var("ProgramFiles").map(|p| p.join(r"gstreamer\1.0\msvc_x86_64")))
        .map(|p| p.join("bin"))
        .collect()
}

// Abre uma biblioteca do GStreamer pelo nome sem versão ("gstreamer-1.0"), todas da mesma pasta
#[cfg(windows)]
fn abrir(nome: &str) -> Result<Ptr, String> {
    let arquivo = format!("{nome}-0.dll");
    pastas()
        .iter()
        .find(|p| p.join("gstreamer-1.0-0.dll").is_file())
        .filter(|p| biblioteca::procurar_em(p))
        .and_then(|p| biblioteca::abrir(&p.join(&arquivo)))
        .ok_or_else(|| format!("GStreamer não instalado ({arquivo})"))
}

// Abre as bibliotecas do GStreamer uma vez
fn carregar() -> Result<&'static Gst, String> {
    static GST: OnceLock<Result<Gst, String>> = OnceLock::new();
    // SAFETY: cada símbolo tem a assinatura da documentação do GStreamer 1.x
    GST.get_or_init(|| unsafe {
        let nucleo = abrir("gstreamer-1.0")?;
        let app = abrir("gstapp-1.0")?;
        let glib = abrir("glib-2.0")?;
        let gobject = abrir("gobject-2.0")?;
        macro_rules! simbolo {
            ($biblioteca:expr, $nome:literal) => {{
                let p = biblioteca::simbolo($biblioteca, $nome)
                    .ok_or_else(|| format!("GStreamer: falta {}", $nome.to_string_lossy()))?;
                std::mem::transmute::<Ptr, _>(p)
            }};
        }
        let iniciar: unsafe extern "C" fn(*mut c_int, Ptr) = simbolo!(nucleo, c"gst_init");
        let gst = Gst {
            parse_launch: simbolo!(nucleo, c"gst_parse_launch"),
            bin_get_by_name: simbolo!(nucleo, c"gst_bin_get_by_name"),
            bin_iterate_por_fabrica: simbolo!(
                nucleo,
                c"gst_bin_iterate_all_by_element_factory_name"
            ),
            iterator_foreach: simbolo!(nucleo, c"gst_iterator_foreach"),
            iterator_free: simbolo!(nucleo, c"gst_iterator_free"),
            value_get_object: simbolo!(gobject, c"g_value_get_object"),
            set_state: simbolo!(nucleo, c"gst_element_set_state"),
            get_state: simbolo!(nucleo, c"gst_element_get_state"),
            get_bus: simbolo!(nucleo, c"gst_element_get_bus"),
            bus_pop_filtered: simbolo!(nucleo, c"gst_bus_pop_filtered"),
            message_parse_error: simbolo!(nucleo, c"gst_message_parse_error"),
            object_unref: simbolo!(nucleo, c"gst_object_unref"),
            mini_object_unref: simbolo!(nucleo, c"gst_mini_object_unref"),
            sample_get_buffer: simbolo!(nucleo, c"gst_sample_get_buffer"),
            sample_get_caps: simbolo!(nucleo, c"gst_sample_get_caps"),
            caps_get_structure: simbolo!(nucleo, c"gst_caps_get_structure"),
            structure_get_int: simbolo!(nucleo, c"gst_structure_get_int"),
            structure_get_fraction: simbolo!(nucleo, c"gst_structure_get_fraction"),
            buffer_map: simbolo!(nucleo, c"gst_buffer_map"),
            buffer_unmap: simbolo!(nucleo, c"gst_buffer_unmap"),
            try_pull_sample: simbolo!(app, c"gst_app_sink_try_pull_sample"),
            is_eos: simbolo!(app, c"gst_app_sink_is_eos"),
            error_free: simbolo!(glib, c"g_error_free"),
        };
        iniciar(std::ptr::null_mut(), std::ptr::null_mut());
        Ok(gst)
    })
    .as_ref()
    .map_err(Clone::clone)
}
// #endregion

// #region Decodificador
/// Um vídeo RTSP aberto no GStreamer.
pub struct VideoRtsp {
    gst: &'static Gst,
    pipeline: Ptr,
    saida: Ptr,
    avisos: Ptr,
    info: VideoInfo,
    /// Diz se o vídeo foi cancelado (o Parar).
    cancelado: Box<dyn Fn() -> bool>,
    /// Por que não abriu; depois da primeira imagem, a queda é só o fim (o vigia reconecta).
    erro: Option<String>,
    comecou: bool,
    /// Os buffers dos quadros: voltam quando a tela os solta.
    buffers: PixelPool,
}

impl VideoRtsp {
    // Abre o endereço e começa a tocar; `cancelado` interrompe qualquer espera
    pub fn abrir(url: &str, cancelado: Box<dyn Fn() -> bool>) -> Result<VideoRtsp, String> {
        let gst = carregar()?;
        let url = url.replace('\\', "\\\\").replace('"', "\\\"");
        let descricao = CString::new(format!(
            "uridecodebin uri=\"{url}\" ! videoconvert ! video/x-raw,format=RGBA ! appsink name=sink sync=false max-buffers=4"
        ))
        .map_err(|e| e.to_string())?;
        // SAFETY: objetos criados aqui, conferidos contra nulo e soltos uma vez no Drop
        unsafe {
            let mut erro: *mut Erro = std::ptr::null_mut();
            let pipeline = (gst.parse_launch)(descricao.as_ptr(), &mut erro);
            let motivo = tirar_erro(gst, erro);
            if pipeline.is_null() {
                return Err(motivo.unwrap_or_else(|| "GStreamer: pipeline".into()));
            }
            let mut video = VideoRtsp {
                gst,
                pipeline,
                saida: (gst.bin_get_by_name)(pipeline, c"sink".as_ptr()),
                avisos: (gst.get_bus)(pipeline),
                info: VideoInfo::default(),
                cancelado,
                erro: None,
                comecou: false,
                buffers: PixelPool::default(),
            };
            if video.saida.is_null() || video.avisos.is_null() {
                return Err("GStreamer: appsink".into());
            }
            let mut estado = (gst.set_state)(pipeline, ESTADO_PAUSADO);
            // Em fatias, para o Parar não esperar a câmera
            for _ in 0..100 {
                if estado != AINDA_MUDANDO || (video.cancelado)() {
                    break;
                }
                estado = (gst.get_state)(
                    pipeline,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    100 * MS,
                );
            }
            if estado == FALHOU {
                return Err(video
                    .erro_do_gstreamer()
                    .unwrap_or_else(|| "o GStreamer não abriu o vídeo".into()));
            }
            (gst.set_state)(pipeline, ESTADO_TOCANDO);
            Ok(video)
        }
    }

    // O erro que o pipeline avisou, se avisou
    fn erro_do_gstreamer(&mut self) -> Option<String> {
        // SAFETY: a mensagem é nossa até o unref; o erro e o detalhe são liberados aqui
        unsafe {
            let mensagem = (self.gst.bus_pop_filtered)(self.avisos, MENSAGEM_ERRO);
            if mensagem.is_null() {
                return None;
            }
            let mut erro: *mut Erro = std::ptr::null_mut();
            (self.gst.message_parse_error)(mensagem, &mut erro, std::ptr::null_mut());
            (self.gst.mini_object_unref)(mensagem);
            Some(tirar_erro(self.gst, erro).unwrap_or_else(|| "erro do GStreamer".into()))
        }
    }

    // Converte a amostra num quadro; None se ela não tiver imagem
    fn quadro(&mut self, amostra: Ptr) -> Option<Frame> {
        let gst = self.gst;
        // SAFETY: a amostra vale até o unref de quem chamou; o buffer e as caps são dela
        unsafe {
            let caps = (gst.sample_get_caps)(amostra);
            let buffer = (gst.sample_get_buffer)(amostra);
            if caps.is_null() || buffer.is_null() {
                return None;
            }
            let s = (gst.caps_get_structure)(caps, 0);
            let (mut largura, mut altura, mut num, mut den) = (0, 0, 0, 1);
            (gst.structure_get_int)(s, c"width".as_ptr(), &mut largura);
            (gst.structure_get_int)(s, c"height".as_ptr(), &mut altura);
            (gst.structure_get_fraction)(s, c"framerate".as_ptr(), &mut num, &mut den);
            if largura <= 0 || altura <= 0 {
                return None;
            }
            // GstBuffer: depois do GstMiniObject (64 bytes) e do pool, o pts em ns
            let pts = *(buffer as *const u8).add(72).cast::<u64>();
            let mut mapa: Mapa = std::mem::zeroed();
            if (gst.buffer_map)(buffer, &mut mapa, LER) == 0 {
                return None;
            }
            let bytes = largura as usize * altura as usize * 4;
            // Em RGBA as linhas não têm enchimento
            let pixels = (mapa.tamanho >= bytes).then(|| {
                let mut p = self.buffers.take(bytes);
                p.copy_from_slice(std::slice::from_raw_parts(mapa.dados, bytes));
                p
            });
            (gst.buffer_unmap)(buffer, &mut mapa);
            let pixels = pixels?;
            (self.info.width, self.info.height) = (largura as u32, altura as u32);
            if num > 0 && den > 0 {
                self.info.fps = Some(num as f64 / den as f64);
            }
            let tempo = if pts == u64::MAX {
                0.0
            } else {
                pts as f64 / 1e9
            };
            Some(Frame::rgba_in(
                largura as u32,
                altura as u32,
                pixels,
                tempo,
                &self.buffers,
            ))
        }
    }
}

// Lê e libera um GError
unsafe fn tirar_erro(gst: &Gst, erro: *mut Erro) -> Option<String> {
    if erro.is_null() {
        return None;
    }
    // SAFETY: quem chama passa um GError do GStreamer, que ninguém mais usa
    unsafe {
        let mensagem = (*erro).mensagem;
        let texto = if mensagem.is_null() {
            "erro do GStreamer".into()
        } else {
            CStr::from_ptr(mensagem).to_string_lossy().into_owned()
        };
        (gst.error_free)(erro);
        Some(texto)
    }
}

impl VideoDecoder for VideoRtsp {
    fn info(&self) -> VideoInfo {
        self.info
    }

    // Vídeo ao vivo não tem para onde ir: a busca só faria o GStreamer refazer a conexão (ou
    // terminar o vídeo). O player a usa para limpar a fila dele
    fn seek(&mut self, _segundos: f64) {}

    // O próximo quadro; None quando o vídeo acaba, cai ou é cancelado
    fn next_frame(&mut self) -> Option<Frame> {
        loop {
            if (self.cancelado)() {
                return None;
            }
            // SAFETY: a amostra é nossa até o unref
            let quadro = unsafe {
                let amostra = (self.gst.try_pull_sample)(self.saida, 100 * MS);
                if amostra.is_null() {
                    None
                } else {
                    let q = self.quadro(amostra);
                    (self.gst.mini_object_unref)(amostra);
                    q
                }
            };
            if quadro.is_some() {
                self.comecou = true;
                return quadro;
            }
            if let Some(erro) = self.erro_do_gstreamer() {
                eprintln!("aurafetch[video] o GStreamer parou: {}", sem_url(&erro));
                if !self.comecou {
                    self.erro = Some(erro);
                }
                return None;
            }
            // SAFETY: o appsink vive até o Drop
            if unsafe { (self.gst.is_eos)(self.saida) } != 0 {
                if !self.comecou {
                    self.erro = Some("a câmera encerrou o vídeo antes da primeira imagem".into());
                }
                return None;
            }
        }
    }

    fn error(&self) -> Option<String> {
        self.erro.clone()
    }
}

// Derruba um elemento do pipeline (chamada pelo gst_iterator_foreach)
unsafe extern "C" fn derrubar(valor: Ptr, gst: Ptr) {
    // SAFETY: o valor é um GValue com o elemento; `gst` é a tabela estática de funções
    unsafe {
        let gst = &*gst.cast::<Gst>();
        let elemento = (gst.value_get_object)(valor);
        if !elemento.is_null() {
            (gst.set_state)(elemento, ESTADO_NULO);
        }
    }
}

impl Drop for VideoRtsp {
    // Para o pipeline (solta as threads e as conexões dele) e libera tudo
    fn drop(&mut self) {
        // SAFETY: cada objeto é solto uma vez
        unsafe {
            // Com as filas cheias (a tela não acompanhou), o rtspsrc fica preso empurrando
            // dados e segura a trava de que o fechamento do pipeline precisa. Derrubar antes
            // a saída e o rtpjitterbuffer solta os dois lados
            if !self.saida.is_null() {
                (self.gst.set_state)(self.saida, ESTADO_NULO);
            }
            let filas =
                (self.gst.bin_iterate_por_fabrica)(self.pipeline, c"rtpjitterbuffer".as_ptr());
            if !filas.is_null() {
                let gst = std::ptr::from_ref(self.gst).cast_mut().cast();
                (self.gst.iterator_foreach)(filas, derrubar, gst);
                (self.gst.iterator_free)(filas);
            }
            (self.gst.set_state)(self.pipeline, ESTADO_NULO);
            for objeto in [self.saida, self.avisos, self.pipeline] {
                if !objeto.is_null() {
                    (self.gst.object_unref)(objeto);
                }
            }
        }
    }
}

// A mensagem sem nenhum endereço (que pode levar a senha), para o log
fn sem_url(mensagem: &str) -> String {
    mensagem
        .split(' ')
        .map(|p| if p.contains("://") { "(endereço)" } else { p })
        .collect::<Vec<_>>()
        .join(" ")
}
// #endregion
