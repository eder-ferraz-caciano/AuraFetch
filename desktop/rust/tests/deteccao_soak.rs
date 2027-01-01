//! Soak de memória da detecção, sem janela: o motor real (ONNX Runtime) analisando quadros
//! 1080p por alguns minutos, medindo o RSS. Falha se a memória sobe sem parar (vazamento).
//! Ignorado por padrão (leva minutos): `cargo test --release --test deteccao_soak -- --ignored`.
//! AURAFETCH_SOAK_MIN (minutos, padrão 3), AURAFETCH_SOAK_ESTAGIO (motor | trabalhador | tela,
//! o padrão: a tela com o modelo real | decodificador, que pede AURAFETCH_SOAK_RTSP, um RTSP
//! local). Na tela, AURAFETCH_SOAK_SEM=det,render,guardar,pessoas,aba,status desliga partes
//! (a bissecção que achou o status reescrito a cada tique, 2026-12-25).
// Mede a memória do glibc com o GStreamer e o Skia do Linux
#![cfg(target_os = "linux")]

use std::time::{Duration, Instant};

use aura_fetch::compartilhado::memoria;
use aura_fetch::generated::FrmRtsp;
use aura_fetch::modulos::deteccao::modelo;
use aura_fetch::modulos::deteccao::motor::{self, Inferir};
use aura_fetch::modulos::deteccao::trabalhador::{self, Ajustes};
use aura_fetch::modulos::rtsp::quadros::{self, Quadro};
use aylis::media::{Frame, MediaSource, VideoDecoderFactory};
use aylis::prelude::handles::Handle;
use aylis::prelude::{Key, KeyEvent, Modifiers};

// #region Auxiliares
/// O desenho fora da tela com um renderizador só, como a janela: o do Aylis cria um Skia
/// novo por pintura (fontes e caches do zero) e deixa ~4 MB para trás a cada uma, o que
/// esconde o que o app faz de verdade.
struct Persistente(aylis_skia::SkiaRenderer);

impl aylis::core::platform::OffscreenService for Persistente {
    fn render_png(
        &self,
        _w: u32,
        _h: u32,
        _scale: f32,
        _fundo: aylis::core::Color,
        _paint: &mut dyn FnMut(&mut dyn aylis::core::Canvas),
    ) -> Option<Vec<u8>> {
        None
    }

    fn render_rgba(
        &self,
        _w: u32,
        _h: u32,
        _scale: f32,
        _fundo: aylis::core::Color,
        _paint: &mut dyn FnMut(&mut dyn aylis::core::Canvas),
    ) -> Option<Vec<u8>> {
        None
    }

    // Pinta no buffer do quadro anterior, como a janela (só a área suja muda)
    fn render_area_rgba(
        &self,
        w: u32,
        h: u32,
        fundo: aylis::core::Color,
        over: Option<(&[u8], aylis::core::RectF)>,
        paint: &mut dyn FnMut(&mut dyn aylis::core::Canvas),
    ) -> Option<Vec<u8>> {
        let mut pixels = vec![0u32; (w * h) as usize];
        let area = over.map(|(_, a)| a);
        self.0
            .render_area_to_pixels(&mut pixels, w, h, 1.0, fundo, area, |c| paint(c))
            .then(Vec::new)
    }
}

// O arquivo do modelo do release (o do usuário, só lido)
fn motor_arquivo() -> std::path::PathBuf {
    let base = std::env::var("XDG_DATA_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| {
            std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/share")
        });
    std::env::var("AURAFETCH_MODELO_TESTE")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| base.join("aurafetch/modelos").join(modelo::ARQUIVO))
}

// O motor real, ou None (sem modelo ou sem ONNX Runtime: o soak não roda)
fn motor_real() -> Option<motor::Onnx> {
    let base = std::env::var("XDG_DATA_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| {
            std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/share")
        });
    let arquivo = std::env::var("AURAFETCH_MODELO_TESTE")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| base.join("aurafetch/modelos").join(modelo::ARQUIVO));
    if !arquivo.is_file() {
        eprintln!("sem o modelo em {} — soak não rodou", arquivo.display());
        return None;
    }
    motor::abrir(&arquivo, 4).ok()
}

