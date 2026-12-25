//! A saída do YOLOX para caixas: a grade crua ([1, N, 5 + classes], strides 8/16/32) vira
//! centro e tamanho em pixels do modelo, passa pelo limiar e pelo filtro, sobra uma caixa por
//! objeto (NMS) e volta para as coordenadas do quadro inteiro (escala e lente).

use super::preparo::Lente;

// #region Tipos
/// Um objeto achado, em pixels do quadro inteiro.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caixa {
    pub classe: usize,
    pub confianca: f32,
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}

impl Caixa {
    // A área (zero se a caixa estiver virada)
    pub fn area(&self) -> f32 {
        (self.x2 - self.x1).max(0.0) * (self.y2 - self.y1).max(0.0)
    }

    // O ponto dos pés (meio da borda de baixo): é ele que diz se o objeto está numa zona
    pub fn pe(&self) -> (f32, f32) {
        ((self.x1 + self.x2) / 2.0, self.y2)
    }
}

/// Os passos da grade do YOLOX.
pub const STRIDES: [u32; 3] = [8, 16, 32];
// #endregion

// #region Decodificação
// Quantas linhas a saída tem para uma entrada de `lado` (soma das grades)
pub fn linhas(lado: u32) -> usize {
    STRIDES
        .iter()
        .map(|s| ((lado / s) * (lado / s)) as usize)
        .sum()
}

// Decodifica a grade crua: as caixas acima do limiar e aceitas pelo filtro (pixels do modelo)
pub fn decodificar(
    saida: &[f32],
    lado: u32,
    classes: usize,
    limiar: f32,
    aceita: impl Fn(usize) -> bool,
) -> Vec<Caixa> {
    let largura = 5 + classes;
    let mut caixas = Vec::new();
    let mut linha = 0usize;
    for s in STRIDES {
        let n = lado / s;
        for gy in 0..n {
            for gx in 0..n {
                let Some(v) = saida.get(linha * largura..(linha + 1) * largura) else {
                    return caixas;
                };
                linha += 1;
                let objeto = v[4];
                if objeto < limiar {
                    continue;
                }
                // A classe mais provável, e a confiança = objeto × classe
                let (classe, prob) = v[5..].iter().enumerate().fold((0, f32::MIN), |m, (i, p)| {
                    if *p > m.1 { (i, *p) } else { m }
                });
                let confianca = objeto * prob;
                if confianca < limiar || !aceita(classe) {
                    continue;
                }
                let s = s as f32;
                let (cx, cy) = ((v[0] + gx as f32) * s, (v[1] + gy as f32) * s);
                let (w, h) = (v[2].exp() * s, v[3].exp() * s);
                caixas.push(Caixa {
                    classe,
                    confianca,
                    x1: cx - w / 2.0,
                    y1: cy - h / 2.0,
                    x2: cx + w / 2.0,
                    y2: cy + h / 2.0,
                });
            }
        }
    }
    caixas
}
// #endregion

// #region NMS
// Interseção sobre união de duas caixas
pub fn iou(a: &Caixa, b: &Caixa) -> f32 {
    let w = (a.x2.min(b.x2) - a.x1.max(b.x1)).max(0.0);
    let h = (a.y2.min(b.y2) - a.y1.max(b.y1)).max(0.0);
    let inter = w * h;
    let uniao = a.area() + b.area() - inter;
    if uniao <= 0.0 { 0.0 } else { inter / uniao }
}

// Uma caixa por objeto: das que se sobrepõem (mesma classe, IoU acima do limite), fica a de
// maior confiança
pub fn nms(mut caixas: Vec<Caixa>, limite_iou: f32) -> Vec<Caixa> {
    caixas.sort_by(|a, b| b.confianca.total_cmp(&a.confianca));
    let mut ficam: Vec<Caixa> = Vec::new();
    for c in caixas {
        if !ficam
            .iter()
            .any(|f| f.classe == c.classe && iou(f, &c) > limite_iou)
        {
            ficam.push(c);
        }
    }
    ficam
}
// #endregion

