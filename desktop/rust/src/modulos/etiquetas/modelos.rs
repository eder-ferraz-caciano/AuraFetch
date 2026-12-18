//! Tamanhos de etiqueta, conversões de medida e os modelos de exemplo das duas linguagens.

use super::elementos::Linguagem;

// #region Medidas
/// Os tamanhos comuns, em cm: (rótulo, largura, altura).
pub const TAMANHOS: [(&str, f64, f64); 5] = [
    ("10 × 5 cm", 10.0, 5.0),
    ("10 × 8 cm", 10.0, 8.0),
    ("10 × 15 cm", 10.0, 15.0),
    ("8 × 5 cm", 8.0, 5.0),
    ("5 × 2,5 cm", 5.0, 2.5),
];

/// Pontos por centímetro numa impressora de 203 dpi (8 dots/mm).
pub const DOTS_POR_CM: f64 = 80.0;

// Centímetros em dots
pub fn dots(cm: f64) -> i32 {
    (cm * DOTS_POR_CM).round() as i32
}
// #endregion

// #region Modelos
// O modelo de exemplo do tamanho dado
pub fn modelo(linguagem: Linguagem, largura_cm: f64, altura_cm: f64) -> String {
    let (w, h) = (dots(largura_cm), dots(altura_cm));
    let (preco_x, qr_x, sep_y, sep2_y, barras_y) = (
        (w as f64 * 0.71) as i32,
        (w as f64 * 0.79) as i32,
        (h as f64 * 0.13) as i32,
        (h as f64 * 0.47) as i32,
        (h as f64 * 0.48) as i32,
    );
    match linguagem {
        Linguagem::Zpl => [
            "^XA".to_string(),
            format!("^PW{w}"),
            format!("^LL{h}"),
            "^FO30,20^A0N,28,28^FDMINHA EMPRESA LTDA^FS".into(),
            format!("^FO30,{sep_y}^GB{},2,2^FS", w - 60),
            format!("^FO30,{}^A0N,50,50^FDNOME DO PRODUTO^FS", sep_y + 15),
            format!(
                "^FO30,{}^A0N,25,25^FDDescricao: Produto exemplo 500ml^FS",
                sep_y + 75
            ),
            format!("^FO30,{}^A0N,25,25^FDSKU: PRD-001234^FS", sep_y + 107),
            format!("^FO{preco_x},{}^A0N,55,55^FDR$ 29,90^FS", sep_y + 75),
            format!("^FO30,{sep2_y}^GB{},2,2^FS", w - 60),
            format!("^FO30,{barras_y}\n^BY2,3,80\n^BCN,80,Y,N,N\n^FD7891234567890^FS"),
            format!("^FO{qr_x},{barras_y}\n^BQN,2,4\n^FDQA,https://exemplo.com.br^FS"),
            "^XZ".into(),
        ]
        .join("\n"),
        Linguagem::Dpl => [
            "\u{2}L".to_string(),
            "D11".into(),
            format!("H{h:04}"),
            format!("c{}", (w as f64 / 203.0).ceil() as i32),
            "1A1000300020028MINHA EMPRESA LTDA".into(),
            format!("LO0030{sep_y:04}{:04}002", w - 60),
            format!("1A100030{:04}050NOME DO PRODUTO", sep_y + 15),
            format!(
                "1A100030{:04}025Descricao: Produto exemplo 500ml",
                sep_y + 75
            ),
            format!("1A100030{:04}025SKU: PRD-001234", sep_y + 107),
            format!("1A10{preco_x:04}{:04}055R$ 29,90", sep_y + 75),
            format!("LO0030{sep2_y:04}{:04}002", w - 60),
            format!("1B1020030{barras_y:04}0802007891234567890"),
            "E".into(),
        ]
        .join("\n"),
    }
}

// A referência rápida dos comandos
pub fn referencia(linguagem: Linguagem) -> &'static str {
    match linguagem {
        Linguagem::Zpl => {
            "^XA … ^XZ            início e fim\n^PW812 / ^LL406      largura / altura em dots (1 cm = 80)\n^FOx,y               posição (x direita, y baixo)\n^A0N,h,w^FDtexto^FS  texto\n^GBc,e,e^FS          linha (comprimento, espessura)\n^BYm,3,h ^BCN,h,Y,N,N^FDdados^FS   código 128\n^BQN,2,t^FDQA,dados^FS             QR Code"
        }
        Linguagem::Dpl => {
            "<STX>L … E                       início e fim\nD11 / Hhhhh / cN                 densidade, altura (dots), largura (pol)\n1A f r xxxx yyyy hhh texto       texto (fonte, rotação, x, y, altura)\nLO xxxx yyyy cccc eee            linha\n1B r tt xxxx yyyy hhh n dados    barras (rotação, tipo, x, y, altura, fina)"
        }
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::etiquetas::elementos::Tipo;
    use crate::modulos::etiquetas::{dpl, zpl};

    #[test]
    fn modelos_sao_lidos_sem_desconhecidos() {
        let z = zpl::ler(&modelo(Linguagem::Zpl, 10.0, 5.0));
        assert_eq!(z.len(), 11);
        assert!(z.iter().all(|e| e.tipo != Tipo::Desconhecido));
        let d = dpl::ler(&modelo(Linguagem::Dpl, 10.0, 5.0));
        assert!(d.iter().all(|e| e.tipo != Tipo::Desconhecido), "{d:?}");
        assert_eq!(dots(2.5), 200);
    }
}
// #endregion
