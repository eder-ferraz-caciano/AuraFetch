//! Prévia local do layout em SVG, sem rede: retângulo da etiqueta, linhas, barras e QR de
//! verdade (pelo codificador do Aylis) e os textos como caixas do tamanho aproximado (o SVG
//! do Aylis não desenha texto). O elemento escolhido fica com contorno vermelho.

use aylis::core::providers::{BarcodeImage, BarcodeOptions, BarcodeProvider};
use aylis::providers::barcodes::BuiltinBarcodes;

use super::elementos::{Elemento, Tipo};

// #region SVG
// O SVG da etiqueta (largura e altura em dots) com o elemento `escolhido` destacado
pub fn svg(lista: &[Elemento], largura: i32, altura: i32, escolhido: Option<usize>) -> String {
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {largura} {altura}\" width=\"{largura}\" height=\"{altura}\">\n<rect width=\"{largura}\" height=\"{altura}\" fill=\"#ffffff\" stroke=\"#999999\" stroke-width=\"2\"/>\n"
    );
    for (i, e) in lista.iter().enumerate() {
        let (corpo, caixa) = desenhar(e);
        svg.push_str(&corpo);
        if Some(i) == escolhido
            && let Some((x, y, w, h)) = caixa
        {
            svg.push_str(&format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"#e53935\" stroke-width=\"3\"/>\n", x - 4, y - 4, w + 8, h + 8));
        }
    }
    svg.push_str("</svg>\n");
    svg
}

// O desenho de um elemento e a caixa que ele ocupa
fn desenhar(e: &Elemento) -> (String, Option<(i32, i32, i32, i32)>) {
    match e.tipo {
        Tipo::Linha => {
            let (w, h) = (e.largura.max(1), e.altura.max(1));
            (
                format!(
                    "<rect x=\"{}\" y=\"{}\" width=\"{w}\" height=\"{h}\" fill=\"#000000\"/>\n",
                    e.x, e.y
                ),
                Some((e.x, e.y, w, h)),
            )
        }
        Tipo::Texto => {
            // Sem fonte (altura 0) a prévia usa um tamanho comum
            let h = if e.altura > 0 { e.altura.max(10) } else { 20 };
            let w = (e.dado.chars().count() as f64 * h as f64 * 0.55) as i32;
            let linha = format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{w}\" height=\"{h}\" fill=\"#cfd8dc\"/>\n<rect x=\"{}\" y=\"{}\" width=\"{w}\" height=\"{}\" fill=\"#455a64\"/>\n",
                e.x,
                e.y,
                e.x,
                e.y + h - 3,
                3
            );
            (linha, Some((e.x, e.y, w, h)))
        }
        Tipo::Barras => barras(e),
        Tipo::Qr => qr(e),
        Tipo::Config | Tipo::Desconhecido => (String::new(), None),
    }
}

// Código 128 com os módulos de verdade
fn barras(e: &Elemento) -> (String, Option<(i32, i32, i32, i32)>) {
    let modulo = e.modulo.clamp(1, 10);
    let altura = e.altura.max(10);
    let Ok(BarcodeImage::Linear { modules, .. }) =
        BuiltinBarcodes.encode("code128", &e.dado, &BarcodeOptions::default())
    else {
        return (String::new(), None);
    };
    let corpo: String = modules
        .iter()
        .enumerate()
        .filter(|(_, m)| **m)
        .map(|(i, _)| {
            format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{modulo}\" height=\"{altura}\"/>\n",
                e.x + i as i32 * modulo,
                e.y
            )
        })
        .collect();
    (
        corpo,
        Some((e.x, e.y, modules.len() as i32 * modulo, altura)),
    )
}

// QR Code com os módulos de verdade (o ZPL põe 10 dots de margem em cima)
fn qr(e: &Elemento) -> (String, Option<(i32, i32, i32, i32)>) {
    let modulo = e.modulo.clamp(1, 10);
    let Ok(BarcodeImage::Matrix { width, modules }) =
        BuiltinBarcodes.encode("qr", &e.dado, &BarcodeOptions::default())
    else {
        return (String::new(), None);
    };
    let y0 = e.y + 10;
    let corpo: String = modules
        .iter()
        .enumerate()
        .filter(|(_, m)| **m)
        .map(|(i, _)| {
            format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{modulo}\" height=\"{modulo}\"/>\n",
                e.x + (i % width) as i32 * modulo,
                y0 + (i / width) as i32 * modulo
            )
        })
        .collect();
    let lado = width as i32 * modulo;
    (corpo, Some((e.x, y0, lado, lado)))
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::etiquetas::elementos::Linguagem;
    use crate::modulos::etiquetas::{modelos, zpl};

    #[test]
    fn desenha_o_modelo_com_destaque() {
        let lista = zpl::ler(&modelos::modelo(Linguagem::Zpl, 10.0, 5.0));
        let s = svg(&lista, 800, 400, Some(2));
        assert!(s.starts_with("<svg") && s.matches("<rect").count() > 300);
        assert_eq!(s.matches("#e53935").count(), 1);
    }
}
// #endregion
