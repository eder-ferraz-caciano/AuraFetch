//! O que a detecção desenha por cima do vídeo: as caixas com a classe e a confiança, as
//! zonas de alerta e a zona sendo desenhada. O vídeo aparece encaixado (contain) no player;
//! as contas de tela ↔ quadro ficam aqui, testadas sem tela.

use aylis::prelude::*;

use crate::modulos::deteccao::classes::{self, Grupo};
use crate::modulos::deteccao::saida::Caixa;
use crate::modulos::deteccao::zonas::Zona;

// #region Estado
/// O que desenhar (a tela atualiza; a pintura do player lê).
#[derive(Clone, Default)]
pub struct Sobreposicao {
    /// Tamanho do quadro do vídeo (0: sem vídeo, nada desenhado).
    pub largura: u32,
    pub altura: u32,
    pub caixas: Vec<Caixa>,
    pub zonas: Vec<Zona>,
    /// A zona em desenho: os pontos já clicados (frações do quadro).
    pub desenhando: Option<Vec<(f32, f32)>>,
}
// #endregion

// #region Coordenadas
// Onde o vídeo aparece no player (encaixado, centralizado): x, y, largura, altura
pub fn area_do_video(controle: RectF, largura: u32, altura: u32) -> RectF {
    if largura == 0 || altura == 0 || controle.width <= 0.0 || controle.height <= 0.0 {
        return RectF::new(controle.x, controle.y, 0.0, 0.0);
    }
    let escala = (controle.width / largura as f32).min(controle.height / altura as f32);
    let (w, h) = (largura as f32 * escala, altura as f32 * escala);
    RectF::new(
        controle.x + (controle.width - w) / 2.0,
        controle.y + (controle.height - h) / 2.0,
        w,
        h,
    )
}

// Um clique no player em frações do quadro (None: fora da imagem)
pub fn para_fracao(controle: RectF, largura: u32, altura: u32, x: f32, y: f32) -> Option<(f32, f32)> {
    let a = area_do_video(controle, largura, altura);
    if a.width <= 0.0 {
        return None;
    }
    let (fx, fy) = ((x - a.x) / a.width, (y - a.y) / a.height);
    ((0.0..=1.0).contains(&fx) && (0.0..=1.0).contains(&fy)).then_some((fx, fy))
}
// #endregion

// #region Pintura
// A cor de cada grupo: pessoa laranja, veículo azul, animal verde, objeto cinza
fn cor(classe: usize) -> Color {
    match classes::grupo(classe) {
        Grupo::Pessoa => Color::rgb(255, 138, 61),
        Grupo::Veiculo => Color::rgb(77, 171, 247),
        Grupo::Animal => Color::rgb(105, 219, 124),
        Grupo::Outro => Color::rgb(173, 181, 189),
    }
}

/// A cor das zonas (violeta do tema).
const COR_ZONA: Color = Color::rgb(151, 117, 250);

// Desenha a sobreposição dentro de `controle` (o retângulo do player)
pub fn pintar(canvas: &mut dyn Canvas, controle: RectF, s: &Sobreposicao) {
    let a = area_do_video(controle, s.largura, s.altura);
    if a.width <= 0.0 {
        return;
    }
    let ponto = |(fx, fy): (f32, f32)| (a.x + fx * a.width, a.y + fy * a.height);
    // Zonas: o polígono preenchido de leve, a borda e o nome
    for zona in &s.zonas {
        if zona.pontos.len() < 3 {
            continue;
        }
        let mut path = Path::new();
        for (i, p) in zona.pontos.iter().enumerate() {
            let (x, y) = ponto(*p);
            if i == 0 {
                path.move_to(x, y);
            } else {
                path.line_to(x, y);
            }
        }
        path.close();
        canvas.fill_path(&path, &Brush::Solid(COR_ZONA.with_opacity(0.16)));
        // Contorno escuro por baixo: a linha aparece em vídeo claro e escuro
        canvas.stroke_path(&path, &Stroke::new(Color::rgb(16, 16, 20).with_opacity(0.8), 5.0));
        canvas.stroke_path(&path, &Stroke::new(COR_ZONA, 2.5));
        let (x, y) = ponto(zona.pontos[0]);
        etiqueta(canvas, x, y, &zona.nome, COR_ZONA);
    }
    // A zona em desenho: as linhas tracejadas e os vértices
    if let Some(pontos) = &s.desenhando {
        let tracejado = Stroke::new(Color::WHITE, 2.0).dashed(vec![6.0, 4.0]);
        for par in pontos.windows(2) {
            let ((x1, y1), (x2, y2)) = (ponto(par[0]), ponto(par[1]));
            canvas.draw_line(PointF::new(x1, y1), PointF::new(x2, y2), &tracejado);
        }
        for p in pontos {
            let (x, y) = ponto(*p);
            canvas.fill_rect(RectF::new(x - 4.0, y - 4.0, 8.0, 8.0), 4.0, &Brush::Solid(Color::WHITE));
        }
    }
    // Caixas: a borda na cor do grupo e a etiqueta "pessoa 87%"
    let (ex, ey) = (a.width / s.largura as f32, a.height / s.altura as f32);
    for c in &s.caixas {
        let r = RectF::new(
            a.x + c.x1 * ex,
            a.y + c.y1 * ey,
            (c.x2 - c.x1) * ex,
            (c.y2 - c.y1) * ey,
        );
        canvas.stroke_rect(r, 3.0, &Stroke::new(cor(c.classe), 2.0));
        let texto = format!("{} {:.0}%", classes::nome(c.classe), c.confianca * 100.0);
        etiqueta(canvas, r.x, r.y, &texto, cor(c.classe));
    }
}

// Uma etiqueta colada em cima do ponto (dentro da imagem quando o ponto está no topo)
fn etiqueta(canvas: &mut dyn Canvas, x: f32, y: f32, texto: &str, fundo: Color) {
    let largura = 8.0 + texto.chars().count() as f32 * 6.6;
    let topo = if y >= 18.0 { y - 18.0 } else { y };
    let r = RectF::new(x, topo, largura, 18.0);
    canvas.fill_rect(r, 3.0, &Brush::Solid(fundo));
    let estilo = TextStyle {
        font: FontSpec {
            size: 11.0,
            weight: FontWeight::SemiBold,
            ..FontSpec::default()
        },
        color: Color::rgb(16, 16, 20),
        ..TextStyle::default()
    };
    canvas.draw_text(texto, RectF::new(x + 4.0, topo, largura - 4.0, 18.0), &estilo);
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // O vídeo 1920×2160 num player 800×450: fica no meio, com faixas dos lados
    #[test]
    fn video_encaixado_no_player() {
        let a = area_do_video(RectF::new(0.0, 0.0, 800.0, 450.0), 1920, 2160);
        assert!((a.height - 450.0).abs() < 0.01);
        assert!((a.width - 400.0).abs() < 0.01);
        assert!((a.x - 200.0).abs() < 0.01);
    }

    // O clique vira fração do quadro; nas faixas, fora da imagem
    #[test]
    fn clique_em_fracao() {
        let r = RectF::new(0.0, 0.0, 800.0, 450.0);
        let (fx, fy) = para_fracao(r, 1920, 2160, 400.0, 225.0).unwrap();
        assert!((fx - 0.5).abs() < 1e-4 && (fy - 0.5).abs() < 1e-4);
        assert!(para_fracao(r, 1920, 2160, 100.0, 225.0).is_none());
        assert!(para_fracao(r, 0, 0, 400.0, 225.0).is_none());
    }
}
// #endregion