// #region Coordenadas
// Do modelo para o quadro inteiro: desfaz a escala, soma a posição da lente e corta na borda
pub fn para_quadro(c: &Caixa, escala: f32, lente: &Lente) -> Caixa {
    let (lx, ly) = (lente.x as f32, lente.y as f32);
    let (lw, lh) = (lente.largura as f32, lente.altura as f32);
    let tx = |v: f32| lx + (v / escala).clamp(0.0, lw);
    let ty = |v: f32| ly + (v / escala).clamp(0.0, lh);
    Caixa {
        x1: tx(c.x1),
        y1: ty(c.y1),
        x2: tx(c.x2),
        y2: ty(c.y2),
        ..*c
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // Uma saída sintética de 32×32 com 2 classes: uma pessoa na célula (1, 2) do stride 8
    fn saida_sintetica() -> (Vec<f32>, u32) {
        let lado = 32;
        let mut s = vec![0.0f32; linhas(lado) * 7];
        // Stride 8: grade 4×4, célula (gx=1, gy=2) é a linha 2×4+1 = 9
        let l = 9 * 7;
        s[l..l + 7].copy_from_slice(&[0.5, 0.5, 0.0, (2.0f32).ln(), 0.9, 0.8, 0.1]);
        (s, lado)
    }

    // A grade vira centro (12, 20) e tamanho 8×16 em pixels do modelo, com conf 0,72
    #[test]
    fn decodifica_a_grade() {
        let (s, lado) = saida_sintetica();
        assert_eq!(linhas(lado), 16 + 4 + 1);
        let c = decodificar(&s, lado, 2, 0.3, |_| true);
        assert_eq!(c.len(), 1);
        let c = c[0];
        assert_eq!(c.classe, 0);
        assert!((c.confianca - 0.72).abs() < 1e-5);
        assert!((c.x1 - 8.0).abs() < 1e-4 && (c.x2 - 16.0).abs() < 1e-4);
        assert!((c.y1 - 12.0).abs() < 1e-4 && (c.y2 - 28.0).abs() < 1e-4);
    }

    // O limiar e o filtro tiram a caixa
    #[test]
    fn limiar_e_filtro() {
        let (s, lado) = saida_sintetica();
        assert!(decodificar(&s, lado, 2, 0.8, |_| true).is_empty());
        assert!(decodificar(&s, lado, 2, 0.3, |c| c != 0).is_empty());
    }

    // Duas caixas quase iguais da mesma classe viram uma; de classes diferentes, ficam
    #[test]
    fn nms_por_classe() {
        let a = Caixa {
            classe: 0,
            confianca: 0.9,
            x1: 0.0,
            y1: 0.0,
            x2: 10.0,
            y2: 10.0,
        };
        let b = Caixa {
            confianca: 0.8,
            x1: 1.0,
            ..a
        };
        let c = Caixa { classe: 2, ..b };
        let longe = Caixa {
            x1: 50.0,
            x2: 60.0,
            ..b
        };
        let r = nms(vec![b, a, c, longe], 0.45);
        assert_eq!(r.len(), 3);
        assert_eq!(r[0].confianca, 0.9);
    }

    // Na lente de baixo da câmera dupla a caixa desce 1080 e volta à escala do quadro
    #[test]
    fn coordenadas_por_lente() {
        let lente = Lente {
            x: 0,
            y: 1080,
            largura: 1920,
            altura: 1080,
        };
        let escala = 416.0 / 1920.0;
        let c = Caixa {
            classe: 0,
            confianca: 1.0,
            x1: 104.0,
            y1: 52.0,
            x2: 208.0,
            y2: 500.0,
        };
        let q = para_quadro(&c, escala, &lente);
        assert!((q.x1 - 480.0).abs() < 0.01 && (q.x2 - 960.0).abs() < 0.01);
        assert!((q.y1 - (1080.0 + 240.0)).abs() < 0.01);
        // y2 passava da lente (500 / escala > 1080): fica na borda de baixo dela
        assert!((q.y2 - 2160.0).abs() < 0.01);
    }
}
// #endregion
