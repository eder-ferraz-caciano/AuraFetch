//! ZPL (Zebra): ler `^XA ... ^XZ` em elementos (`^PW`/`^LL` e os blocos `^FO ... ^FS`) e montar
//! o código de volta.

use regex::Regex;
use std::sync::LazyLock;

use super::elementos::{Elemento, Tipo};

// #region Expressões
static CONFIG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\^(CI|PW|LL)(\d+)").expect("regex"));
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
    let dado = if bloco.contains("^FH") {
        desfazer_hex(&dado)
    } else {
        dado
    };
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
    } else if bloco.contains("^FD") {
        // Sem ^A vale a fonte padrão da impressora: altura 0 (o montar não põe o ^A)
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

// #region Escape do texto
// O ^FD do texto do usuário: com ^, ~ ou _ vira ^FH^FD com _XX (senão um ^ no texto viraria comando)
fn campo_dado(dado: &str) -> String {
    if !dado.contains(['^', '~', '_']) {
        return format!("^FD{dado}");
    }
    let mut saida = String::from("^FH^FD");
    for ch in dado.chars() {
        match ch {
            '^' => saida.push_str("_5E"),
            '~' => saida.push_str("_7E"),
            '_' => saida.push_str("_5F"),
            _ => saida.push(ch),
        }
    }
    saida
}

// Desfaz os _XX de um campo com ^FH
fn desfazer_hex(dado: &str) -> String {
    let mut bytes = Vec::new();
    let mut resto = dado.as_bytes();
    while let Some((&b, depois)) = resto.split_first() {
        if b == b'_' && depois.len() >= 2 {
            if let Ok(v) = u8::from_str_radix(std::str::from_utf8(&depois[..2]).unwrap_or("zz"), 16)
            {
                bytes.push(v);
                resto = &depois[2..];
                continue;
            }
        }
        bytes.push(b);
        resto = depois;
    }
    String::from_utf8_lossy(&bytes).into_owned()
}
// #endregion

// #region Montagem
// O código de um elemento
pub fn montar_elemento(e: &Elemento) -> String {
    match e.tipo {
        Tipo::Texto => {
            let fonte = if e.altura > 0 {
                format!("^A0N,{},{}", e.altura, e.largura)
            } else {
                String::new()
            };
            format!("^FO{},{}{fonte}{}^FS", e.x, e.y, campo_dado(&e.dado))
        }
        Tipo::Linha => format!(
            "^FO{},{}^GB{},{},{}^FS",
            e.x, e.y, e.largura, e.altura, e.altura
        ),
        Tipo::Barras => format!(
            "^FO{},{}\n^BY{},3,{}\n^BCN,{},Y,N,N\n{}^FS",
            e.x,
            e.y,
            e.modulo.max(1),
            e.altura,
            e.altura,
            campo_dado(&e.dado)
        ),
        Tipo::Qr => format!(
            "^FO{},{}\n^BQN,2,{}\n{}^FS",
            e.x,
            e.y,
            e.modulo.max(1),
            campo_dado(&format!("QA,{}", e.dado))
        ),
        Tipo::Config => format!("^{}{}", e.chave, e.valor),
        Tipo::Desconhecido => e.bruto.clone(),
    }
}

// O código inteiro: ^CI28 (UTF-8, para acentos), configurações, depois os campos
pub fn montar(lista: &[Elemento]) -> String {
    let (config, campos): (Vec<&Elemento>, Vec<&Elemento>) =
        lista.iter().partition(|e| e.tipo == Tipo::Config);
    let tem_ci = config.iter().any(|e| e.chave == "CI");
    let linhas: Vec<String> = (!tem_ci)
        .then(|| "^CI28".to_string())
        .into_iter()
        .chain(config.into_iter().chain(campos).map(montar_elemento))
        .collect();
    format!("^XA\n{}\n^XZ", linhas.join("\n"))
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    const CODIGO: &str = "^XA\n^CI28\n^PW812\n^LL406\n^FO30,20^A0N,28,28^FDEMPRESA^FS\n^FO30,50^GB752,2,2^FS\n^FO30,200\n^BY2,3,80\n^BCN,80,Y,N,N\n^FD789^FS\n^FO600,200\n^BQN,2,4\n^FDQA,https://x.y^FS\n^XZ";

    #[test]
    fn le_os_tipos() {
        let l = ler(CODIGO);
        let tipos: Vec<Tipo> = l.iter().map(|e| e.tipo).collect();
        assert_eq!(
            tipos,
            [
                Tipo::Config,
                Tipo::Config,
                Tipo::Config,
                Tipo::Texto,
                Tipo::Linha,
                Tipo::Barras,
                Tipo::Qr
            ]
        );
        assert_eq!(
            (l[3].x, l[3].y, l[3].altura, l[3].dado.as_str()),
            (30, 20, 28, "EMPRESA")
        );
        assert_eq!((l[4].largura, l[4].altura), (752, 2));
        assert_eq!(
            (l[5].modulo, l[5].altura, l[5].dado.as_str()),
            (2, 80, "789")
        );
        assert_eq!((l[6].modulo, l[6].dado.as_str()), (4, "https://x.y"));
    }

    #[test]
    fn monta_igual_ao_original() {
        assert_eq!(montar(&ler(CODIGO)), CODIGO);
        assert_eq!(ler("lixo")[0].tipo, Tipo::Desconhecido);
    }

    #[test]
    fn escapa_o_texto_e_poe_utf8() {
        let mut e = Elemento::novo(Tipo::Texto, "");
        e.dado = "a^XZ~b_c ção".into();
        let codigo = montar(&[e]);
        assert!(codigo.starts_with("^XA\n^CI28\n"), "{codigo}");
        assert!(codigo.contains("^FH^FDa_5EXZ_7Eb_5Fc ção^FS"), "{codigo}");
        assert_eq!(ler(&codigo).last().unwrap().dado, "a^XZ~b_c ção");
    }

    #[test]
    fn qr_e_barras_nao_injetam_comandos() {
        for tipo in [Tipo::Qr, Tipo::Barras, Tipo::Texto] {
            let mut e = Elemento::novo(tipo, "");
            e.dado = "AB^XZ~ç".into();
            e.modulo = 2;
            let codigo = montar(&[e]);
            assert_eq!(codigo.matches("^XZ").count(), 1, "{codigo}");
            assert!(!codigo.contains("~ç"), "{codigo}");
            assert_eq!(ler(&codigo).last().unwrap().dado, "AB^XZ~ç", "{codigo}");
        }
    }
}
// #endregion
