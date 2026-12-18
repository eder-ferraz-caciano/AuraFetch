//! ZPL (Zebra): ler `^XA ... ^XZ` em elementos (`^PW`/`^LL` e os blocos `^FO ... ^FS`) e montar
//! o código de volta.

use regex::Regex;
use std::sync::LazyLock;

use super::elementos::{Elemento, Tipo};

// #region Expressões
static CONFIG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\^(PW|LL)(\d+)").expect("regex"));
static CAMPO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)\^FO.*?\^FS").expect("regex"));
static POSICAO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\^FO(\d+),(\d+)").expect("regex"));
static DADO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)\^FD(.*?)\^FS").expect("regex"));
static QR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\^BQN,\d+,(\d+)").expect("regex"));
static BY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\^BY(\d+),[\d.]+,(\d+)").expect("regex"));
static BC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\^BCN,(\d+)").expect("regex"));
static GB: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\^GB(\d+),(\d+),(\d+)").expect("regex"));
static FONTE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\^A0[NRIB],(\d+),(\d+)").expect("regex"));
// #endregion

// #region Leitura
// Lê o código ZPL em elementos (sem ^XA/^XZ: um elemento desconhecido com tudo)
pub fn ler(codigo: &str) -> Vec<Elemento> {
    let (Some(inicio), Some(fim)) = (codigo.find("^XA"), codigo.rfind("^XZ")) else {
        return if codigo.trim().is_empty() {
            Vec::new()
        } else {
            vec![Elemento::novo(Tipo::Desconhecido, codigo.trim())]
        };
    };
    let corpo = codigo.get(inicio + 3..fim).unwrap_or_default();
    let mut lista: Vec<Elemento> = CONFIG
        .captures_iter(corpo)
        .map(|c| {
            let mut e = Elemento::novo(Tipo::Config, &c[0]);
            e.chave = c[1].to_string();
            e.valor = c[2].to_string();
            e
        })
        .collect();
    lista.extend(CAMPO.find_iter(corpo).map(|m| campo(m.as_str())));
    lista
}

// Um bloco ^FO ... ^FS
fn campo(bloco: &str) -> Elemento {
    let numero = |c: &regex::Captures, i: usize| c[i].parse::<i32>().unwrap_or(0);
    let mut e = Elemento::novo(Tipo::Desconhecido, bloco);
    if let Some(c) = POSICAO.captures(bloco) {
        e.x = numero(&c, 1);
        e.y = numero(&c, 2);
    }
    let dado = DADO
        .captures(bloco)
        .map(|c| c[1].to_string())
        .unwrap_or_default();
    if let Some(c) = QR.captures(bloco) {
        e.tipo = Tipo::Qr;
        e.modulo = numero(&c, 1);
        e.dado = dado
            .split_once(',')
            .map_or(dado.clone(), |(_, d)| d.to_string());
    } else if bloco.contains("^BC") || (bloco.contains("^BY") && bloco.contains("^B")) {
        e.tipo = Tipo::Barras;
        if let Some(c) = BY.captures(bloco) {
            e.modulo = numero(&c, 1);
            e.altura = numero(&c, 2);
        }
        if let Some(c) = BC.captures(bloco) {
            e.altura = numero(&c, 1);
        }
        e.dado = dado;
    } else if let Some(c) = GB.captures(bloco) {
        e.tipo = Tipo::Linha;
        e.largura = numero(&c, 1);
        e.altura = numero(&c, 2);
    } else if bloco.contains("^A") && bloco.contains("^FD") {
        e.tipo = Tipo::Texto;
        if let Some(c) = FONTE.captures(bloco) {
            e.altura = numero(&c, 1);
            e.largura = numero(&c, 2);
        }
        e.dado = dado;
    }
    e
}
// #endregion

// #region Montagem
// O código de um elemento
pub fn montar_elemento(e: &Elemento) -> String {
    match e.tipo {
        Tipo::Texto => format!(
            "^FO{},{}^A0N,{},{}^FD{}^FS",
            e.x, e.y, e.altura, e.largura, e.dado
        ),
        Tipo::Linha => format!(
            "^FO{},{}^GB{},{},{}^FS",
            e.x, e.y, e.largura, e.altura, e.altura
        ),
        Tipo::Barras => format!(
            "^FO{},{}\n^BY{},3,{}\n^BCN,{},Y,N,N\n^FD{}^FS",
            e.x,
            e.y,
            e.modulo.max(1),
            e.altura,
            e.altura,
            e.dado
        ),
        Tipo::Qr => format!(
            "^FO{},{}\n^BQN,2,{}\n^FDQA,{}^FS",
            e.x,
            e.y,
            e.modulo.max(1),
            e.dado
        ),
        Tipo::Config => format!("^{}{}", e.chave, e.valor),
        Tipo::Desconhecido => e.bruto.clone(),
    }
}

// O código inteiro: configurações primeiro, depois os campos
pub fn montar(lista: &[Elemento]) -> String {
    let (config, campos): (Vec<&Elemento>, Vec<&Elemento>) =
        lista.iter().partition(|e| e.tipo == Tipo::Config);
    let linhas: Vec<String> = config
        .into_iter()
        .chain(campos)
        .map(montar_elemento)
        .collect();
    format!("^XA\n{}\n^XZ", linhas.join("\n"))
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    const CODIGO: &str = "^XA\n^PW812\n^LL406\n^FO30,20^A0N,28,28^FDEMPRESA^FS\n^FO30,50^GB752,2,2^FS\n^FO30,200\n^BY2,3,80\n^BCN,80,Y,N,N\n^FD789^FS\n^FO600,200\n^BQN,2,4\n^FDQA,https://x.y^FS\n^XZ";

    #[test]
    fn le_os_tipos() {
        let l = ler(CODIGO);
        let tipos: Vec<Tipo> = l.iter().map(|e| e.tipo).collect();
        assert_eq!(
            tipos,
            [
                Tipo::Config,
                Tipo::Config,
                Tipo::Texto,
                Tipo::Linha,
                Tipo::Barras,
                Tipo::Qr
            ]
        );
        assert_eq!(
            (l[2].x, l[2].y, l[2].altura, l[2].dado.as_str()),
            (30, 20, 28, "EMPRESA")
        );
        assert_eq!((l[3].largura, l[3].altura), (752, 2));
        assert_eq!(
            (l[4].modulo, l[4].altura, l[4].dado.as_str()),
            (2, 80, "789")
        );
        assert_eq!((l[5].modulo, l[5].dado.as_str()), (4, "https://x.y"));
    }

    #[test]
    fn monta_igual_ao_original() {
        assert_eq!(montar(&ler(CODIGO)), CODIGO);
        assert_eq!(ler("lixo")[0].tipo, Tipo::Desconhecido);
    }
}
// #endregion
