//! QR Code e códigos de barras: o mesmo codificador do componente Barcode do Aylis, aqui
//! também para validar em lote e exportar em SVG (no app antigo eram duas ferramentas).

use aylis::core::providers::{BarcodeImage, BarcodeOptions, BarcodeProvider, ErrorCorrection};
use aylis::providers::barcodes::BuiltinBarcodes;

use crate::compartilhado::texto::encurtar;

// #region Tipos
/// Os formatos, na ordem do combo: (rótulo, nome no Aylis, dica).
pub const FORMATOS: [(&str, &str, &str); 7] = [
    ("QR Code", "qr", "qualquer texto"),
    ("Code 128", "code128", "qualquer texto ASCII"),
    ("EAN-13", "ean13", "12 ou 13 dígitos"),
    ("EAN-8", "ean8", "7 ou 8 dígitos"),
    ("UPC-A", "upca", "11 ou 12 dígitos"),
    ("Code 39", "code39", "A-Z, 0-9, - . espaço $ / + %"),
    ("ITF", "itf", "dígitos em número par"),
];

/// O resultado de uma linha do lote.
#[derive(Debug, Clone, PartialEq)]
pub struct Linha {
    pub texto: String,
    pub erro: Option<String>,
}

/// Tamanho de um módulo no SVG, em pixels.
const MODULO: usize = 4;
const ALTURA_BARRAS: usize = 120;
// #endregion

// #region Lote
// Valida cada linha não vazia no formato
pub fn validar_lote(texto: &str, formato: &str) -> Vec<Linha> {
    texto
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| Linha {
            texto: l.to_string(),
            erro: codificar(l, formato, ErrorCorrection::default()).err(),
        })
        .collect()
}

// O resumo do lote para o quadro: ✔/✖ por linha
pub fn descrever_lote(linhas: &[Linha]) -> String {
    linhas
        .iter()
        .enumerate()
        .map(|(i, l)| match &l.erro {
            None => format!("✔ {}  {}\n", i + 1, encurtar(&l.texto, 80)),
            Some(erro) => format!("✖ {}  {}  — {erro}\n", i + 1, encurtar(&l.texto, 80)),
        })
        .collect()
}
// #endregion

// #region SVG
// O SVG do código (barras pretas no fundo branco, com margem)
pub fn svg(texto: &str, formato: &str, correcao: ErrorCorrection) -> Result<String, String> {
    let imagem = codificar(texto, formato, correcao)?;
    let (largura, altura, retangulos) = match &imagem {
        BarcodeImage::Matrix { width, modules } => {
            let linhas = modules.len() / width.max(&1);
            let r: Vec<(usize, usize, usize, usize)> = modules
                .iter()
                .enumerate()
                .filter(|(_, m)| **m)
                .map(|(i, _)| {
                    (
                        (i % width + 4) * MODULO,
                        (i / width + 4) * MODULO,
                        MODULO,
                        MODULO,
                    )
                })
                .collect();
            ((width + 8) * MODULO, (linhas + 8) * MODULO, r)
        }
        BarcodeImage::Linear { modules, .. } => {
            let r: Vec<(usize, usize, usize, usize)> = modules
                .iter()
                .enumerate()
                .filter(|(_, m)| **m)
                .map(|(i, _)| ((i + 10) * MODULO / 2, 10, MODULO / 2, ALTURA_BARRAS))
                .collect();
            ((modules.len() + 20) * MODULO / 2, ALTURA_BARRAS + 40, r)
        }
    };
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{largura}\" height=\"{altura}\" viewBox=\"0 0 {largura} {altura}\">\n<rect width=\"100%\" height=\"100%\" fill=\"#fff\"/>\n"
    );
    for (x, y, w, h) in retangulos {
        svg.push_str(&format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\"/>\n"
        ));
    }
    if let BarcodeImage::Linear { text, .. } = &imagem {
        let legivel = text.replace('&', "&amp;").replace('<', "&lt;");
        svg.push_str(&format!("<text x=\"50%\" y=\"{}\" font-family=\"monospace\" font-size=\"18\" text-anchor=\"middle\">{legivel}</text>\n", ALTURA_BARRAS + 32));
    }
    svg.push_str("</svg>\n");
    Ok(svg)
}

// Nome de arquivo seguro a partir do texto do código
pub fn nome_arquivo(texto: &str, indice: usize) -> String {
    let limpo: String = texto
        .chars()
        .take(30)
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    format!("{:03}-{limpo}.svg", indice + 1)
}
// #endregion

// #region Auxiliares
// Codifica pelo provedor do Aylis
fn codificar(
    texto: &str,
    formato: &str,
    correcao: ErrorCorrection,
) -> Result<BarcodeImage, String> {
    // O codificador aceita ITF ímpar (completa sozinho); o ITF de verdade é em pares de dígitos
    if formato == "itf" {
        if !texto.chars().all(|c| c.is_ascii_digit()) {
            return Err("ITF só aceita dígitos.".into());
        }
        if texto.len() % 2 == 1 {
            return Err(format!(
                "ITF precisa de um número par de dígitos (tem {}): ponha um 0 na frente.",
                texto.len()
            ));
        }
    }
    validar_formato(texto, formato)?;
    BuiltinBarcodes.encode(
        formato,
        texto,
        &BarcodeOptions {
            error_correction: correcao,
        },
    )
}

