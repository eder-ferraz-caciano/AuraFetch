//! Testar expressões regulares: as ocorrências com posição e grupos, e a substituição.
//! Usa o crate `regex` (tempo linear: um padrão ruim não trava o app; sem lookaround nem
//! referência para trás, diferente do JavaScript).

use regex::RegexBuilder;

// #region Tipos
/// As opções que viram flags.
#[derive(Debug, Clone, Copy, Default)]
pub struct Opcoes {
    pub global: bool,
    pub ignorar_caixa: bool,
    pub multilinha: bool,
    pub ponto_pega_quebra: bool,
}

/// Quantas ocorrências a lista mostra.
const MAXIMO: usize = 1_000;
// #endregion

// #region Teste
// As ocorrências do padrão no texto, uma por linha, com a posição (em caracteres) e os grupos
pub fn testar(padrao: &str, texto: &str, opcoes: Opcoes) -> Result<(usize, String), String> {
    if padrao.is_empty() {
        return Ok((0, String::new()));
    }
    let regex = montar(padrao, opcoes)?;
    let mut linhas = String::new();
    let mut total = 0;
    let limite = if opcoes.global { MAXIMO } else { 1 };
    for captura in regex.captures_iter(texto).take(limite) {
        total += 1;
        let inteira = captura.get(0).map_or(("", 0), |m| {
            (m.as_str(), texto[..m.start()].chars().count())
        });
        linhas.push_str(&format!(
            "#{total}  posição {}  «{}»\n",
            inteira.1, inteira.0
        ));
        for (i, grupo) in captura.iter().enumerate().skip(1) {
            let nome = regex
                .capture_names()
                .nth(i)
                .flatten()
                .map_or(format!("{i}"), str::to_string);
            linhas.push_str(&format!(
                "      grupo {nome}: {}\n",
                grupo.map_or("(vazio)".to_string(), |g| format!("«{}»", g.as_str()))
            ));
        }
    }
    if total == MAXIMO {
        linhas.push_str(&format!("… parou em {MAXIMO} ocorrências\n"));
    }
    Ok((total, linhas))
}

// O texto com as ocorrências trocadas ($1, ${nome} valem)
pub fn substituir(
    padrao: &str,
    texto: &str,
    troca: &str,
    opcoes: Opcoes,
) -> Result<String, String> {
    let regex = montar(padrao, opcoes)?;
    Ok(if opcoes.global {
        regex.replace_all(texto, troca)
    } else {
        regex.replace(texto, troca)
    }
    .into_owned())
}
// #endregion

// #region Auxiliares
// Compila o padrão com as flags e um teto de memória
fn montar(padrao: &str, opcoes: Opcoes) -> Result<regex::Regex, String> {
    RegexBuilder::new(padrao)
        .case_insensitive(opcoes.ignorar_caixa)
        .multi_line(opcoes.multilinha)
        .dot_matches_new_line(opcoes.ponto_pega_quebra)
        .size_limit(10 * 1024 * 1024)
        .build()
        .map_err(|e| erro_regex(&e))
}
// #endregion

// #region Erros
// O erro do compilador de regex em português, com o trecho problemático
fn erro_regex(erro: &regex::Error) -> String {
    let texto = erro.to_string();
    const MOTIVOS: &[(&str, &str)] = &[
        ("unclosed group", "parêntese aberto sem fechar"),
        ("unopened group", "parêntese fechado sem abrir"),
        ("unclosed character class", "colchete aberto sem fechar"),
        (
            "repetition operator missing expression",
            "quantificador (*, +, ?, {}) sem nada antes",
        ),
        (
            "look-around",
            "lookahead/lookbehind ((?=, (?!, (?<=) não é suportado",
        ),
        (
            "backreferences are not supported",
            "retrovisor (\\1) não é suportado",
        ),
        ("unrecognized escape", "escape desconhecido"),
        (
            "invalid character class range",
            "faixa invertida dentro do colchete",
        ),
        (
            "repetition quantifier expects a valid decimal",
            "número inválido no {}",
        ),
        ("exceeds size limit", "o padrão ficou grande demais"),
        (
            "duplicate capture group name",
            "dois grupos com o mesmo nome (?<nome>): cada nome só pode aparecer uma vez",
        ),
        (
            "invalid repetition count range",
            "no {mín,máx} o mínimo é maior que o máximo",
        ),
    ];
    let motivo = MOTIVOS
        .iter()
        .find(|(ingles, _)| texto.contains(ingles))
        .map_or("sintaxe inválida", |(_, pt)| pt);
    // O desenho com ^ apontando o lugar (2ª e 3ª linhas do erro) ajuda: mantém
    let desenho: Vec<&str> = texto.lines().skip(1).take(2).collect();
    if desenho.len() == 2 {
        // Cada caractere invisível ou de controle vira um "·" (um por um, para o ^ continuar
        // embaixo do lugar certo); um padrão longo demais fica só com o motivo
        let visivel: String = desenho[0]
            .chars()
            .map(|c| {
                if c.is_control() || crate::compartilhado::texto::invisivel(c) {
                    '·'
                } else {
                    c
                }
            })
            .collect();
        // Padrão com quebra de linha: o regex desenha com ~~~ e "1:", que não ajuda aqui
        if visivel.chars().count() > 120 || desenho[0].starts_with('~') {
            return format!("Padrão inválido: {motivo}.");
        }
        format!("Padrão inválido: {motivo}.\n{visivel}\n{}", desenho[1])
    } else {
        format!("Padrão inválido: {motivo}.")
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    const GLOBAL: Opcoes = Opcoes {
        global: true,
        ignorar_caixa: false,
        multilinha: false,
        ponto_pega_quebra: false,
    };

    #[test]
    fn acha_com_grupos_e_posicao_em_caracteres() {
        let (total, texto) =
            testar(r"(?P<ano>\d{4})-(\d\d)", "é 2026-12 e 2027-01", GLOBAL).unwrap();
        assert_eq!(total, 2);
        assert!(
            texto.starts_with(
                "#1  posição 2  «2026-12»\n      grupo ano: «2026»\n      grupo 2: «12»\n"
            ),
            "{texto}"
        );
    }

    #[test]
    fn substitui_e_recusa_padrao_ruim() {
        assert_eq!(
            substituir(r"(\w+)@", "a@ b@", "$1#", GLOBAL).unwrap(),
            "a# b#"
        );
        assert_eq!(
            substituir("a", "aaa", "b", Opcoes::default()).unwrap(),
            "baa"
        );
        assert!(testar("(", "x", GLOBAL).is_err());
        assert!(testar(r"(?=x)", "x", GLOBAL).is_err());
    }
}
// #endregion
