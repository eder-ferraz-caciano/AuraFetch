//! A edição de uma tabela em texto, uma linha por campo:
//! `nome tipo [pk] [null] [unique] [default <valor>] [-> tabela.campo] [# comentário]`.
//! Serve para desenhar do zero e para ajustar o que veio do banco.

use crate::modulos::banco::modelo::{Coluna, Diagrama, Ligacao, Tabela};

// #region Texto da tabela
// Os campos da tabela no formato do editor (com as FKs reais da tabela)
pub fn para_texto(diagrama: &Diagrama, id: &str) -> String {
    let Some(t) = diagrama.tabela(id) else { return String::new() };
    let mut linhas = Vec::new();
    for c in &t.colunas {
        let mut partes = vec![c.nome.clone(), if c.tipo.is_empty() { "text".into() } else { c.tipo.replace(' ', "_") }];
        if c.pk {
            partes.push("pk".into());
        }
        if c.nulo && !c.pk {
            partes.push("null".into());
        }
        if c.unico {
            partes.push("unique".into());
        }
        if !c.padrao.is_empty() {
            partes.push(format!("default {}", c.padrao.replace(' ', "")));
        }
        if let Some(l) = diagrama.ligacoes.iter().find(|l| l.de == id && l.de_colunas.len() == 1 && l.de_colunas[0] == c.nome) {
            partes.push(format!("-> {}.{}", l.para, l.para_colunas.first().cloned().unwrap_or_else(|| "id".into())));
        }
        if !c.comentario.is_empty() {
            partes.push(format!("# {}", c.comentario));
        }
        linhas.push(partes.join(" "));
    }
    linhas.join("\n")
}
// #endregion

// #region Aplicar
// Grava a tabela editada (nova, renomeada ou alterada) e devolve o id dela; com erro, o
// diagrama fica como estava
pub fn aplicar(diagrama: &mut Diagrama, id_antigo: Option<&str>, nome: &str, texto: &str) -> Result<String, String> {
    let mut copia = diagrama.clone();
    let id = aplicar_em(&mut copia, id_antigo, nome, texto)?;
    *diagrama = copia;
    Ok(id)
}

// A edição sobre o diagrama (a cópia do `aplicar`)
fn aplicar_em(diagrama: &mut Diagrama, id_antigo: Option<&str>, nome: &str, texto: &str) -> Result<String, String> {
    let nome = nome.trim();
    if nome.is_empty() {
        return Err("Dê um nome à tabela.".into());
    }
    let (schema, tabela_nome) = match nome.split_once('.') {
        Some((s, t)) => (s.trim().to_string(), t.trim().to_string()),
        None => (id_antigo.and_then(|i| diagrama.tabela(i)).map(|t| t.schema.clone()).unwrap_or_default(), nome.to_string()),
    };
    if !valido(&tabela_nome) || (!schema.is_empty() && !valido(&schema)) {
        return Err(format!("\"{nome}\" não é um nome de tabela válido (letras, números e _)."));
    }
    let mut colunas = Vec::new();
    let mut refs = Vec::new();
    for (n, linha) in texto.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with("--") {
            continue;
        }
        let (coluna, alvo) = ler_linha(linha).map_err(|e| format!("Linha {}: {e}", n + 1))?;
        if colunas.iter().any(|c: &Coluna| c.nome.eq_ignore_ascii_case(&coluna.nome)) {
            return Err(format!("Linha {}: o campo \"{}\" está repetido.", n + 1, coluna.nome));
        }
        if let Some(alvo) = alvo {
            refs.push((coluna.nome.clone(), alvo));
        }
        colunas.push(coluna);
    }
    if colunas.is_empty() {
        return Err("A tabela precisa de pelo menos um campo.".into());
    }
    let nova = Tabela { schema, nome: tabela_nome, colunas, ..Default::default() };
    let id_novo = nova.id();
    if id_antigo != Some(id_novo.as_str()) && diagrama.tabela(&id_novo).is_some() {
        return Err(format!("Já existe a tabela {id_novo}."));
    }

    // Mantém posição e visão; renomeia as ligações que apontavam para ela
    let (x, y, oculta, compacta, comentario, view) = match id_antigo.and_then(|i| diagrama.tabela(i)) {
        Some(t) => (t.x, t.y, t.oculta, t.compacta, t.comentario.clone(), t.view),
        None => {
            let l = crate::modulos::banco::layout::limites(diagrama);
            let x = if diagrama.tabelas.is_empty() { 40.0 } else { l.x + l.largura + 80.0 };
            (x, 40.0, false, false, String::new(), false)
        }
    };
    let nova = Tabela { x, y, oculta, compacta, comentario, view, ..nova };
    if let Some(antigo) = id_antigo {
        diagrama.tabelas.retain(|t| t.id() != antigo);
        diagrama.ligacoes.retain(|l| l.de != antigo);
        for l in diagrama.ligacoes.iter_mut().filter(|l| l.para == antigo) {
            l.para = id_novo.clone();
        }
    }
    diagrama.tabelas.push(nova);
    for (campo, alvo) in refs {
        let (tabela_alvo, campo_alvo) = resolver_alvo(diagrama, &alvo, &id_novo)?;
        diagrama.ligacoes.push(Ligacao {
            nome: format!("fk_{}_{}", id_novo.rsplit('.').next().unwrap_or(&id_novo), campo),
            de: id_novo.clone(),
            de_colunas: vec![campo],
            para: tabela_alvo,
            para_colunas: vec![campo_alvo],
            inferida: false,
        });
    }
    Ok(id_novo)
}

