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
    let escala = if maior > 16000.0 {
        escala * 16000.0 / maior
    } else {
        escala
    };
    let largura = (tamanho.width() * escala).ceil().max(1.0) as u32;
    let altura = (tamanho.height() * escala).ceil().max(1.0) as u32;
    let mut imagem = resvg::tiny_skia::Pixmap::new(largura, altura)
        .ok_or("a imagem é grande demais para exportar")?;
    resvg::render(
        &arvore,
        resvg::tiny_skia::Transform::from_scale(escala, escala),
        &mut imagem.as_mut(),
    );
    imagem
        .encode_png()
        .map_err(|e| format!("não foi possível gerar o PNG: {e}"))
}

// O SVG em PDF de uma página do tamanho do desenho (vetorial: o texto continua texto)
pub fn svg_para_pdf(svg: &str) -> Result<Vec<u8>, String> {
    let arvore = arvore(svg)?;
    svg2pdf::to_pdf(
        &arvore,
        svg2pdf::ConversionOptions::default(),
        svg2pdf::PageOptions::default(),
    )
    .map_err(|e| format!("não foi possível gerar o PDF: {e}"))
}

/// A3 deitado, em pontos.
const A3: (f32, f32) = (1190.55, 841.89);
const MARGEM_PDF: f32 = 28.0;
/// Escala de leitura (1 px do desenho = 0,75 pt, como a 96 dpi) e o máximo de páginas.
const ESCALA_LEITURA: f32 = 0.75;
const MAX_PAGINAS: usize = 36;

/// Quanto cada folha do pôster repete da vizinha (fração da área útil): um card menor que
/// isso sai inteiro em pelo menos uma folha.
const SOBREPOSICAO: f32 = 0.22;

/// Uma folha do pôster: a origem e o tamanho do pedaço (em px do desenho), e a posição.
struct Folha {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    linha: usize,
    coluna: usize,
}