// Confere o texto no formato antes do codificador, com mensagens em português que citam o
// caractere digitado e o nome do formato escolhido (UPC-A não fala de EAN-13)
fn validar_formato(texto: &str, formato: &str) -> Result<(), String> {
    let gs1 = match formato {
        "ean13" => Some(("EAN-13", 13)),
        "ean8" => Some(("EAN-8", 8)),
        "upca" => Some(("UPC-A", 12)),
        _ => None,
    };
    if let Some((nome, total)) = gs1 {
        if let Some(c) = texto.chars().find(|c| !c.is_ascii_digit()) {
            let mostrado = crate::compartilhado::texto::caractere(c);
            return Err(format!(
                "o {nome} só tem dígitos: \"{mostrado}\" não entra."
            ));
        }
        let n = texto.len();
        if n != total && n != total - 1 {
            return Err(format!(
                "o {nome} tem {total} dígitos (ou {} sem o verificador), não {n}.",
                total - 1
            ));
        }
        if n == total {
            let esperado = digito_gs1(&texto[..n - 1]);
            let atual = texto.as_bytes()[n - 1] - b'0';
            if esperado != atual {
                return Err(format!(
                    "o dígito verificador do {nome} deveria ser {esperado}, não {atual}."
                ));
            }
        }
    }
    if formato == "code39" {
        let aceito =
            |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || "-. $/+%".contains(c);
        if let Some(c) = texto.chars().find(|c| !aceito(*c)) {
            let mostrado = crate::compartilhado::texto::caractere(c);
            let dica = if c.is_ascii_lowercase() {
                " (use maiúsculas)"
            } else {
                ""
            };
            return Err(format!(
                "o Code 39 aceita A-Z, 0-9 e - . espaço $ / + %: \"{mostrado}\" não entra{dica}."
            ));
        }
    }
    if formato == "code128" {
        if let Some(c) = texto
            .chars()
            .find(|c| !c.is_ascii() || c.is_ascii_control())
        {
            let mostrado = crate::compartilhado::texto::caractere(c);
            return Err(format!(
                "o Code 128 aceita só ASCII (letras sem acento, números e símbolos): \"{mostrado}\" não entra."
            ));
        }
    }
    Ok(())
}

// O dígito verificador GS1 (EAN/UPC): pesos 3 e 1 alternados da direita para a esquerda
fn digito_gs1(dados: &str) -> u8 {
    let soma: u32 = dados
        .bytes()
        .rev()
        .enumerate()
        .map(|(i, b)| u32::from(b - b'0') * if i % 2 == 0 { 3 } else { 1 })
        .sum();
    ((10 - soma % 10) % 10) as u8
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn valida_lote_por_formato() {
        let linhas = validar_lote("7891234567895\n\n123\n", "ean13");
        assert_eq!(linhas.len(), 2);
        assert!(linhas[0].erro.is_none());
        assert!(linhas[1].erro.is_some());
        assert!(descrever_lote(&linhas).starts_with("✔ 1  7891234567895\n✖ 2  123"));
    }

    #[test]
    fn gera_svg_de_qr_e_barras() {
        let qr = svg("https://exemplo.com", "qr", ErrorCorrection::default()).unwrap();
        assert!(qr.starts_with("<svg") && qr.matches("<rect").count() > 50);
        let barras = svg("ABC-1", "code39", ErrorCorrection::default()).unwrap();
        assert!(barras.contains(">ABC-1</text>") || barras.contains("ABC-1"));
        assert_eq!(nome_arquivo("a/b c", 0), "001-a_b_c.svg");
    }

    #[test]
    fn itf_impar_e_recusado() {
        assert!(validar_lote("12345", "itf")[0].erro.is_some());
        assert!(validar_lote("123456", "itf")[0].erro.is_none());
    }

    #[test]
    fn mensagens_falam_do_formato_escolhido() {
        assert!(validar_lote("036000291452", "upca")[0].erro.is_none());
        assert!(validar_lote("03600029145", "upca")[0].erro.is_none());
        let dv = validar_lote("036000291453", "upca")[0]
            .erro
            .clone()
            .unwrap();
        assert!(dv.contains("UPC-A deveria ser 2"), "{dv}");
        let tamanho = validar_lote("0360002914520", "upca")[0]
            .erro
            .clone()
            .unwrap();
        assert!(tamanho.contains("UPC-A tem 12 dígitos (ou 11"), "{tamanho}");
        let c39 = validar_lote("ABC-é", "code39")[0].erro.clone().unwrap();
        assert!(c39.contains("\"é\""), "{c39}");
        assert!(validar_lote("7891234567895", "ean13")[0].erro.is_none());
    }
}
// #endregion