// Uma linha: o campo e, se houver, o alvo da FK (`tabela.campo`)
fn ler_linha(linha: &str) -> Result<(Coluna, Option<String>), String> {
    let (corpo, comentario) = match linha.split_once('#') {
        Some((c, k)) => (c.trim(), k.trim().to_string()),
        None => (linha, String::new()),
    };
    let mut partes = corpo.split_whitespace();
    let nome = partes.next().ok_or("falta o nome do campo")?.to_string();
    if !valido(&nome) {
        return Err(format!("\"{nome}\" não é um nome de campo válido."));
    }
    let tipo = partes.next().map(|t| t.replace('_', " ")).filter(|t| !t.starts_with("->")).unwrap_or_else(|| "text".into());
    let mut coluna = Coluna { nome, tipo, nulo: false, comentario, ..Default::default() };
    let mut alvo = None;
    let resto: Vec<&str> = partes.collect();
    let mut i = 0;
    while i < resto.len() {
        match resto[i].to_lowercase().as_str() {
            "pk" => coluna.pk = true,
            "null" => coluna.nulo = true,
            "unique" => coluna.unico = true,
            "default" => {
                i += 1;
                coluna.padrao = resto.get(i).ok_or("default sem valor")?.to_string();
            }
            "->" => {
                i += 1;
                alvo = Some(resto.get(i).ok_or("-> sem a tabela de destino")?.to_string());
            }
            outro if outro.starts_with("->") => alvo = Some(outro[2..].to_string()),
            outro => return Err(format!("não entendi \"{outro}\" (use pk, null, unique, default ou ->)")),
        }
        i += 1;
    }
    if coluna.pk {
        coluna.nulo = false;
    }
    Ok((coluna, alvo))
}

// `tabela.campo`, `schema.tabela.campo` ou só `tabela` (vai para a PK dela)
fn resolver_alvo(diagrama: &Diagrama, alvo: &str, propria: &str) -> Result<(String, String), String> {
    let partes: Vec<&str> = alvo.split('.').collect();
    let candidatos: Vec<(String, Option<String>)> = match partes.as_slice() {
        [t] => vec![(t.to_string(), None)],
        [a, b] => vec![(format!("{a}.{b}"), None), (a.to_string(), Some(b.to_string()))],
        [s, t, c] => vec![(format!("{s}.{t}"), Some(c.to_string()))],
        _ => vec![],
    };
    for (tabela, campo) in candidatos {
        let achada = diagrama
            .tabelas
            .iter()
            .find(|t| t.id() == tabela)
            .or_else(|| diagrama.tabelas.iter().find(|t| t.nome == tabela && t.id() != propria))
            .or_else(|| diagrama.tabelas.iter().find(|t| t.nome == tabela));
        if let Some(t) = achada {
            let campo = match campo {
                Some(c) => t.coluna(&c).map(|c| c.nome.clone()).ok_or(format!("a tabela {} não tem o campo {c}.", t.id()))?,
                None => t.colunas.iter().find(|c| c.pk).map(|c| c.nome.clone()).unwrap_or_else(|| "id".into()),
            };
            return Ok((t.id(), campo));
        }
    }
    Err(format!("a tabela de destino \"{alvo}\" não existe no diagrama."))
}

// Nome simples de identificador
fn valido(nome: &str) -> bool {
    !nome.is_empty() && nome.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '$')
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cria_edita_e_renomeia() {
        let mut d = Diagrama::default();
        aplicar(&mut d, None, "public.lote", "id serial pk\nnome varchar(80) unique # O nome").unwrap();
        let id = aplicar(&mut d, None, "animal", "id serial pk\nlote_id integer null -> lote\npeso numeric(8,2) default 0").unwrap();
        assert_eq!(id, "animal");
        let l = &d.ligacoes[0];
        assert_eq!((l.para.as_str(), l.para_colunas[0].as_str()), ("public.lote", "id"));
        let lote = d.tabela("public.lote").unwrap();
        assert_eq!(lote.coluna("nome").unwrap().comentario, "O nome");
        assert!(d.tabela("animal").unwrap().coluna("lote_id").unwrap().nulo);

        // Renomear a referenciada mantém a FK
        let texto_lote = para_texto(&d, "public.lote");
        aplicar(&mut d, Some("public.lote"), "public.lotes", &texto_lote).unwrap();
        assert_eq!(d.ligacoes[0].para, "public.lotes");
        // O texto volta igual
        let texto = para_texto(&d, "animal");
        assert!(texto.contains("lote_id integer null -> public.lotes.id"), "{texto}");
        assert!(texto.contains("peso numeric(8,2) default 0"));
    }

    #[test]
    fn erros_claros() {
        let mut d = Diagrama::default();
        assert!(aplicar(&mut d, None, "", "id int").is_err());
        assert!(aplicar(&mut d, None, "a b", "id int").is_err());
        assert!(aplicar(&mut d, None, "a", "").is_err());
        assert!(aplicar(&mut d, None, "a", "id int\nid int").unwrap_err().contains("repetido"));
        assert!(aplicar(&mut d, None, "a", "x int -> nada").unwrap_err().contains("não existe"));
        assert!(aplicar(&mut d, None, "a", "x int chave").unwrap_err().contains("Linha 1"));
        aplicar(&mut d, None, "a", "id int pk").unwrap();
        assert!(aplicar(&mut d, None, "a", "id int").unwrap_err().contains("Já existe"));
    }
}
// #endregion
