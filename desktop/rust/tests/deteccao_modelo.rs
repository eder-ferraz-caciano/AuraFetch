//! A detecção inteira com um modelo ONNX minúsculo gerado no teste (sem o YOLOX): o ONNX
//! Runtime do sistema abre e roda, o quadro passa pelo preparo, as caixas voltam para as
//! coordenadas do quadro (uma ou duas lentes), as zonas e os alertas decidem, e o trabalhador
//! mede o tempo por quadro.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use aura_fetch::modulos::deteccao::alertas::{IMAGEM_TODA, Vigia};
use aura_fetch::modulos::deteccao::motor::{self, Inferir};
use aura_fetch::modulos::deteccao::onnx_teste::{self, GX, GY, LADO_CAIXA};
use aura_fetch::modulos::deteccao::trabalhador::{self, Ajustes};
use aura_fetch::modulos::deteccao::zonas::Zona;
use aura_fetch::modulos::rtsp::quadros::Quadro;

// #region Auxiliares
const LADO: u32 = 64;

// O modelo minúsculo aberto (gravado numa pasta só deste teste)
fn abrir(nome: &str) -> motor::Onnx {
    let arquivo = std::env::temp_dir()
        .join(format!("aurafetch-onnx-{}-{nome}", std::process::id()))
        .join("minusculo.onnx");
    onnx_teste::gravar(&arquivo, LADO).unwrap();
    let m = motor::abrir(&arquivo, 1).unwrap_or_else(|e| panic!("abrir: {e}"));
    let _ = std::fs::remove_dir_all(arquivo.parent().unwrap());
    m
}

// Um quadro de uma cor só
fn quadro(numero: u64, largura: u32, altura: u32, cinza: u8) -> Quadro {
    let mut rgba = vec![cinza; (largura * altura * 4) as usize];
    rgba.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
    Quadro {
        numero,
        largura,
        altura,
        rgba,
    }
}

// A caixa esperada no quadro: a do modelo, desfeita a escala e somada a posição da lente
fn esperada(escala: f32, y_lente: f32) -> (f32, f32, f32, f32) {
    let (cx, cy) = ((GX as f32 + 0.5) * 8.0, (GY as f32 + 0.5) * 8.0);
    let m = LADO_CAIXA / 2.0;
    (
        (cx - m) / escala,
        y_lente + (cy - m) / escala,
        (cx + m) / escala,
        y_lente + (cy + m) / escala,
    )
}

// Compara com folga de meio pixel
fn perto(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.5
}
// #endregion

// #region Testes
#[test]
fn abre_e_le_a_forma_do_modelo() {
    let m = abrir("forma");
    assert_eq!((m.lado(), m.classes()), (LADO, 80));
}

