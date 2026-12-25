//! Converte um SVG (o desenho exportado dos diagramas) em PNG e em PDF, com as fontes do
//! sistema. O SVG é a fonte única: a imagem e o PDF saem iguais a ele.

use std::sync::Arc;

use svg2pdf::usvg;

// #region Conversões
// Lê o SVG com as fontes do sistema
fn arvore(svg: &str) -> Result<usvg::Tree, String> {
    let mut opcoes = usvg::Options::default();
    let mut fontes = usvg::fontdb::Database::new();
    fontes.load_system_fonts();
    opcoes.fontdb = Arc::new(fontes);
    opcoes.font_family = "DejaVu Sans".into();
    usvg::Tree::from_str(svg, &opcoes).map_err(|e| format!("o desenho não pôde ser lido: {e}"))
}

// O SVG em PNG na escala dada (2.0 = nítido em tela HiDPI), com limite de tamanho
pub fn svg_para_png(svg: &str, escala: f32) -> Result<Vec<u8>, String> {
    let arvore = arvore(svg)?;
    let tamanho = arvore.size();
    let maior = tamanho.width().max(tamanho.height()) * escala;
    let escala = if maior > 16000.0 { escala * 16000.0 / maior } else { escala };
    let largura = (tamanho.width() * escala).ceil().max(1.0) as u32;
    let altura = (tamanho.height() * escala).ceil().max(1.0) as u32;
    let mut imagem = resvg::tiny_skia::Pixmap::new(largura, altura).ok_or("a imagem é grande demais para exportar")?;
    resvg::render(&arvore, resvg::tiny_skia::Transform::from_scale(escala, escala), &mut imagem.as_mut());
    imagem.encode_png().map_err(|e| format!("não foi possível gerar o PNG: {e}"))
}

// O SVG em PDF de uma página do tamanho do desenho (vetorial: o texto continua texto)
pub fn svg_para_pdf(svg: &str) -> Result<Vec<u8>, String> {
    let arvore = arvore(svg)?;
    svg2pdf::to_pdf(&arvore, svg2pdf::ConversionOptions::default(), svg2pdf::PageOptions::default())
        .map_err(|e| format!("não foi possível gerar o PDF: {e}"))
}

// Um texto seguro dentro do SVG
pub fn escapar(texto: &str) -> String {
    texto.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    const SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="120" height="60"><rect width="120" height="60" fill="#fff"/><text x="10" y="30">Olá &amp; tchau</text></svg>"##;

    #[test]
    fn png_e_pdf() {
        let png = svg_para_png(SVG, 2.0).unwrap();
        assert_eq!(&png[1..4], b"PNG");
        let pdf = svg_para_pdf(SVG).unwrap();
        assert!(pdf.starts_with(b"%PDF"));
    }

    #[test]
    fn escapa() {
        assert_eq!(escapar("<a & \"b\">"), "&lt;a &amp; &quot;b&quot;&gt;");
        assert!(svg_para_png("não é svg", 1.0).is_err());
    }
}
// #endregion
