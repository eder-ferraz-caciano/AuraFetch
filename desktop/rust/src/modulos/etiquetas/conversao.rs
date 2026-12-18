//! Trocar a linguagem da etiqueta: os campos (texto, linha, barras) passam de ZPL para DPL e
//! de volta, na mesma posição; as configurações vêm do modelo da outra linguagem. O que não
//! tem equivalente fica de fora, com aviso.

use super::elementos::{Elemento, Linguagem, Tipo};
use super::{dpl, modelos, zpl};

// #region Detecção
// A linguagem que o código parece ser, pelos comandos típicos (None: vazio ou sem pista)
pub fn parece(codigo: &str) -> Option<Linguagem> {
    let texto = codigo.trim_start();
    if texto.is_empty() {
        return None;
    }
    if texto.contains("^XA") || texto.contains("^FO") {
        return Some(Linguagem::Zpl);
    }
    let dpl = dpl::ler(texto)
        .iter()
        .filter(|e| e.tipo != Tipo::Desconhecido)
        .count();
    (texto.starts_with(dpl::STX) || dpl > 0).then_some(Linguagem::Dpl)
}
// #endregion

// #region Conversão
/// O código na outra linguagem e os avisos do que não deu para levar.
pub struct Convertido {
    pub codigo: String,
    pub avisos: Vec<String>,
}

// Converte os elementos lidos numa linguagem para o código da outra
pub fn converter(
    lista: &[Elemento],
    para: Linguagem,
    largura_cm: f64,
    altura_cm: f64,
) -> Convertido {
    let mut avisos = Vec::new();
    let (mut qr, mut outros) = (0, 0);
    let mut campos = Vec::new();
    for e in lista {
        match (e.tipo, para) {
            (Tipo::Texto | Tipo::Linha | Tipo::Barras, _) => campos.push(campo(e, para)),
            (Tipo::Qr, Linguagem::Zpl) => campos.push(e.clone()),
            (Tipo::Qr, Linguagem::Dpl) => qr += 1,
            (Tipo::Config, _) => {}
            (Tipo::Desconhecido, _) => outros += 1,
        }
    }
    if qr > 0 {
        avisos.push(format!(
            "{qr} QR Code {} de fora (o editor não monta QR em DPL)",
            if qr == 1 { "ficou" } else { "ficaram" }
        ));
    }
    if outros > 0 {
        avisos.push(format!(
            "{} sem equivalente {} de fora",
            crate::compartilhado::texto::plural(outros, "comando", "comandos"),
            if outros == 1 { "ficou" } else { "ficaram" }
        ));
    }
    // As configurações (tamanho, início e fim) vêm do modelo da outra linguagem
    let modelo = modelos::modelo(para, largura_cm, altura_cm);
    let codigo = match para {
        Linguagem::Zpl => {
            let mut todos: Vec<Elemento> = zpl::ler(&modelo)
                .into_iter()
                .filter(|e| e.tipo == Tipo::Config)
                .collect();
            todos.extend(campos);
            zpl::montar(&todos)
        }
        Linguagem::Dpl => {
            let config: Vec<Elemento> = dpl::ler(&modelo)
                .into_iter()
                .filter(|e| e.tipo == Tipo::Config)
                .collect();
            let (fim, inicio): (Vec<_>, Vec<_>) =
                config.into_iter().partition(|e| e.chave == "ETX");
            let todos: Vec<Elemento> = inicio.into_iter().chain(campos).chain(fim).collect();
            dpl::montar(&todos)
        }
    };
    Convertido { codigo, avisos }
}

// Um campo na outra linguagem: posição e dado iguais, o resto no padrão dela
fn campo(e: &Elemento, para: Linguagem) -> Elemento {
    let mut novo = e.clone();
    match (e.tipo, para) {
        (Tipo::Texto, Linguagem::Dpl) => {
            (novo.fonte, novo.rotacao) = (1, 0);
        }
        (Tipo::Texto, Linguagem::Zpl) => novo.largura = e.altura,
        (Tipo::Linha, Linguagem::Dpl) => novo.valor = "3".into(),
        (Tipo::Barras, Linguagem::Dpl) => {
            // Rotação e tipo do modelo DPL (1, 02); o DPL guarda o módulo em 1 dígito
            (novo.rotacao, novo.tipo_barras) = (1, "02".into());
            novo.modulo = e.modulo.clamp(0, 9);
        }
        (Tipo::Barras, Linguagem::Zpl) => novo.modulo = e.modulo.max(2),
        _ => {}
    }
    novo
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn zpl_vai_e_volta() {
        let zpl_modelo = modelos::modelo(Linguagem::Zpl, 10.0, 5.0);
        let ida = converter(&zpl::ler(&zpl_modelo), Linguagem::Dpl, 10.0, 5.0);
        assert_eq!(parece(&ida.codigo), Some(Linguagem::Dpl));
        assert_eq!(
            ida.avisos,
            ["1 QR Code ficou de fora (o editor não monta QR em DPL)"]
        );
        let lidos = dpl::ler(&ida.codigo);
        assert!(
            lidos.iter().all(|e| e.tipo != Tipo::Desconhecido),
            "{}",
            ida.codigo
        );
        assert!(
            lidos
                .iter()
                .any(|e| e.tipo == Tipo::Texto && e.dado == "NOME DO PRODUTO")
        );
        assert!(
            lidos
                .iter()
                .any(|e| e.tipo == Tipo::Barras && e.dado == "7891234567890")
        );
        assert_eq!(lidos.last().map(|e| e.chave.as_str()), Some("ETX"));
        let volta = converter(&lidos, Linguagem::Zpl, 10.0, 5.0);
        assert!(volta.avisos.is_empty());
        assert_eq!(parece(&volta.codigo), Some(Linguagem::Zpl));
        let de_novo = zpl::ler(&volta.codigo);
        assert!(
            de_novo.iter().all(|e| e.tipo != Tipo::Desconhecido),
            "{}",
            volta.codigo
        );
        assert!(
            de_novo
                .iter()
                .any(|e| e.tipo == Tipo::Texto && e.dado == "NOME DO PRODUTO" && e.x == 30)
        );
    }

    #[test]
    fn reconhece_a_linguagem() {
        assert_eq!(parece(""), None);
        assert_eq!(parece("^XA^FO1,1^FDx^FS^XZ"), Some(Linguagem::Zpl));
        assert_eq!(
            parece(&modelos::modelo(Linguagem::Dpl, 10.0, 5.0)),
            Some(Linguagem::Dpl)
        );
        assert_eq!(parece("qualquer coisa"), None);
    }
}
// #endregion
