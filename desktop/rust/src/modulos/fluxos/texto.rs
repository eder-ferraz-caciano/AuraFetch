//! O texto dos editores da tela ↔ o modelo: campos (um por linha), índices, operações das
//! ações e passos dos fluxos. Cada erro diz a linha.

use crate::modulos::fluxos::modelo::{
    Acao, Campo, Indice, Operacao, OperacaoAcao, ProjetoCompleto,
};

// #region Campos
// Uma linha por campo: nome tipo [pk] [null] [default=valor] [fk=tabela.campo] [-- descrição]
pub fn campos_para_texto(campos: &[Campo]) -> String {
    campos
        .iter()
        .map(|c| {
            let mut s = format!(
                "{} {}",
                c.nome,
                if c.tipo.is_empty() { "text" } else { &c.tipo }
            );
            if c.pk {
                s.push_str(" pk");
            }
            if c.nulo && !c.pk {
                s.push_str(" null");
            }
            if !c.padrao.is_empty() {
                s.push_str(&format!(" default={}", c.padrao.replace(' ', "\u{a0}")));
            }
            if c.e_fk() {
                s.push_str(&format!(
                    " fk={}{}",
                    c.fk_tabela,
                    if c.fk_campo.is_empty() {
                        String::new()
                    } else {
                        format!(".{}", c.fk_campo)
                    }
                ));
            }
            if !c.descricao.is_empty() {
                s.push_str(&format!(" -- {}", c.descricao));
            }
            s
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// Lê os campos do texto (linhas vazias ficam de fora)
pub fn texto_para_campos(texto: &str) -> Result<Vec<Campo>, String> {
    let mut v = Vec::new();
    for (i, linha) in texto.lines().enumerate() {
        let n = i + 1;
        let (corpo, descricao) = match linha.split_once("--") {
            Some((a, b)) => (a, b.trim().to_string()),
            None => (linha, String::new()),
        };
        let mut partes = corpo.split_whitespace();
        let Some(nome) = partes.next() else { continue };
        let mut c = Campo {
            nome: nome.to_string(),
            nulo: false,
            descricao,
            ..Default::default()
        };
        let mut tipo: Vec<&str> = Vec::new();
        for p in partes {
            let baixo = p.to_lowercase();
            if baixo == "pk" {
                c.pk = true;
            } else if baixo == "null" {
                c.nulo = true;
            } else if let Some(d) = p
                .strip_prefix("default=")
                .or_else(|| p.strip_prefix("DEFAULT="))
            {
                c.padrao = d.replace('\u{a0}', " ");
            } else if let Some(fk) = p.strip_prefix("fk=").or_else(|| p.strip_prefix("FK=")) {
                let (t, campo) = fk.split_once('.').unwrap_or((fk, ""));
                if t.is_empty() {
                    return Err(format!(
                        "Linha {n}: fk= sem a tabela (use fk=tabela.campo)."
                    ));
                }
                c.fk_tabela = t.to_string();
                c.fk_campo = campo.to_string();
            } else if c.pk || c.nulo || !c.padrao.is_empty() || c.e_fk() {
                return Err(format!(
                    "Linha {n}: \"{p}\" depois das opções (o tipo vem logo depois do nome)."
                ));
            } else {
                tipo.push(p);
            }
        }
        if tipo.is_empty() {
            return Err(format!(
                "Linha {n}: falta o tipo do campo {nome} (ex.: {nome} integer)."
            ));
        }
        c.tipo = tipo.join(" ");
        v.push(c);
    }
    Ok(v)
}
// #endregion

// #region Índices
// Um índice por linha: [unique] nome campo1,campo2
pub fn indices_para_texto(indices: &[Indice]) -> String {
    indices
        .iter()
        .map(|i| {
            format!(
                "{}{} {}",
                if i.unico { "unique " } else { "" },
                i.nome,
                i.campos.join(",")
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// Lê os índices, conferindo que os campos existem
pub fn texto_para_indices(texto: &str, campos: &[Campo]) -> Result<Vec<Indice>, String> {
    let mut v = Vec::new();
    for (i, linha) in texto.lines().enumerate() {
        let n = i + 1;
        let mut partes: Vec<&str> = linha.split_whitespace().collect();
        if partes.is_empty() {
            continue;
        }
        let unico = partes[0].eq_ignore_ascii_case("unique");
        if unico {
            partes.remove(0);
        }
        let [nome, lista] = partes[..] else {
            return Err(format!(
                "Linha {n} dos índices: use [unique] nome campo1,campo2."
            ));
        };
        let lista: Vec<String> = lista
            .split(',')
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .map(String::from)
            .collect();
        for c in &lista {
            if !campos.iter().any(|x| &x.nome == c) {
                return Err(format!(
                    "Linha {n} dos índices: o campo {c} não existe na tabela."
                ));
            }
        }
        if lista.is_empty() {
            return Err(format!("Linha {n} dos índices: diga os campos."));
        }
        v.push(Indice {
            nome: nome.to_string(),
            unico,
            campos: lista,
        });
    }
    Ok(v)
}
// #endregion

// #region Ações
// Uma operação por linha: INSERT tabela.campo (ou só a tabela)
pub fn operacoes_para_texto(acao: &Acao) -> String {
    acao.operacoes
        .iter()
        .map(|o| {
            if o.campo.is_empty() {
                format!("{} {}", o.operacao.sigla(), o.tabela)
            } else {
                format!("{} {}.{}", o.operacao.sigla(), o.tabela, o.campo)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// Lê as operações, conferindo tabela e campo no projeto
pub fn texto_para_operacoes(
    texto: &str,
    projeto: &ProjetoCompleto,
) -> Result<Vec<OperacaoAcao>, String> {
    let mut v = Vec::new();
    for (i, linha) in texto.lines().enumerate() {
        let n = i + 1;
        let mut partes = linha.split_whitespace();
        let Some(op) = partes.next() else { continue };
        let operacao = Operacao::de_texto(op).ok_or_else(|| {
            format!("Linha {n}: \"{op}\" não é INSERT, UPDATE, SELECT nem DELETE (nem I, U, S, D).")
        })?;
        let alvo = partes.next().ok_or_else(|| {
            format!(
                "Linha {n}: falta a tabela (ex.: {} animal.brinco).",
                operacao.sigla()
            )
        })?;
        if partes.next().is_some() {
            return Err(format!(
                "Linha {n}: uma operação por linha (ex.: {} animal.brinco).",
                operacao.sigla()
            ));
        }
        let (tabela, campo) = alvo.split_once('.').unwrap_or((alvo, ""));
        let t = projeto
            .tabela(tabela)
            .ok_or_else(|| format!("Linha {n}: a tabela {tabela} não existe no projeto."))?;
        if !campo.is_empty() && t.campo(campo).is_none() {
            return Err(format!("Linha {n}: o campo {tabela}.{campo} não existe."));
        }
        v.push(OperacaoAcao {
            id: 0,
            tabela: tabela.to_string(),
            campo: campo.to_string(),
            operacao,
        });
    }
    Ok(v)
}
// #endregion

// #region Passos
// Um passo por linha: o nome da ação
pub fn passos_para_texto(
    passos: &[crate::modulos::fluxos::modelo::Passo],
    projeto: &ProjetoCompleto,
) -> String {
    passos
        .iter()
        .map(|p| {
            p.acao_id
                .and_then(|id| projeto.acao(id))
                .map(|a| a.nome.clone())
                .unwrap_or_else(|| p.nome.clone())
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// Lê os passos: cada linha é o nome de uma ação do projeto
pub fn texto_para_passos(
    texto: &str,
    projeto: &ProjetoCompleto,
) -> Result<Vec<crate::modulos::fluxos::modelo::Passo>, String> {
    let mut v = Vec::new();
    for (i, linha) in texto.lines().enumerate() {
        let nome = linha.trim();
        if nome.is_empty() {
            continue;
        }
        let a = projeto
            .acoes
            .iter()
            .find(|a| a.nome.eq_ignore_ascii_case(nome))
            .ok_or_else(|| {
                format!(
                    "Linha {}: a ação \"{nome}\" não existe (crie em Ações).",
                    i + 1
                )
            })?;
        v.push(crate::modulos::fluxos::modelo::Passo {
            id: 0,
            ordem: v.len() as i64,
            nome: String::new(),
            acao_id: Some(a.id),
        });
    }
    Ok(v)
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::fluxos::seed;

    #[test]
    fn campos_vao_e_voltam() {
        let p = seed::exemplo();
        for t in &p.tabelas {
            let texto = campos_para_texto(&t.campos);
            let volta = texto_para_campos(&texto).unwrap();
            let limpar = |v: &[Campo]| {
                v.iter()
                    .map(|c| Campo {
                        id: 0,
                        nulo: c.nulo && !c.pk,
                        ..c.clone()
                    })
                    .collect::<Vec<_>>()
            };
            assert_eq!(limpar(&volta), limpar(&t.campos), "{}", t.nome);
        }
        let c =
            texto_para_campos("criado timestamp with time zone default=now() -- quando").unwrap();
        assert_eq!(c[0].tipo, "timestamp with time zone");
        assert_eq!(c[0].padrao, "now()");
        assert!(
            texto_para_campos("so_nome")
                .unwrap_err()
                .contains("falta o tipo")
        );
    }

    #[test]
    fn operacoes_conferem_tabela_e_campo() {
        let p = seed::exemplo();
        let ops = texto_para_operacoes("insert animal.brinco\nDELETE pesagem", &p).unwrap();
        assert_eq!(ops[1].operacao, Operacao::Delete);
        assert!(
            texto_para_operacoes("INSERT bicho.x", &p)
                .unwrap_err()
                .contains("não existe")
        );
        assert!(texto_para_operacoes("MERGE animal", &p).is_err());
    }
}
// #region Erros de JSON
// O erro do serde em português (o MCP e a aba Propostas mostram ao usuário)
pub fn erro_json(e: &serde_json::Error) -> String {
    use serde_json::error::Category;
    let onde = format!("linha {}, coluna {}", e.line(), e.column());
    let bruto = e.to_string();
    let msg = bruto
        .split(" at line ")
        .next()
        .unwrap_or(&bruto)
        .to_string();
    let traduzido = match e.classify() {
        Category::Eof => return format!("JSON incompleto (acabou na {onde})."),
        Category::Syntax => return format!("JSON com erro de sintaxe na {onde}."),
        Category::Io => return format!("Não deu para ler o JSON: {msg}."),
        Category::Data => {
            let entre_crases = |t: &str| t.split('`').nth(1).unwrap_or("").to_string();
            let lista = |t: &str| {
                t.split("expected one of ")
                    .nth(1)
                    .map(|r| r.replace('`', ""))
                    .unwrap_or_default()
            };
            if msg.starts_with("unknown variant") {
                format!(
                    "tipo desconhecido \"{}\" (use: {})",
                    entre_crases(&msg),
                    lista(&msg)
                )
            } else if msg.starts_with("unknown field") {
                let aceitas = lista(&msg);
                if aceitas.is_empty() {
                    format!("chave desconhecida \"{}\"", entre_crases(&msg))
                } else {
                    format!(
                        "chave desconhecida \"{}\" (aceitas: {aceitas})",
                        entre_crases(&msg)
                    )
                }
            } else if msg.starts_with("missing field") {
                format!("falta a chave \"{}\"", entre_crases(&msg))
            } else if msg.contains("expected a sequence") {
                "esperava uma lista [ ... ]".to_string()
            } else if msg.contains("expected struct") || msg.contains("expected a map") {
                "esperava um objeto { ... }".to_string()
            } else if msg.starts_with("invalid type") {
                let veio = msg
                    .trim_start_matches("invalid type: ")
                    .split(',')
                    .next()
                    .unwrap_or("")
                    .replace("map", "objeto")
                    .replace("sequence", "lista")
                    .replace("string", "texto")
                    .replace("integer", "número")
                    .replace("boolean", "verdadeiro/falso");
                format!("valor de tipo errado ({veio})")
            } else {
                msg
            }
        }
    };
    format!("{traduzido} na {onde}.")
}
// #endregion

// Troca as mensagens em inglês mais comuns do sistema operacional pelo português
pub fn erro_do_sistema(msg: &str) -> String {
    const TROCAS: [(&str, &str); 7] = [
        (
            "No such file or directory (os error 2)",
            "arquivo ou pasta não existe",
        ),
        ("Permission denied (os error 13)", "sem permissão de acesso"),
        (
            "Is a directory (os error 21)",
            "é uma pasta, não um arquivo",
        ),
        (
            "Connection refused (os error 111)",
            "conexão recusada (o banco está no ar nessa porta?)",
        ),
        (
            "Connection timed out (os error 110)",
            "a conexão demorou demais",
        ),
        ("No route to host (os error 113)", "sem rota até o servidor"),
        (
            "stream did not contain valid UTF-8",
            "o arquivo não é texto UTF-8",
        ),
    ];
    let mut s = msg.to_string();
    for (de, para) in TROCAS {
        s = s.replace(de, para);
    }
    s
}

// Tira os emojis para mostrar na tela (a fonte do app não os tem e eles saíam em branco);
// o dado guardado não muda
pub fn sem_emoji(texto: &str) -> String {
    let e_emoji = |c: char| {
        matches!(c as u32,
            0x1F000..=0x1FAFF | 0x2600..=0x27BF | 0x2B00..=0x2BFF | 0x1F1E6..=0x1F1FF
            | 0xFE0F | 0x200D | 0x20E3 | 0xE0020..=0xE007F)
    };
    let s: String = texto.chars().filter(|c| !e_emoji(*c)).collect();
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod testes_emoji {
    #[test]
    fn sem_emoji_tira_so_os_emojis() {
        assert_eq!(super::sem_emoji("🐄 Peso ao nascer ✅"), "Peso ao nascer");
        assert_eq!(super::sem_emoji("Ação: vacinação"), "Ação: vacinação");
    }
}