// O SVG em PDF A3 deitado. A primeira página mostra tudo ajustado à folha, com a grade das
// folhas e o índice; se o desenho não cabe legível nela, as seguintes são o pôster na escala
// de leitura: só os pedaços que têm conteúdo (`conteudo`: os retângulos dos cards, em px do
// SVG), com sobreposição entre vizinhas e a marca "Linha L, coluna C" em cada folha
// (no máximo 36 folhas: além disso, a escala diminui). Vetorial: o texto continua texto
pub fn svg_para_pdf_paginas(
    svg: &str,
    conteudo: &[(f32, f32, f32, f32)],
) -> Result<Vec<u8>, String> {
    use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref, Str};
    let arvore = arvore(svg)?;
    let (w, h) = (arvore.size().width(), arvore.size().height());
    let (pw, ph) = A3;
    // Espaço para a marca no topo de cada folha
    let topo = 18.0;
    let (uw, uh) = (pw - 2.0 * MARGEM_PDF, ph - 2.0 * MARGEM_PDF - topo);
    let (bloco, desenho) = svg2pdf::to_chunk(&arvore, svg2pdf::ConversionOptions::default())
        .map_err(|e| format!("não foi possível gerar o PDF: {e}"))?;
    let tudo = [(0.0, 0.0, w, h)];
    let conteudo = if conteudo.is_empty() {
        &tudo[..]
    } else {
        conteudo
    };

    // As folhas do pôster, pelo conteúdo
    let ajuste = (uw / w).min(uh / h).min(ESCALA_LEITURA * 2.0);
    let mut folhas: Vec<Folha> = Vec::new();
    let mut k = ESCALA_LEITURA;
    if ajuste < ESCALA_LEITURA {
        loop {
            folhas = pedacos(conteudo, uw / k, uh / k);
            if folhas.len() <= MAX_PAGINAS {
                break;
            }
            k *= 0.9;
        }
    }

    let total = 1 + folhas.len();
    let primeiro = 4 + total as i32 * 2;
    let mut mapa = std::collections::HashMap::new();
    let mut proximo = primeiro;
    let bloco = bloco.renumber(|antigo| {
        *mapa.entry(antigo).or_insert_with(|| {
            let r = Ref::new(proximo);
            proximo += 1;
            r
        })
    });
    let desenho = mapa
        .get(&desenho)
        .copied()
        .ok_or("o desenho do PDF se perdeu")?;

    let mut pdf = Pdf::new();
    let (catalogo, arvore_paginas, fonte) = (Ref::new(1), Ref::new(2), Ref::new(3));
    let paginas: Vec<Ref> = (0..total).map(|i| Ref::new(4 + i as i32 * 2)).collect();
    pdf.catalog(catalogo).pages(arvore_paginas);
    pdf.pages(arvore_paginas)
        .kids(paginas.iter().copied())
        .count(total as i32);
    pdf.type1_font(fonte)
        .base_font(Name(b"Helvetica"))
        .encoding_predefined(Name(b"WinAnsiEncoding"));
    let (nome, nome_fonte) = (Name(b"D"), Name(b"F"));
    // Texto em WinAnsi (o latim com acento)
    let texto = |c: &mut Content, x: f32, y: f32, tamanho: f32, t: &str| {
        let bytes: Vec<u8> = t
            .chars()
            .map(|ch| if (ch as u32) < 256 { ch as u8 } else { b'?' })
            .collect();
        c.begin_text()
            .set_font(nome_fonte, tamanho)
            .next_line(x, y)
            .show(Str(&bytes))
            .end_text();
    };

    for i in 0..total {
        let conteudo_ref = Ref::new(5 + i as i32 * 2);
        let mut c = Content::new();
        c.save_state();
        c.rect(MARGEM_PDF, MARGEM_PDF, uw, uh);
        c.clip_nonzero();
        c.end_path();
        if i == 0 {
            // Visão geral: o desenho inteiro ajustado, centrado. Com pôster, sobra uma margem à
            // esquerda (as linhas), em cima (as colunas) e embaixo (a legenda das páginas): o
            // índice fica fora do desenho e nunca cobre um card
            let legenda: Vec<String> = folhas
                .iter()
                .enumerate()
                .map(|(n, f)| format!("L{} C{} (p. {})", f.linha, f.coluna, n + 2))
                .collect();
            let mut linhas_legenda: Vec<String> = Vec::new();
            for item in &legenda {
                match linhas_legenda.last_mut() {
                    Some(l) if (l.chars().count() + 4 + item.chars().count()) as f32 * 4.6 < uw => {
                        l.push_str("    ");
                        l.push_str(item);
                    }
                    _ => linhas_legenda.push(item.clone()),
                }
            }
            let (ml, mt, mb) = if folhas.is_empty() {
                (0.0, 0.0, 0.0)
            } else {
                (22.0, 14.0, 6.0 + linhas_legenda.len() as f32 * 11.0)
            };
            let (aw, ah) = (uw - ml, uh - mt - mb);
            let ag = (aw / w).min(ah / h).min(ESCALA_LEITURA * 2.0);
            let (x, y) = (
                MARGEM_PDF + ml + (aw - w * ag) / 2.0,
                MARGEM_PDF + mb + (ah - h * ag) / 2.0,
            );
            c.transform([w * ag, 0.0, 0.0, h * ag, x, y]);
            c.x_object(nome);
            c.restore_state();
            // A grade das folhas por cima do desenho, só as linhas
            c.set_stroke_rgb(0.92, 0.35, 0.05).set_line_width(0.8);
            for f in &folhas {
                let fx = x + f.x * ag;
                let fy = y + (h - f.y - f.h) * ag;
                c.rect(fx, fy, f.w * ag, f.h * ag).stroke();
            }
            // Os rótulos nas margens: C1, C2... em cima de cada coluna; L1, L2... à esquerda
            c.set_fill_rgb(0.85, 0.3, 0.02);
            let mut feitas = std::collections::BTreeSet::new();
            for f in &folhas {
                if feitas.insert((0, f.coluna)) {
                    let rotulo = format!("C{}", f.coluna);
                    let cx = x + (f.x + f.w / 2.0) * ag - rotulo.len() as f32 * 2.3;
                    texto(
                        &mut c,
                        cx,
                        (y + h * ag + 4.0).min(MARGEM_PDF + uh - 9.0),
                        8.0,
                        &rotulo,
                    );
                }
                if feitas.insert((1, f.linha)) {
                    let cy = y + (h - f.y - f.h / 2.0) * ag - 3.0;
                    texto(
                        &mut c,
                        (x - 18.0).max(MARGEM_PDF),
                        cy,
                        8.0,
                        &format!("L{}", f.linha),
                    );
                }
            }
            // A legenda: a página de cada folha
            for (n, l) in linhas_legenda.iter().enumerate() {
                texto(
                    &mut c,
                    MARGEM_PDF,
                    MARGEM_PDF + mb - 11.0 * (n + 1) as f32 + 2.0,
                    8.0,
                    l,
                );
            }
            c.set_fill_rgb(0.2, 0.2, 0.25);
            let rotulo = if folhas.is_empty() {
                "Visão geral".to_string()
            } else {
                format!(
                    "Visão geral: {} folhas no pôster (L = linha, C = coluna; as vizinhas repetem uma faixa para colar)",
                    folhas.len()
                )
            };
            texto(&mut c, MARGEM_PDF, ph - MARGEM_PDF - 10.0, 10.0, &rotulo);
        } else {
            let f = &folhas[i - 1];
            // O topo do pedaço no topo da área útil
            let x = MARGEM_PDF - f.x * k;
            let y = MARGEM_PDF + uh - h * k + f.y * k;
            c.transform([w * k, 0.0, 0.0, h * k, x, y]);
            c.x_object(nome);
            c.restore_state();
            c.set_fill_rgb(0.2, 0.2, 0.25);
            texto(
                &mut c,
                MARGEM_PDF,
                ph - MARGEM_PDF - 10.0,
                10.0,
                &format!(
                    "Linha {}, coluna {} - folha {} de {}",
                    f.linha,
                    f.coluna,
                    i,
                    folhas.len()
                ),
            );
        }
        pdf.stream(conteudo_ref, &c.finish());
        let mut pagina = pdf.page(paginas[i]);
        pagina
            .media_box(Rect::new(0.0, 0.0, pw, ph))
            .parent(arvore_paginas)
            .contents(conteudo_ref);
        let mut recursos = pagina.resources();
        recursos.x_objects().pair(nome, desenho);
        recursos.fonts().pair(nome_fonte, fonte);
        recursos.finish();
        pagina.finish();
    }
    pdf.extend(&bloco);
    Ok(pdf.finish())
}

