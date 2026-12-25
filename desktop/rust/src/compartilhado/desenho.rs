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

/// A3 deitado, em pontos.
const A3: (f32, f32) = (1190.55, 841.89);
const MARGEM_PDF: f32 = 28.0;
/// Escala de leitura (1 px do desenho = 0,75 pt, como a 96 dpi) e o máximo de páginas.
const ESCALA_LEITURA: f32 = 0.75;
const MAX_PAGINAS: usize = 36;

// O SVG em PDF A3 deitado: a primeira página mostra tudo ajustado à folha; se o desenho
// não cabe legível nela, as seguintes são o pôster em pedaços, na escala de leitura
// (no máximo 36 folhas: além disso, a escala diminui). Vetorial: o texto continua texto
pub fn svg_para_pdf_paginas(svg: &str) -> Result<Vec<u8>, String> {
    use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref};
    let arvore = arvore(svg)?;
    let (w, h) = (arvore.size().width(), arvore.size().height());
    let (pw, ph) = A3;
    let (uw, uh) = (pw - 2.0 * MARGEM_PDF, ph - 2.0 * MARGEM_PDF);
    let (bloco, desenho) = svg2pdf::to_chunk(&arvore, svg2pdf::ConversionOptions::default()).map_err(|e| format!("não foi possível gerar o PDF: {e}"))?;

    // As folhas: (escala, deslocamento x e y do desenho na folha)
    let ajuste = (uw / w).min(uh / h);
    let mut folhas = vec![(ajuste.min(ESCALA_LEITURA * 2.0), MARGEM_PDF + (uw - w * ajuste.min(ESCALA_LEITURA * 2.0)) / 2.0, 0.0_f32)];
    if ajuste < ESCALA_LEITURA {
        let mut k = ESCALA_LEITURA;
        let pedacos = |k: f32| ((w * k / uw).ceil().max(1.0) as usize, (h * k / uh).ceil().max(1.0) as usize);
        while { let (c, l) = pedacos(k); c * l > MAX_PAGINAS } {
            k *= 0.9;
        }
        let (colunas, linhas) = pedacos(k);
        for l in 0..linhas {
            for c in 0..colunas {
                folhas.push((k, MARGEM_PDF - c as f32 * uw, l as f32 * uh));
            }
        }
    }

    // Renumera o bloco do desenho para depois das referências das folhas
    let primeiro = 3 + folhas.len() as i32 * 2;
    let mut mapa = std::collections::HashMap::new();
    let mut proximo = primeiro;
    let bloco = bloco.renumber(|antigo| *mapa.entry(antigo).or_insert_with(|| {
        let r = Ref::new(proximo);
        proximo += 1;
        r
    }));
    let desenho = mapa.get(&desenho).copied().ok_or("o desenho do PDF se perdeu")?;

    let mut pdf = Pdf::new();
    let (catalogo, arvore_paginas) = (Ref::new(1), Ref::new(2));
    let paginas: Vec<Ref> = (0..folhas.len()).map(|i| Ref::new(3 + i as i32 * 2)).collect();
    pdf.catalog(catalogo).pages(arvore_paginas);
    pdf.pages(arvore_paginas).kids(paginas.iter().copied()).count(folhas.len() as i32);
    let nome = Name(b"D");
    for (i, (k, x, deslocamento_y)) in folhas.iter().enumerate() {
        let conteudo = Ref::new(4 + i as i32 * 2);
        let mut c = Content::new();
        c.save_state();
        c.rect(MARGEM_PDF, MARGEM_PDF, uw, uh);
        c.clip_nonzero();
        c.end_path();
        // O topo do pedaço fica no topo da área útil da folha
        let y = if i == 0 { MARGEM_PDF + (uh - h * k) / 2.0 } else { ph - MARGEM_PDF - h * k + deslocamento_y };
        c.transform([w * k, 0.0, 0.0, h * k, *x, y]);
        c.x_object(nome);
        c.restore_state();
        pdf.stream(conteudo, &c.finish());
        let mut pagina = pdf.page(paginas[i]);
        pagina.media_box(Rect::new(0.0, 0.0, pw, ph)).parent(arvore_paginas).contents(conteudo);
        pagina.resources().x_objects().pair(nome, desenho);
        pagina.finish();
    }
    pdf.extend(&bloco);
    Ok(pdf.finish())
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
        let pdf = svg_para_pdf_paginas(SVG).unwrap();
        assert!(pdf.starts_with(b"%PDF") && contar(&pdf, b"/Type /Page\n") + contar(&pdf, b"/Type /Page ") >= 1);
    }

    fn contar(texto: &[u8], agulha: &[u8]) -> usize {
        texto.windows(agulha.len()).filter(|j| *j == agulha).count()
    }

    #[test]
    fn pdf_grande_vira_poster_em_a3() {
        // 6000 x 3000 px: não cabe legível numa A3 → visão geral + pedaços
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="6000" height="3000"><rect width="6000" height="3000" fill="#eee"/><text x="10" y="30">Olá</text></svg>"##;
        let pdf = svg_para_pdf_paginas(svg).unwrap();
        let folhas = contar(&pdf, b"/MediaBox [0 0 1190.55 841.89]");
        // 6000*0.75/1134.55 → 4 colunas; 3000*0.75/785.89 → 3 linhas; + a visão geral
        assert_eq!(folhas, 13, "visão geral + 12 pedaços");
        // Um desenho enorme fica no máximo com 36 pedaços
        let enorme = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40000" height="40000"><rect width="40000" height="40000" fill="#eee"/></svg>"##;
        assert!(contar(&svg_para_pdf_paginas(enorme).unwrap(), b"/MediaBox [0 0 1190.55 841.89]") <= 37);
    }

    #[test]
    fn escapa() {
        assert_eq!(escapar("<a & \"b\">"), "&lt;a &amp; &quot;b&quot;&gt;");
        assert!(svg_para_png("não é svg", 1.0).is_err());
    }
}
// #endregion
