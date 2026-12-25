//! A detecção com o modelo real (YOLOX-tiny do release 0.1.1rc0) numa imagem de referência
//! com resultado fixo: `tests/dados/grace_hopper.jpg` (foto da Marinha dos EUA, domínio
//! público; a mesma que vem com o matplotlib). Sem o modelo na pasta de dados ou sem o ONNX
//! Runtime do sistema, os testes avisam e não rodam (a máquina de CI não tem o modelo).

use aura_fetch::modulos::deteccao::motor::{self, Inferir};
use aura_fetch::modulos::deteccao::preparo::{self, Cores, Lente};
use aura_fetch::modulos::deteccao::{classes, modelo, saida};

// #region Auxiliares
// O modelo conferido (hash) aberto, ou None com o motivo no stderr
fn motor_real() -> Option<motor::Onnx> {
    let arquivo = std::env::var("AURAFETCH_MODELO_TESTE")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| dirs_modelo());
    if !arquivo.is_file() {
        eprintln!(
            "sem o modelo em {} — teste de referência não rodou",
            arquivo.display()
        );
        return None;
    }
    modelo::conferir_hash(&arquivo, modelo::SHA256).expect("o modelo de teste é o do release");
    match motor::abrir(&arquivo, 2) {
        Ok(m) => Some(m),
        Err(e) => {
            eprintln!("ONNX Runtime indisponível ({e}) — teste de referência não rodou");
            None
        }
    }
}

// O caminho padrão do modelo (~/.local/share/aurafetch/modelos), fora da pasta de teste
fn dirs_modelo() -> std::path::PathBuf {
    let base = std::env::var("XDG_DATA_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| {
            std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/share")
        });
    base.join("aurafetch/modelos").join(modelo::ARQUIVO)
}

// Detecta numa imagem RGBA inteira (uma lente): caixas no quadro
fn detectar(m: &mut motor::Onnx, rgba: &[u8], w: u32, h: u32) -> Vec<saida::Caixa> {
    let lente = Lente {
        x: 0,
        y: 0,
        largura: w,
        altura: h,
    };
    let e = preparo::preparar(rgba, w, &lente, m.lado(), Cores::Bgr255);
    let s = m.rodar(&e.dados).unwrap();
    let c = saida::nms(
        saida::decodificar(&s, m.lado(), m.classes(), 0.3, |_| true),
        0.45,
    );
    c.iter()
        .map(|k| saida::para_quadro(k, e.escala, &lente))
        .collect()
}
// #endregion

// #region Testes
// A referência: uma pessoa (≥ 0,90) que ocupa a foto toda e a gravata (≥ 0,60) no lugar certo
#[test]
fn referencia_grace_hopper() {
    let Some(mut m) = motor_real() else { return };
    assert_eq!(
        (m.lado(), m.classes()),
        (416, 80),
        "YOLOX-tiny: entrada 416, 80 classes COCO"
    );
    let img = image::open(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/dados/grace_hopper.jpg"
    ))
    .unwrap()
    .to_rgba8();
    let (w, h) = img.dimensions();
    let c = detectar(&mut m, img.as_raw(), w, h);
    let pessoa = c
        .iter()
        .find(|k| classes::nome(k.classe) == "pessoa")
        .expect("achou a pessoa");
    assert!(pessoa.confianca >= 0.90, "pessoa {:.2}", pessoa.confianca);
    let esperado = saida::Caixa {
        classe: 0,
        confianca: 1.0,
        x1: 12.0,
        y1: 17.0,
        x2: 510.0,
        y2: 591.0,
    };
    assert!(
        saida::iou(pessoa, &esperado) > 0.9,
        "caixa da pessoa {pessoa:?}"
    );
    let gravata = c
        .iter()
        .find(|k| classes::nome(k.classe) == "gravata")
        .expect("achou a gravata");
    assert!(
        gravata.confianca >= 0.60,
        "gravata {:.2}",
        gravata.confianca
    );
    let (gx, gy) = gravata.pe();
    assert!(
        (200.0..320.0).contains(&gx) && (480.0..560.0).contains(&gy),
        "gravata em {gx},{gy}"
    );
    assert_eq!(c.len(), 2, "só pessoa e gravata: {c:?}");
}

// Sintéticas: imagem lisa (cinza, preta, ruído fixo) não tem objeto nenhum
#[test]
fn sinteticas_sem_objeto() {
    let Some(mut m) = motor_real() else { return };
    let (w, h) = (640u32, 480u32);
    let mut semente = 12345u32;
    let ruido: Vec<u8> = (0..w * h)
        .flat_map(|_| {
            semente = semente.wrapping_mul(1103515245).wrapping_add(12345);
            let v = (semente >> 16) as u8;
            [v, v, v, 255]
        })
        .collect();
    for (nome, img) in [
        ("cinza", vec![114u8; (w * h * 4) as usize]),
        ("preta", vec![0u8; (w * h * 4) as usize]),
        ("ruído", ruido),
    ] {
        let c = detectar(&mut m, &img, w, h);
        assert!(c.is_empty(), "{nome}: {c:?}");
    }
}

// A mesma foto deitada no quadro da câmera dupla (lente de baixo) sai na posição certa do quadro
#[test]
fn referencia_na_lente_de_baixo() {
    let Some(mut m) = motor_real() else { return };
    let img = image::open(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/dados/grace_hopper.jpg"
    ))
    .unwrap()
    .to_rgba8();
    // Quadro 1920×2160: a foto (512×600) colada na lente de baixo, em (100, 1080 + 200)
    let (w, h) = (1920u32, 2160u32);
    let mut quadro = vec![114u8; (w * h * 4) as usize];
    for y in 0..600u32 {
        for x in 0..512u32 {
            let d = (((1280 + y) * w + 100 + x) * 4) as usize;
            quadro[d..d + 4].copy_from_slice(&img.get_pixel(x, y).0);
        }
    }
    let lentes = preparo::lentes(w, h);
    assert_eq!(lentes.len(), 2);
    let e = preparo::preparar(&quadro, w, &lentes[1], m.lado(), Cores::Bgr255);
    let s = m.rodar(&e.dados).unwrap();
    let c: Vec<_> = saida::nms(
        saida::decodificar(&s, m.lado(), m.classes(), 0.3, |k| k == 0),
        0.45,
    )
    .iter()
    .map(|k| saida::para_quadro(k, e.escala, &lentes[1]))
    .collect();
    let p = c.first().expect("pessoa na lente de baixo");
    let esperado = saida::Caixa {
        classe: 0,
        confianca: 1.0,
        x1: 112.0,
        y1: 1297.0,
        x2: 610.0,
        y2: 1871.0,
    };
    assert!(saida::iou(p, &esperado) > 0.8, "{p:?}");
}
// #endregion