// A grade de folhas sobre a caixa do conteúdo. A sobreposição entre vizinhas é o maior card
// (mais uma folga), para todo card sair inteiro em alguma folha; as folhas se espalham por
// igual da primeira à última borda do conteúdo (sem folha quase vazia na beira); só as que
// tocam algum card ficam
fn pedacos(conteudo: &[(f32, f32, f32, f32)], fw: f32, fh: f32) -> Vec<Folha> {
    let margem = 12.0;
    let x0 = conteudo.iter().map(|c| c.0).fold(f32::MAX, f32::min) - margem;
    let y0 = conteudo.iter().map(|c| c.1).fold(f32::MAX, f32::min) - margem;
    let x1 = conteudo.iter().map(|c| c.0 + c.2).fold(f32::MIN, f32::max) + margem;
    let y1 = conteudo.iter().map(|c| c.1 + c.3).fold(f32::MIN, f32::max) + margem;
    let sobra_x = (conteudo.iter().map(|c| c.2).fold(0.0, f32::max) + 2.0 * margem)
        .clamp(fw * 0.08, fw * SOBREPOSICAO * 2.0);
    let sobra_y = (conteudo.iter().map(|c| c.3).fold(0.0, f32::max) + 2.0 * margem)
        .clamp(fh * 0.08, fh * SOBREPOSICAO * 2.0);
    let eixo = |inicio: f32, fim: f32, folha: f32, sobra: f32| -> Vec<f32> {
        let tamanho = fim - inicio;
        if tamanho <= folha {
            return vec![inicio - (folha - tamanho) / 2.0];
        }
        let n = ((tamanho - folha) / (folha - sobra)).ceil() as usize + 1;
        let passo = (tamanho - folha) / (n - 1) as f32;
        (0..n).map(|i| inicio + i as f32 * passo).collect()
    };
    let (xs, ys) = (eixo(x0, x1, fw, sobra_x), eixo(y0, y1, fh, sobra_y));
    let mut folhas = Vec::new();
    for (l, y) in ys.iter().enumerate() {
        for (c, x) in xs.iter().enumerate() {
            let toca = conteudo
                .iter()
                .any(|k| k.0 < x + fw && k.0 + k.2 > *x && k.1 < y + fh && k.1 + k.3 > *y);
            if toca {
                folhas.push(Folha {
                    x: *x,
                    y: *y,
                    w: fw,
                    h: fh,
                    linha: l + 1,
                    coluna: c + 1,
                });
            }
        }
    }
    folhas
}

