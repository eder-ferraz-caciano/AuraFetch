//! O trabalhador da detecção: uma thread que pega o quadro mais novo, roda o modelo em cada
//! lente e publica as caixas. Nunca segura o vídeo: se o modelo atrasa, os quadros que
//! chegaram no meio tempo são pulados (contados em `descartados`), e a tela desenha a última
//! detecção sobre o quadro atual.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use super::classes::Filtro;
use super::motor::Inferir;
use super::preparo::{self, Cores};
use super::saida::{self, Caixa};
use crate::modulos::rtsp::quadros::Quadro;

// #region Tipos
/// O que a tela pode mudar com a detecção rodando.
#[derive(Clone, Copy, Debug)]
pub struct Ajustes {
    pub filtro: Filtro,
    /// Confiança mínima (0 a 1).
    pub limiar: f32,
    pub cores: Cores,
    /// O máximo de quadros por segundo (o resto da CPU fica com o vídeo e a tela).
    pub fps_maximo: f32,
}

impl Default for Ajustes {
    // 50% de confiança, até 8 quadros por segundo
    fn default() -> Self {
        Self {
            filtro: Filtro::default(),
            limiar: 0.5,
            cores: Cores::Bgr255,
            fps_maximo: 8.0,
        }
    }
}

/// O último resultado, para a tela.
#[derive(Clone, Default)]
pub struct Resultado {
    /// O número do quadro analisado (0: nenhum ainda).
    pub numero: u64,
    pub largura: u32,
    pub altura: u32,
    pub caixas: Vec<Caixa>,
    /// Milissegundos do último quadro (todas as lentes).
    pub ms: f32,
    /// Quadros analisados por segundo (média móvel).
    pub fps: f32,
    /// Quadros do vídeo que passaram sem análise (o modelo estava ocupado).
    pub descartados: u64,
    pub erro: Option<String>,
    /// O quadro analisado, para a miniatura dos alertas.
    pub quadro: Option<Arc<Quadro>>,
    /// Quando saiu a última análise (a tela tira as caixas se o vídeo parar de chegar).
    pub quando: Option<Instant>,
}

/// A detecção rodando: parar (ou soltar) encerra a thread.
pub struct Trabalhador {
    parar: Arc<AtomicBool>,
    /// O vídeo trocou: zera a contagem de quadros pulados e o resultado da câmera anterior.
    recomecar: Arc<AtomicBool>,
    /// Cresce a cada recomeço: a análise que começou antes dele é descartada ao terminar
    /// (senão o quadro que estava no modelo no Parar repunha o resultado antigo).
    vez: Arc<std::sync::atomic::AtomicU64>,
    pub resultado: Arc<Mutex<Resultado>>,
    pub ajustes: Arc<Mutex<Ajustes>>,
    /// A thread devolve o motor ao sair: religar usa a mesma sessão do ONNX Runtime.
    thread: Option<JoinHandle<Box<dyn Inferir>>>,
}
// #endregion