// A foto de referência ampliada para 1080p (vizinho mais próximo), em RGBA
fn foto_1080p() -> Vec<u8> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/dados/grace_hopper.jpg");
    let img = image::open(dir).expect("foto").to_rgba8();
    let (w, h) = (1920u32, 1080u32);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let sx = x * img.width() / w;
            let sy = y * img.height() / h;
            let p = img.get_pixel(sx, sy).0;
            let i = ((y * w + x) * 4) as usize;
            rgba[i..i + 4].copy_from_slice(&p);
        }
    }
    rgba
}

// Inclinação (MB por minuto) por mínimos quadrados de pontos (minuto, MB)
pub fn inclinacao(pontos: &[(f64, f64)]) -> f64 {
    let n = pontos.len() as f64;
    let (sx, sy) = pontos
        .iter()
        .fold((0.0, 0.0), |(a, b), (x, y)| (a + x, b + y));
    let (mx, my) = (sx / n, sy / n);
    let num: f64 = pontos.iter().map(|(x, y)| (x - mx) * (y - my)).sum();
    let den: f64 = pontos.iter().map(|(x, _)| (x - mx).powi(2)).sum();
    if den == 0.0 { 0.0 } else { num / den }
}
// #endregion

// #region Soak
// Roda o estágio pedido por N minutos e falha se a segunda metade sobe mais de 0,3 MB/min
#[test]
#[ignore]
fn memoria_estavel_com_deteccao_ligada() {
    memoria::limitar_arenas();
    let Some(mut m) = motor_real() else { return };
    let minutos: f64 = std::env::var("AURAFETCH_SOAK_MIN")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3.0);
    let estagio = std::env::var("AURAFETCH_SOAK_ESTAGIO").unwrap_or_else(|_| "tela".into());
    let base = foto_1080p();
    let inicio = Instant::now();
    let fim = Duration::from_secs_f64(minutos * 60.0);
    let amostra = Duration::from_secs(if minutos > 10.0 { 60 } else { 15 });
    let mut pontos = Vec::new();
    let mut proxima = amostra;
    let medir = |pontos: &mut Vec<(f64, f64)>| {
        let mb = memoria::rss_mb().unwrap_or(0) as f64;
        let t = inicio.elapsed().as_secs_f64() / 60.0;
        eprintln!("soak[{estagio}] {t:5.1} min  {mb:.0} MB");
        pontos.push((t, mb));
    };
    match estagio.as_str() {
        "motor" => {
            let mut n = 0u64;
            while inicio.elapsed() < fim {
                n += 1;
                let q = Quadro {
                    numero: n,
                    largura: 1920,
                    altura: 1080,
                    rgba: base.clone(),
                };
                let _ = trabalhador::analisar(&mut m, &q, &Ajustes::default());
                std::thread::sleep(Duration::from_millis(100));
                if inicio.elapsed() >= proxima {
                    medir(&mut pontos);
                    proxima += amostra;
                }
            }
        }
        "decodificador" => {
            drop(m);
            let url = std::env::var("AURAFETCH_SOAK_RTSP").expect("AURAFETCH_SOAK_RTSP");
            let mut d = aylis::media::gst::GStreamer
                .open(&MediaSource::File(url.into()))
                .expect("abrir o RTSP");
            while inicio.elapsed() < fim {
                match d.next_frame() {
                    Some(f) => quadros::guardar(&f),
                    None => std::thread::sleep(Duration::from_millis(5)),
                }
                if inicio.elapsed() >= proxima {
                    medir(&mut pontos);
                    proxima += amostra;
                }
            }
        }
        "tela" => {
            drop(m);
            let mut h = aura_fetch::app_de_teste().expect("app").headless();
            if std::env::var("AURAFETCH_SOAK_OFFSCREEN_AYLIS").is_err() {
                h.ui.services_mut().offscreen =
                    Some(Box::new(Persistente(aylis_skia::SkiaRenderer::new())));
            }
            let arquivo = modelo::caminho().unwrap();
            std::fs::create_dir_all(arquivo.parent().unwrap()).unwrap();
            let original = motor_arquivo();
            std::fs::copy(&original, &arquivo).unwrap();
            h.resize(1280.0, 800.0);
            h.settle();
            h.press_with(KeyEvent {
                key: Key::Char('3'),
                modifiers: Modifiers {
                    ctrl: true,
                    ..Default::default()
                },
                ..Default::default()
            });
            h.advance(0.3);
            let f = FrmRtsp::components(&h.ui).expect("rtsp");
            f.estVazio.set_visible(&mut h.ui, false);
            f.pnlVideo.set_visible(&mut h.ui, true);
            f.tabLateral.set_tab_index(&mut h.ui, 1);
            h.settle();
            quadros::guardar(&Frame::rgba(1920, 1080, base.clone(), 0.0));
            // Bissecção: AURAFETCH_SOAK_SEM (det, render, guardar), separados por vírgula
            let sem = std::env::var("AURAFETCH_SOAK_SEM").unwrap_or_default();
            if sem.contains("pessoas") {
                assert!(h.ui.click(f.chkPessoas.id()));
            }
            if !sem.contains("det") {
                assert!(h.ui.click(f.chkDetectar.id()));
            }
            if sem.contains("aba") {
                f.tabLateral.set_tab_index(&mut h.ui, 0);
            }
            if sem.contains("status") {
                f.lblDetStatus.set_visible(&mut h.ui, false);
            }
            if sem.contains("aba") {
                f.tabLateral.set_tab_index(&mut h.ui, 0);
            }
            if sem.contains("status") {
                f.lblDetStatus.set_visible(&mut h.ui, false);
            }
            let mut n = 0u64;
            while inicio.elapsed() < fim {
                n += 1;
                // Como o decodificador: um Frame novo a cada quadro, o vídeo a 15 fps
                if !sem.contains("guardar") {
                    quadros::guardar(&Frame::rgba(1920, 1080, base.clone(), n as f64 / 15.0));
                }
                h.advance(1.0 / 15.0);
                if !sem.contains("render") {
                    let _ = h.render_rgba();
                }
                std::thread::sleep(Duration::from_millis(30));
                if inicio.elapsed() >= proxima {
                    medir(&mut pontos);
                    proxima += amostra;
                }
            }
        }
        _ => {
            // O "vídeo": um quadro novo a cada 66 ms (15 fps), como a torneira entrega
            let t0 = Instant::now();
            let b = base.clone();
            let fonte = move |depois_de: u64| {
                let n = (t0.elapsed().as_millis() / 66) as u64 + 1;
                (n > depois_de).then(|| Quadro {
                    numero: n,
                    largura: 1920,
                    altura: 1080,
                    rgba: b.clone(),
                })
            };
            let _ = m.lado();
            let mut t = trabalhador::iniciar(Box::new(m), fonte, Ajustes::default());
            while inicio.elapsed() < fim {
                std::thread::sleep(Duration::from_millis(200));
                // A tela lê o resultado a cada tique
                let _ = t.resultado.lock().map(|r| r.caixas.len());
                if inicio.elapsed() >= proxima {
                    medir(&mut pontos);
                    proxima += amostra;
                }
            }
            t.parar();
        }
    }
    // A primeira metade é o aquecimento (arenas, caches do ORT); conta a segunda
    let metade: Vec<_> = pontos
        .iter()
        .copied()
        .filter(|(t, _)| *t >= minutos / 2.0)
        .collect();
    let k = inclinacao(&metade);
    eprintln!("soak[{estagio}] inclinação da 2ª metade: {k:.2} MB/min");
    assert!(
        k < 0.3 * (30.0 / minutos).max(1.0),
        "memória subindo {k:.2} MB/min"
    );
}
// #endregion