// Um texto seguro dentro do SVG
pub fn escapar(texto: &str) -> String {
    texto
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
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
        let pdf = svg_para_pdf_paginas(SVG, &[]).unwrap();
        assert!(
            pdf.starts_with(b"%PDF")
                && contar(&pdf, b"/Type /Page\n") + contar(&pdf, b"/Type /Page ") >= 1
        );
    }

    fn contar(texto: &[u8], agulha: &[u8]) -> usize {
        texto.windows(agulha.len()).filter(|j| *j == agulha).count()
    }

    #[test]
    fn pdf_grande_vira_poster_pelo_conteudo() {
        // 6000 x 3000 px com cards só na metade de cima: as folhas vazias de baixo não saem
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="6000" height="3000"><rect width="6000" height="3000" fill="#eee"/><text x="10" y="30">Olá</text></svg>"##;
        let cards: Vec<(f32, f32, f32, f32)> = (0..20)
            .map(|i| (40.0 + i as f32 * 290.0, 40.0, 250.0, 300.0))
            .collect();
        let pdf = svg_para_pdf_paginas(svg, &cards).unwrap();
        let folhas = contar(&pdf, b"/MediaBox [0 0 1190.55 841.89]");
        // Conteúdo de 5790 x 300 px a 0,75: 1 linha; colunas com 22% de sobreposição
        assert!(
            (2..=8).contains(&folhas),
            "visão geral + uma linha de folhas: {folhas}"
        );
        assert!(
            contar(&pdf, b"Linha 1, coluna 1") == 1 && contar(&pdf, b"Linha 2,") == 0,
            "sem a linha vazia: {} {}",
            contar(&pdf, b"Linha 1, coluna 1"),
            contar(&pdf, b"Linha 2,")
        );
        assert!(
            contar(&pdf, b"L1 C1 \\(p. 2\\)") + contar(&pdf, b"L1 C1 (p. 2)") == 1,
            "o índice na primeira página"
        );
        // Todo card cabe inteiro em alguma folha (a sobreposição é maior que um card)
        let (fw, fh) = ((1190.55 - 56.0) / 0.75, (841.89 - 56.0 - 18.0) / 0.75);
        let pedacos = pedacos(&cards, fw, fh);
        for c in &cards {
            assert!(
                pedacos.iter().any(|f| c.0 >= f.x
                    && c.0 + c.2 <= f.x + f.w
                    && c.1 >= f.y
                    && c.1 + c.3 <= f.y + f.h),
                "card {c:?} cortado em todas"
            );
        }
        // Um desenho enorme fica no máximo com 36 folhas
        let enorme = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40000" height="40000"><rect width="40000" height="40000" fill="#eee"/></svg>"##;
        assert!(
            contar(
                &svg_para_pdf_paginas(enorme, &[]).unwrap(),
                b"/MediaBox [0 0 1190.55 841.89]"
            ) <= 37
        );
    }

    #[test]
    fn escapa() {
        assert_eq!(escapar("<a & \"b\">"), "&lt;a &amp; &quot;b&quot;&gt;");
        assert!(svg_para_png("não é svg", 1.0).is_err());
    }
}
// #endregion
