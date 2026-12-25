#[allow(unused_imports)]
use super::*;

// #region Relatório
// Uma linha do relatório para um passo (e as das asserções e variáveis)
pub fn linhas_do_passo(r: &ResultadoPasso, repeticoes: u32) -> Vec<String> {
    let marca = if r.passou { "✔" } else { "✖" };
    let iter = if repeticoes > 1 {
        format!("[{}/{}] ", r.iteracao, repeticoes)
    } else {
        String::new()
    };
    let mut linhas = vec![match (&r.erro, r.status) {
        (Some(e), _) => format!("{marca} {iter}{} — {e}", r.passo),
        (None, Some(s)) => format!(
            "{marca} {iter}{}  {} {} → {s} em {}",
            r.passo,
            r.metodo,
            cortar(&r.url, 80),
            crate::modulos::http::exibicao::tempo(r.tempo_us.unwrap_or(0))
        ),
        (None, None) => format!("{marca} {iter}{}", r.passo),
    }];
    for a in &r.assercoes {
        linhas.push(format!(
            "    {} {} ({})",
            if a.passou { "✔" } else { "✖" },
            a.assercao,
            a.detalhe
        ));
    }
    for g in &r.gravacoes {
        linhas.push(format!(
            "    → {} = {} ({})",
            g.variavel,
            cortar(&g.valor, 60),
            g.onde
        ));
    }
    for aviso in &r.avisos {
        linhas.push(format!("    ⚠ {aviso}"));
    }
    linhas.into_iter().map(|l| sem_controles(&l)).collect()
}

// As linhas do "definir" de fora dos passos
pub fn linhas_das_definicoes(definicoes: &[Gravacao]) -> Vec<String> {
    definicoes
        .iter()
        .map(|g| {
            sem_controles(&format!(
                "→ {} = {} ({}, definir)",
                g.variavel,
                cortar(&g.valor, 60),
                g.onde
            ))
        })
        .collect()
}

// Marcas de direção (RLO e afins) e controles à mostra: no relatório não invertem a linha
pub fn sem_controles(texto: &str) -> String {
    texto
        .chars()
        .map(|c| {
            let invisivel = matches!(c, '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{061C}')
                || (c.is_control() && c != '\t');
            if invisivel {
                format!("<U+{:04X}>", c as u32)
            } else {
                c.to_string()
            }
        })
        .collect()
}

// O resumo de uma linha
pub fn resumo(r: &Relatorio) -> String {
    let segundos = r.duracao_ms as f64 / 1000.0;
    let base = format!(
        "{} de {} passos ok, {} de {} asserções ok, em {:.1} s",
        r.passos_executados - r.passos_com_falha,
        r.passos_executados,
        r.assercoes - r.assercoes_com_falha,
        r.assercoes,
        segundos
    )
    .replace('.', ",");
    let faltou = match r.passos_nao_executados {
        0 => String::new(),
        1 => " (1 passo não rodou)".into(),
        n => format!(" ({n} passos não rodaram)"),
    };
    if let Some(passo) = r.parado_em.as_deref().filter(|_| r.interrompido) {
        format!("■ Parado em {passo} (passo interrompido): {base}{faltou}.")
    } else if r.interrompido {
        format!("■ Parado: {base}{faltou}.")
    } else if r.parou_na_falha {
        format!("✖ Parou na falha: {base}{faltou}.")
    } else if r.passos_com_falha == 0 {
        format!("✔ {base}.")
    } else {
        format!("✖ {base}.")
    }
}
// #endregion
