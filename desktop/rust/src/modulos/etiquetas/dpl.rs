//! DPL (Datamax): uma linha por comando. Texto `1A`, linha `LO`, barras `1B` e as
//! configurações (STX L, D, H, c, E); o resto fica como veio.

use regex::Regex;
use std::sync::LazyLock;

use super::elementos::{Elemento, Tipo};

// #region Expressões
static TEXTO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^1A(\d)(\d)(\d{4})(\d{4})(\d{3})(.+)$").expect("regex"));
static LINHA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^LO(\d{4})(\d{4})(\d{4})(\d{2,4})$").expect("regex"));
static BARRAS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^1B(\d)(\d{2})(\d{4})(\d{4})(\d{3})(\d)(.+)$").expect("regex"));
static CONFIG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^([DHc])(\d+)$").expect("regex"));
/// O STX (início de etiqueta), que o editor mostra como `<STX>`.
pub const STX: char = '\u{2}';
// #endregion

// #region Leitura
// Lê o código DPL, uma linha por elemento
pub fn ler(codigo: &str) -> Vec<Elemento> {
    codigo
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(linha)
        .collect()
}

// Uma linha do DPL
fn linha(texto: &str) -> Elemento {
    let n = |c: &regex::Captures, i: usize| c[i].parse::<i32>().unwrap_or(0);
    let config = |chave: &str, valor: &str| {
        let mut e = Elemento::novo(Tipo::Config, texto);
        e.chave = chave.into();
        e.valor = valor.into();
        e
    };
    if texto.trim_start_matches(STX).eq_ignore_ascii_case("L") && texto.starts_with(STX) {
        return config("STX", "L");
    }
    if texto == "E" {
        return config("ETX", "E");
    }
    if let Some(c) = CONFIG.captures(texto) {
        return config(&c[1], &c[2]);
    }
    let mut e = Elemento::novo(Tipo::Desconhecido, texto);
    if let Some(c) = TEXTO.captures(texto) {
        e.tipo = Tipo::Texto;
        (e.fonte, e.rotacao, e.x, e.y, e.altura) =
            (n(&c, 1), n(&c, 2), n(&c, 3), n(&c, 4), n(&c, 5));
        e.dado = c[6].to_string();
    } else if let Some(c) = LINHA.captures(texto) {
        e.tipo = Tipo::Linha;
        (e.x, e.y, e.largura, e.altura) = (n(&c, 1), n(&c, 2), n(&c, 3), n(&c, 4));
        // Guarda quantos dígitos a espessura tinha (2 a 4), para montar igual
        e.valor = c[4].len().to_string();
    } else if let Some(c) = BARRAS.captures(texto) {
        e.tipo = Tipo::Barras;
        (e.rotacao, e.x, e.y, e.altura, e.modulo) =
            (n(&c, 1), n(&c, 3), n(&c, 4), n(&c, 5), n(&c, 6));
        e.tipo_barras = c[2].to_string();
        e.dado = c[7].to_string();
    }
    e
}
// #endregion

// #region Montagem
// O código de um elemento
pub fn montar_elemento(e: &Elemento) -> String {
    match e.tipo {
        Tipo::Texto => format!(
            "1A{}{}{:04}{:04}{:03}{}",
            e.fonte,
            e.rotacao,
            e.x,
            e.y,
            e.altura,
            sem_controle(&e.dado)
        ),
        Tipo::Linha => format!(
            "LO{:04}{:04}{:04}{:0digitos$}",
            e.x,
            e.y,
            e.largura,
            e.altura,
            digitos = e.valor.parse().unwrap_or(3)
        ),
        Tipo::Barras => format!(
            "1B{}{}{:04}{:04}{:03}{}{}",
            e.rotacao,
            e.tipo_barras,
            e.x,
            e.y,
            e.altura,
            e.modulo,
            sem_controle(&e.dado)
        ),
        Tipo::Config if e.chave == "STX" => format!("{STX}L"),
        Tipo::Config if e.chave == "ETX" => "E".into(),
        Tipo::Config => format!("{}{}", e.chave, e.valor),
        Tipo::Qr | Tipo::Desconhecido => e.bruto.clone(),
    }
}

// O dado sem CR, LF nem outros controles: no DPL cada linha é um comando, e um <STX> ou "E"
// numa linha nova virariam outra etiqueta
fn sem_controle(dado: &str) -> String {
    dado.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

// O código inteiro, na ordem da lista
pub fn montar(lista: &[Elemento]) -> String {
    lista
        .iter()
        .map(montar_elemento)
        .collect::<Vec<_>>()
        .join("\n")
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_e_monta() {
        let codigo = "\u{2}L\nD11\nH0406\nc4\n1A1000300020028EMPRESA\nLO0030005507520002\n1B1020030020508007891234567890\nE";
        let l = ler(codigo);
        let tipos: Vec<Tipo> = l.iter().map(|e| e.tipo).collect();
        assert_eq!(
            tipos,
            [
                Tipo::Config,
                Tipo::Config,
                Tipo::Config,
                Tipo::Config,
                Tipo::Texto,
                Tipo::Linha,
                Tipo::Barras,
                Tipo::Config
            ]
        );
        assert_eq!(
            (l[4].x, l[4].y, l[4].altura, l[4].dado.as_str()),
            (30, 20, 28, "EMPRESA")
        );
        assert_eq!(
            (l[6].x, l[6].y, l[6].altura, l[6].modulo, l[6].dado.as_str()),
            (30, 205, 80, 0, "7891234567890")
        );
        assert_eq!(montar(&l), codigo);
    }

    #[test]
    fn dado_nao_injeta_comandos() {
        let mut e = Elemento::novo(Tipo::Texto, "");
        e.dado = "Ação\r\nE\u{2}L".into();
        let codigo = montar_elemento(&e);
        assert!(!codigo.contains(['\r', '\n', '\u{2}']), "{codigo:?}");
        assert!(codigo.ends_with("Ação  E L"), "{codigo:?}");
    }
}
// #endregion
