//! O dicionário de dados em Excel (.xlsx): uma aba "Dicionário" com tabela, campo, tipo, nulo,
//! PK/FK, referência e comentário, e uma aba "Tabelas" com o resumo de cada tabela.

use rust_xlsxwriter::{Color, Format, FormatBorder, Workbook, XlsxError};

use crate::modulos::banco::modelo::Diagrama;

// #region Dicionário
// O .xlsx em memória (as FKs inferidas entram marcadas como inferidas)
pub fn dicionario(diagrama: &Diagrama) -> Result<Vec<u8>, String> {
    gerar(diagrama).map_err(|e| format!("não foi possível gerar a planilha: {e}"))
}

// Monta as duas abas
fn gerar(diagrama: &Diagrama) -> Result<Vec<u8>, XlsxError> {
    let ligacoes = diagrama.todas_ligacoes();
    let mut livro = Workbook::new();
    let cabecalho = Format::new()
        .set_bold()
        .set_font_color(Color::White)
        .set_background_color(Color::RGB(0x1E293B))
        .set_border(FormatBorder::Thin);
    let celula = Format::new()
        .set_border(FormatBorder::Thin)
        .set_border_color(Color::RGB(0xCBD5E1));
    let chave = celula
        .clone()
        .set_bold()
        .set_font_color(Color::RGB(0xB45309));
    let inferida = celula
        .clone()
        .set_italic()
        .set_font_color(Color::RGB(0x7E22CE));

    let aba = livro.add_worksheet();
    aba.set_name("Dicionário")?;
    let titulos = [
        "Schema",
        "Tabela",
        "Campo",
        "Tipo",
        "Nulo",
        "PK",
        "FK",
        "Referência",
        "Padrão",
        "Comentário",
    ];
    for (i, t) in titulos.iter().enumerate() {
        aba.write_string_with_format(0, i as u16, *t, &cabecalho)?;
    }
    let mut linha: u32 = 1;
    for t in diagrama.tabelas.iter().filter(|t| !t.view) {
        let id = t.id();
        for c in &t.colunas {
            let fk = ligacoes
                .iter()
                .find(|l| l.de == id && l.de_colunas.contains(&c.nome));
            let referencia = fk
                .map(|l| {
                    let alvo = format!("{}({})", l.para, l.para_colunas.join(", "));
                    if l.inferida {
                        format!("{alvo} — inferida pelo nome")
                    } else {
                        alvo
                    }
                })
                .unwrap_or_default();
            let valores = [
                t.schema.as_str(),
                t.nome.as_str(),
                c.nome.as_str(),
                c.tipo.as_str(),
                if c.nulo { "Sim" } else { "Não" },
                if c.pk { "PK" } else { "" },
                match fk {
                    Some(l) if l.inferida => "FK?",
                    Some(_) => "FK",
                    None => "",
                },
                referencia.as_str(),
                c.padrao.as_str(),
                c.comentario.as_str(),
            ];
            for (i, v) in valores.iter().enumerate() {
                let formato = if c.pk && i == 2 {
                    &chave
                } else if fk.is_some_and(|l| l.inferida) && (i == 6 || i == 7) {
                    &inferida
                } else {
                    &celula
                };
                aba.write_string_with_format(linha, i as u16, *v, formato)?;
            }
            linha += 1;
        }
    }
    for (i, largura) in [12.0, 24.0, 24.0, 22.0, 6.0, 5.0, 5.0, 34.0, 22.0, 50.0]
        .iter()
        .enumerate()
    {
        aba.set_column_width(i as u16, *largura)?;
    }
    aba.set_freeze_panes(1, 0)?;
    aba.autofilter(
        0,
        0,
        linha.saturating_sub(1).max(1),
        titulos.len() as u16 - 1,
    )?;

    let resumo = livro.add_worksheet();
    resumo.set_name("Tabelas")?;
    for (i, t) in [
        "Schema",
        "Tabela",
        "Tipo",
        "Campos",
        "Referencia",
        "É referenciada por",
        "Comentário",
    ]
    .iter()
    .enumerate()
    {
        resumo.write_string_with_format(0, i as u16, *t, &cabecalho)?;
    }
    for (n, t) in diagrama.tabelas.iter().enumerate() {
        let id = t.id();
        let saidas: Vec<String> = ligacoes
            .iter()
            .filter(|l| l.de == id)
            .map(|l| l.para.clone())
            .collect();
        let entradas: Vec<String> = ligacoes
            .iter()
            .filter(|l| l.para == id)
            .map(|l| l.de.clone())
            .collect();
        let linha = n as u32 + 1;
        resumo.write_string_with_format(linha, 0, &t.schema, &celula)?;
        resumo.write_string_with_format(linha, 1, &t.nome, &celula)?;
        resumo.write_string_with_format(
            linha,
            2,
            if t.view { "View" } else { "Tabela" },
            &celula,
        )?;
        resumo.write_number_with_format(linha, 3, t.colunas.len() as f64, &celula)?;
        resumo.write_string_with_format(linha, 4, saidas.join(", "), &celula)?;
        resumo.write_string_with_format(linha, 5, entradas.join(", "), &celula)?;
        resumo.write_string_with_format(linha, 6, &t.comentario, &celula)?;
    }
    for (i, largura) in [12.0, 26.0, 8.0, 8.0, 40.0, 40.0, 50.0].iter().enumerate() {
        resumo.set_column_width(i as u16, *largura)?;
    }
    resumo.set_freeze_panes(1, 0)?;
    livro.save_to_buffer()
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::banco::importar::importar;

    #[test]
    fn gera_xlsx() {
        let d = importar(
            "CREATE TABLE a (id int primary key); CREATE TABLE b (id int, a_id int);",
            "x",
        )
        .unwrap()
        .diagrama;
        let xlsx = dicionario(&d).unwrap();
        assert!(xlsx.starts_with(b"PK"), "xlsx é um zip");
    }
}
// #endregion