// #region Laço
// Começa a detecção numa thread própria; `fonte(n)` dá o quadro mais novo depois do `n`
pub fn iniciar(
    mut motor: Box<dyn Inferir>,
    fonte: impl Fn(u64) -> Option<Quadro> + Send + 'static,
    ajustes: Ajustes,
) -> Trabalhador {
    let parar = Arc::new(AtomicBool::new(false));
    let recomecar = Arc::new(AtomicBool::new(false));
    let rc = recomecar.clone();
    let vez = Arc::new(std::sync::atomic::AtomicU64::new(0));
    let vz = vez.clone();
    let resultado = Arc::new(Mutex::new(Resultado::default()));
    let ajustes = Arc::new(Mutex::new(ajustes));
    let (p, r, a) = (parar.clone(), resultado.clone(), ajustes.clone());
    let thread = std::thread::Builder::new()
        .name("deteccao".into())
        .spawn(move || {
            let (mut ultimo, mut descartados, mut fps) = (0u64, 0u64, 0f32);
            let mut anterior: Option<Instant> = None;
            while !p.load(Ordering::SeqCst) {
                if rc.swap(false, Ordering::SeqCst) {
                    (ultimo, descartados, fps, anterior) = (0, 0, 0.0, None);
                    if let Ok(mut r) = r.lock() {
                        *r = Resultado::default();
                    }
                }
                let config = a.lock().map(|g| *g).unwrap_or_default();
                // Respeita o FPS máximo: o próximo quadro só depois do intervalo
                if let Some(t) = anterior {
                    let intervalo = Duration::from_secs_f32(1.0 / config.fps_maximo.max(0.1));
                    if t.elapsed() < intervalo {
                        std::thread::sleep(Duration::from_millis(5));
                        continue;
                    }
                }
                let Some(quadro) = fonte(ultimo) else {
                    std::thread::sleep(Duration::from_millis(10));
                    continue;
                };
                if ultimo > 0 {
                    descartados += quadro.numero.saturating_sub(ultimo + 1);
                }
                ultimo = quadro.numero;
                let inicio = Instant::now();
                let vez_do_quadro = vz.load(Ordering::SeqCst);
                let analise = analisar(motor.as_mut(), &quadro, &config);
                if vz.load(Ordering::SeqCst) != vez_do_quadro {
                    continue;
                }
                let ms = inicio.elapsed().as_secs_f32() * 1000.0;
                if let Some(t) = anterior {
                    let agora = 1.0 / t.elapsed().as_secs_f32().max(1e-3);
                    fps = if fps == 0.0 {
                        agora
                    } else {
                        fps * 0.8 + agora * 0.2
                    };
                }
                anterior = Some(Instant::now());
                if let Ok(mut r) = r.lock() {
                    match analise {
                        Ok(caixas) => {
                            r.caixas = caixas;
                            r.erro = None;
                        }
                        Err(e) => r.erro = Some(e),
                    }
                    r.numero = quadro.numero;
                    r.largura = quadro.largura;
                    r.altura = quadro.altura;
                    r.ms = ms;
                    r.fps = fps;
                    r.descartados = descartados;
                    r.quadro = Some(Arc::new(quadro));
                    r.quando = Some(Instant::now());
                }
            }
            motor
        })
        .ok();
    Trabalhador {
        parar,
        recomecar,
        vez,
        resultado,
        ajustes,
        thread,
    }
}

// As caixas de um quadro: cada lente separada, de volta às coordenadas do quadro inteiro
pub fn analisar(
    motor: &mut dyn Inferir,
    quadro: &Quadro,
    ajustes: &Ajustes,
) -> Result<Vec<Caixa>, String> {
    let (lado, classes) = (motor.lado(), motor.classes());
    let mut todas = Vec::new();
    for lente in preparo::lentes(quadro.largura, quadro.altura) {
        let entrada = preparo::preparar(&quadro.rgba, quadro.largura, &lente, lado, ajustes.cores);
        let bruto = motor.rodar(&entrada.dados)?;
        let caixas = saida::decodificar(&bruto, lado, classes, ajustes.limiar, |c| {
            ajustes.filtro.aceita(c)
        });
        todas.extend(
            saida::nms(caixas, 0.45)
                .iter()
                .map(|c| saida::para_quadro(c, entrada.escala, &lente)),
        );
    }
    Ok(todas)
}
// #endregion

// #region Fim
impl Trabalhador {
    // O vídeo trocou (Ver ao vivo de novo, outra câmera): recomeça as contas do zero
    pub fn recomecar(&self) {
        self.vez.fetch_add(1, Ordering::SeqCst);
        if let Ok(mut r) = self.resultado.lock() {
            *r = Resultado::default();
        }
        self.recomecar.store(true, Ordering::SeqCst);
    }

    // Para a thread e espera ela sair
    pub fn parar(&mut self) {
        let _ = self.devolver();
    }

    // Para a thread e devolve o motor (aberto: religar não recria a sessão do modelo, que
    // deixava memória presa no malloc a cada liga/desliga)
    pub fn devolver(&mut self) -> Option<Box<dyn Inferir>> {
        self.parar.store(true, Ordering::SeqCst);
        self.thread.take().and_then(|t| t.join().ok())
    }
}