#[test]
fn quadro_branco_acha_pessoa_e_preto_nao() {
    let mut m = abrir("cores");
    let ajustes = Ajustes::default();
    // 128×128: uma lente, escala 0,5
    let caixas = trabalhador::analisar(&mut m, &quadro(1, 128, 128, 255), &ajustes).unwrap();
    assert_eq!(caixas.len(), 1, "{caixas:?}");
    let c = caixas[0];
    assert_eq!(c.classe, 0);
    assert!((c.confianca - 1.0).abs() < 0.01, "{}", c.confianca);
    let (x1, y1, x2, y2) = esperada(0.5, 0.0);
    assert!(
        perto(c.x1, x1) && perto(c.y1, y1) && perto(c.x2, x2) && perto(c.y2, y2),
        "{c:?}"
    );
    // Preto: objeto 0, abaixo do limiar
    let nada = trabalhador::analisar(&mut m, &quadro(2, 128, 128, 0), &ajustes).unwrap();
    assert!(nada.is_empty(), "{nada:?}");
    // Limiar acima da confiança e filtro sem pessoas também não deixam passar
    let mut alto = ajustes;
    alto.filtro.pessoas = false;
    assert!(
        trabalhador::analisar(&mut m, &quadro(3, 128, 128, 255), &alto)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn camera_dupla_acha_uma_pessoa_em_cada_lente() {
    let mut m = abrir("dupla");
    // 256×288: duas lentes 16:9 de 256×144 empilhadas (como a câmera dupla), escala 0,25
    let caixas =
        trabalhador::analisar(&mut m, &quadro(1, 256, 288, 255), &Ajustes::default()).unwrap();
    assert_eq!(caixas.len(), 2, "{caixas:?}");
    let mut ys: Vec<f32> = caixas.iter().map(|c| c.y1).collect();
    ys.sort_by(f32::total_cmp);
    assert!(perto(ys[0], esperada(0.25, 0.0).1), "{ys:?}");
    assert!(perto(ys[1], esperada(0.25, 144.0).1), "{ys:?}");
}

#[test]
fn zonas_e_alertas_com_a_deteccao_do_modelo() {
    let mut m = abrir("alertas");
    let caixas =
        trabalhador::analisar(&mut m, &quadro(1, 128, 128, 255), &Ajustes::default()).unwrap();
    // O pé da caixa: (28, 44) no modelo → (56, 88) no quadro → (0,44; 0,69) em frações
    let dentro = Zona {
        nome: "Portão".into(),
        pontos: vec![(0.3, 0.5), (0.6, 0.5), (0.6, 0.9), (0.3, 0.9)],
    };
    let fora = Zona {
        nome: "Garagem".into(),
        pontos: vec![(0.7, 0.0), (1.0, 0.0), (1.0, 0.3), (0.7, 0.3)],
    };
    let zonas = [dentro, fora];
    let mut vigia = Vigia::default();
    // Histerese: o primeiro quadro não avisa, o segundo sim, e só na zona certa
    assert!(vigia.observar(&caixas, &zonas, 128, 128, 0.0).is_empty());
    let alertas = vigia.observar(&caixas, &zonas, 128, 128, 0.2);
    assert_eq!(alertas.len(), 1, "{alertas:?}");
    assert_eq!(alertas[0].zona, "Portão");
    // Intervalo: o mesmo alerta não repete logo depois
    assert!(vigia.observar(&caixas, &zonas, 128, 128, 0.4).is_empty());
    // Sem zonas, a imagem toda vale
    let mut outro = Vigia::default();
    outro.observar(&caixas, &[], 128, 128, 0.0);
    assert_eq!(
        outro.observar(&caixas, &[], 128, 128, 0.2)[0].zona,
        IMAGEM_TODA
    );
}

#[test]
fn trabalhador_com_o_motor_de_verdade_mede_o_tempo() {
    let m = abrir("trabalhador");
    let numero = Arc::new(AtomicU64::new(0));
    let n = numero.clone();
    // Uma fonte que sempre tem um quadro branco novo (640×360, como o /onvif2)
    let fonte = move |depois: u64| {
        let atual = n.fetch_add(1, Ordering::SeqCst) + 1;
        (atual > depois).then(|| quadro(atual, 640, 360, 255))
    };
    let mut ajustes = Ajustes::default();
    ajustes.fps_maximo = 50.0;
    let mut t = trabalhador::iniciar(Box::new(m), fonte, ajustes);
    let inicio = Instant::now();
    let r = loop {
        let r = t.resultado.lock().unwrap().clone();
        if r.numero >= 5 || inicio.elapsed() > Duration::from_secs(10) {
            break r;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    t.parar();
    assert!(r.erro.is_none(), "{:?}", r.erro);
    assert!(r.numero >= 5, "só {} quadros em 10 s", r.numero);
    assert_eq!(r.caixas.len(), 1, "{:?}", r.caixas);
    assert!(r.ms > 0.0 && r.fps > 0.0, "ms {} fps {}", r.ms, r.fps);
    eprintln!(
        "modelo minúsculo: {:.1} ms por quadro, {:.1} análises/s",
        r.ms, r.fps
    );
}
// #endregion
