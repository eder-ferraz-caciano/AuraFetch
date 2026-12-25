//! Do quadro RGBA para a entrada do modelo: as lentes da câmera, o redimensionamento com
//! faixas (letterbox, como o YOLOX foi treinado: canto de cima à esquerda, resto cinza 114) e
//! o tensor CHW em float.

// #region Lentes
/// Um pedaço do quadro que vira uma imagem do modelo (a câmera dupla tem duas).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lente {
    pub x: u32,
    pub y: u32,
    pub largura: u32,
    pub altura: u32,
}

// As lentes do quadro: a câmera dupla manda duas imagens 16:9 empilhadas (1920×2160); só
// esse formato vira duas. Um vídeo em pé (celular, câmera virada) é uma lente só: antes, todo
// quadro mais alto que largo era cortado ao meio e a pessoa saía partida
pub fn lentes(largura: u32, altura: u32) -> Vec<Lente> {
    let metade = altura as f32 / 2.0;
    let proporcao = largura as f32 / metade.max(1.0);
    if (1.74..=1.82).contains(&proporcao) {
        let metade = altura / 2;
        vec![
            Lente {
                x: 0,
                y: 0,
                largura,
                altura: metade,
            },
            Lente {
                x: 0,
                y: metade,
                largura,
                altura: altura - metade,
            },
        ]
    } else {
        vec![Lente {
            x: 0,
            y: 0,
            largura,
            altura,
        }]
    }
}
// #endregion

// #region Tensor
/// Como os pixels entram no modelo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cores {
    /// BGR de 0 a 255 (o YOLOX a partir da 0.2, e os ONNX publicados).
    Bgr255,
    /// RGB normalizado pela média e o desvio do ImageNet (o YOLOX antigo).
    RgbImagenet,
}

/// A entrada pronta: `lado × lado` em CHW e a escala usada (modelo = lente × escala).
pub struct Entrada {
    pub dados: Vec<f32>,
    pub escala: f32,
}

/// O cinza das faixas (o do treino do YOLOX).
const CINZA: f32 = 114.0;

// Redimensiona a lente para caber em `lado × lado` (bilinear) e monta o tensor
pub fn preparar(
    rgba: &[u8],
    largura_total: u32,
    lente: &Lente,
    lado: u32,
    cores: Cores,
) -> Entrada {
    let escala = (lado as f32 / lente.largura as f32).min(lado as f32 / lente.altura as f32);
    let (nl, na) = (
        ((lente.largura as f32 * escala).round() as u32).clamp(1, lado),
        ((lente.altura as f32 * escala).round() as u32).clamp(1, lado),
    );
    let area = (lado * lado) as usize;
    let mut dados = vec![0.0f32; area * 3];
    // As faixas: o cinza já convertido para a escala de cores do modelo
    let fundo = converter([CINZA; 3], cores);
    for c in 0..3 {
        dados[c * area..(c + 1) * area].fill(fundo[c]);
    }
    let passo = 1.0 / escala;
    for y in 0..na {
        // O centro do pixel de destino, levado à lente
        let sy = ((y as f32 + 0.5) * passo - 0.5).clamp(0.0, (lente.altura - 1) as f32);
        let (y0, fy) = (sy.floor() as u32, sy.fract());
        let y1 = (y0 + 1).min(lente.altura - 1);
        for x in 0..nl {
            let sx = ((x as f32 + 0.5) * passo - 0.5).clamp(0.0, (lente.largura - 1) as f32);
            let (x0, fx) = (sx.floor() as u32, sx.fract());
            let x1 = (x0 + 1).min(lente.largura - 1);
            let pixel = |px: u32, py: u32| {
                let i = (((lente.y + py) * largura_total + lente.x + px) * 4) as usize;
                [rgba[i] as f32, rgba[i + 1] as f32, rgba[i + 2] as f32]
            };
            let (a, b, c2, d) = (pixel(x0, y0), pixel(x1, y0), pixel(x0, y1), pixel(x1, y1));
            let mut rgb = [0.0f32; 3];
            for k in 0..3 {
                let cima = a[k] + (b[k] - a[k]) * fx;
                let baixo = c2[k] + (d[k] - c2[k]) * fx;
                rgb[k] = cima + (baixo - cima) * fy;
            }
            let v = converter(rgb, cores);
            let i = (y * lado + x) as usize;
            for k in 0..3 {
                dados[k * area + i] = v[k];
            }
        }
    }
    Entrada { dados, escala }
}

// Um pixel RGB (0–255) na ordem e na escala que o modelo espera
fn converter(rgb: [f32; 3], cores: Cores) -> [f32; 3] {
    match cores {
        Cores::Bgr255 => [rgb[2], rgb[1], rgb[0]],
        Cores::RgbImagenet => {
            const MEDIA: [f32; 3] = [0.485, 0.456, 0.406];
            const DESVIO: [f32; 3] = [0.229, 0.224, 0.225];
            [0, 1, 2].map(|k| (rgb[k] / 255.0 - MEDIA[k]) / DESVIO[k])
        }
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // A câmera dupla vira duas lentes de 1920×1080; uma comum, uma só
    #[test]
    fn lentes_da_camera_dupla() {
        let l = lentes(1920, 2160);
        assert_eq!(l.len(), 2);
        assert_eq!((l[1].y, l[1].altura), (1080, 1080));
        assert_eq!(lentes(1280, 720).len(), 1);
        // Em pé: uma lente só (1080×1920 do celular, 512×600 de uma foto)
        assert_eq!(lentes(1080, 1920).len(), 1);
        assert_eq!(lentes(512, 600).len(), 1);
        assert_eq!(lentes(1280, 1440).len(), 2);
    }

    // Um quadro vermelho de 8×4 em 4×4: metade de cima vermelha (em BGR), embaixo o cinza
    #[test]
    fn letterbox_e_bgr() {
        let rgba: Vec<u8> = (0..8 * 4).flat_map(|_| [200u8, 10, 20, 255]).collect();
        let lente = Lente {
            x: 0,
            y: 0,
            largura: 8,
            altura: 4,
        };
        let e = preparar(&rgba, 8, &lente, 4, Cores::Bgr255);
        assert_eq!(e.escala, 0.5);
        let area = 16;
        // Canal 0 é o B (20), canal 2 é o R (200)
        assert!((e.dados[0] - 20.0).abs() < 0.01);
        assert!((e.dados[2 * area] - 200.0).abs() < 0.01);
        // Linha 2 (fora da imagem, que tem 2 linhas): o cinza
        assert_eq!(e.dados[2 * 4], 114.0);
    }

    // A segunda lente lê os pixels da metade de baixo (quadro 16×18: duas lentes 16×9)
    #[test]
    fn segunda_lente_le_a_metade_de_baixo() {
        let (w, h) = (16u32, 18u32);
        let mut rgba = vec![0u8; (w * h * 4) as usize];
        for i in (w * 9) as usize..(w * h) as usize {
            rgba[i * 4] = 255;
        }
        let l = lentes(w, h);
        assert_eq!(l.len(), 2);
        let area = 16 * 16;
        // Canal 2 (R), primeiro pixel: na lente de baixo é 255; na de cima, 0
        let e = preparar(&rgba, w, &l[1], 16, Cores::Bgr255);
        assert_eq!(e.dados[2 * area], 255.0);
        let e0 = preparar(&rgba, w, &l[0], 16, Cores::Bgr255);
        assert_eq!(e0.dados[2 * area], 0.0);
    }
}
// #endregion