impl Drop for Trabalhador {
    // Soltar o trabalhador para a thread (a tela que fecha não deixa a detecção rodando)
    fn drop(&mut self) {
        self.parar();
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::atomic::AtomicU64;

    /// Um motor falso: demora `ms` e acha uma pessoa no canto de cima de cada lente.
    struct Falso {
        ms: u64,
        chamadas: Arc<AtomicU64>,
    }

    impl Inferir for Falso {
        fn lado(&self) -> u32 {
            32
        }
        fn classes(&self) -> usize {
            2
        }
        fn rodar(&mut self, _entrada: &[f32]) -> Result<Vec<f32>, String> {
            self.chamadas.fetch_add(1, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(self.ms));
            let mut s = vec![0.0f32; saida::linhas(32) * 7];
            s[..7].copy_from_slice(&[0.5, 0.5, 0.0, 0.0, 0.9, 0.9, 0.0]);
            Ok(s)
        }
    }

    // Um quadro de teste do tamanho dado
    fn quadro(numero: u64, largura: u32, altura: u32) -> Quadro {
        Quadro {
            numero,
            largura,
            altura,
            rgba: vec![0; (largura * altura * 4) as usize],
        }
    }

    // A câmera dupla roda o modelo duas vezes e devolve uma caixa em cada metade
    #[test]
    fn duas_lentes_duas_caixas() {
        let chamadas = Arc::new(AtomicU64::new(0));
        let mut m = Falso {
            ms: 0,
            chamadas: chamadas.clone(),
        };
        let c = analisar(&mut m, &quadro(1, 64, 72), &Ajustes::default()).unwrap();
        assert_eq!(chamadas.load(Ordering::SeqCst), 2);
        assert_eq!(c.len(), 2);
        assert!(c[0].y1 < 36.0 && c[1].y1 >= 36.0, "{c:?}");
    }

    // Sob carga (modelo de 100 ms, vídeo a 100 quadros/s): pula quadros, não enfileira
    #[test]
    fn descarta_quadros_sob_carga() {
        let chamadas = Arc::new(AtomicU64::new(0));
        let motor = Box::new(Falso {
            ms: 100,
            chamadas: chamadas.clone(),
        });
        let inicio = Instant::now();
        // O "vídeo": o número do quadro cresce 100 por segundo, com ou sem leitor
        let fonte = move |depois_de: u64| {
            let n = (inicio.elapsed().as_secs_f64() * 100.0) as u64 + 1;
            (n > depois_de).then(|| quadro(n, 32, 32))
        };
        let ajustes = Ajustes {
            fps_maximo: 100.0,
            ..Ajustes::default()
        };
        let mut t = iniciar(motor, fonte, ajustes);
        std::thread::sleep(Duration::from_millis(1000));
        t.parar();
        let r = t.resultado.lock().unwrap().clone();
        let feitas = chamadas.load(Ordering::SeqCst);
        // ~10 análises em 1 s (o modelo leva 100 ms), ~90 quadros pulados
        assert!((5..=12).contains(&feitas), "{feitas} análises");
        assert!(r.descartados >= 60, "{} descartados", r.descartados);
        assert!(r.fps > 5.0 && r.fps < 12.0, "fps {}", r.fps);
        assert_eq!(r.caixas.len(), 1);
    }

    // O FPS máximo segura o ritmo mesmo com o modelo rápido
    #[test]
    fn respeita_o_fps_maximo() {
        let chamadas = Arc::new(AtomicU64::new(0));
        let motor = Box::new(Falso {
            ms: 0,
            chamadas: chamadas.clone(),
        });
        let n = Arc::new(AtomicU64::new(0));
        let fonte = move |_d: u64| Some(quadro(n.fetch_add(1, Ordering::SeqCst) + 1, 32, 32));
        let ajustes = Ajustes {
            fps_maximo: 5.0,
            ..Ajustes::default()
        };
        let mut t = iniciar(motor, fonte, ajustes);
        std::thread::sleep(Duration::from_millis(1000));
        t.parar();
        let feitas = chamadas.load(Ordering::SeqCst);
        assert!((4..=7).contains(&feitas), "{feitas}");
    }

    // Parar com um quadro dentro do modelo: o resultado dele não volta depois do recomeço
    #[test]
    fn analise_em_curso_no_recomeco_e_descartada() {
        let chamadas = Arc::new(AtomicU64::new(0));
        let motor = Box::new(Falso {
            ms: 300,
            chamadas: chamadas.clone(),
        });
        // Um quadro só (o vídeo parou depois dele)
        let entregue = AtomicBool::new(false);
        let fonte =
            move |_: u64| (!entregue.swap(true, Ordering::SeqCst)).then(|| quadro(1, 32, 32));
        let t = iniciar(motor, fonte, Ajustes::default());
        // Espera o modelo começar o quadro e recomeça no meio da análise
        while chamadas.load(Ordering::SeqCst) == 0 {
            std::thread::sleep(Duration::from_millis(5));
        }
        t.recomecar();
        std::thread::sleep(Duration::from_millis(700));
        let r = t.resultado.lock().unwrap().clone();
        assert_eq!(chamadas.load(Ordering::SeqCst), 1);
        assert_eq!(r.numero, 0, "o resultado antigo voltou");
        assert!(r.quando.is_none() && r.caixas.is_empty());
    }
}
// #endregion
