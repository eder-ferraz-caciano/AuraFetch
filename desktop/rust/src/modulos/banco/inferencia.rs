//! FKs inferidas pela convenção de nomes: `cliente_id` (ou `id_cliente`) aponta para a tabela
//! `cliente`, com plural e singular configuráveis (`clientes`, `animais`, `lotes`...). Uma
//! inferida nunca repete uma FK real.

use crate::modulos::banco::modelo::{Diagrama, Ligacao, Tabela};

// #region Inferência
// As ligações deduzidas dos nomes dos campos, marcadas como inferidas
pub fn inferir(diagrama: &Diagrama) -> Vec<Ligacao> {
    let sufixo = diagrama.opcoes.sufixo.trim().to_lowercase();
    let mut inferidas = Vec::new();
    for tabela in &diagrama.tabelas {
        for coluna in &tabela.colunas {
            let Some(base) = base_do_campo(&coluna.nome, &sufixo) else {
                continue;
            };
            if ja_tem_fk(diagrama, tabela, &coluna.nome) {
                continue;
            }
            let Some(alvo) = tabela_alvo(diagrama, tabela, &base, diagrama.opcoes.plural) else {
                continue;
            };
            let Some(campo_alvo) = chave_do_alvo(alvo) else {
                continue;
            };
            inferidas.push(Ligacao {
                nome: format!("inferida_{}_{}", tabela.nome, coluna.nome),
                de: tabela.id(),
                de_colunas: vec![coluna.nome.clone()],
                para: alvo.id(),
                para_colunas: vec![campo_alvo],
                inferida: true,
                ..Default::default()
            });
        }
    }
    inferidas
}

// O nome da tabela a partir do campo: `cliente_id` → `cliente`, `id_cliente` → `cliente`
pub fn base_do_campo(campo: &str, sufixo: &str) -> Option<String> {
    let minusculo = campo.to_lowercase();
    let sufixo = if sufixo.is_empty() { "_id" } else { sufixo };
    let prefixo: String = sufixo.trim_start_matches('_').to_string() + "_";
    let base = if let Some(base) = minusculo.strip_suffix(sufixo) {
        base.to_string()
    } else {
        let base = minusculo.strip_prefix(&prefixo)?;
        base.to_string()
    };
    let base = base.trim_matches('_').to_string();
    (!base.is_empty()).then_some(base)
}
// #endregion

// #region Plural e singular
// As formas de um nome a procurar: ele, o plural e o singular (português e inglês)
pub fn formas(nome: &str, plural: bool) -> Vec<String> {
    let mut lista = vec![nome.to_string()];
    if plural {
        lista.extend(plurais(nome));
        lista.extend(singulares(nome));
    }
    lista.dedup();
    lista
}

// Plurais comuns: lote → lotes, animal → animais, ator → atores, razão → razões, item → itens
fn plurais(nome: &str) -> Vec<String> {
    let mut lista = vec![format!("{nome}s")];
    if let Some(r) = nome.strip_suffix("ão") {
        lista.push(format!("{r}ões"));
        lista.push(format!("{r}ães"));
    } else if let Some(r) = nome
        .strip_suffix("al")
        .or(nome.strip_suffix("el"))
        .or(nome.strip_suffix("ol"))
        .or(nome.strip_suffix("ul"))
    {
        let vogal = &nome[r.len()..r.len() + 1];
        lista.push(format!("{r}{vogal}is"));
    } else if let Some(r) = nome.strip_suffix('m') {
        lista.push(format!("{r}ns"));
    } else if nome.ends_with(['r', 'z', 's', 'x']) || nome.ends_with("ch") || nome.ends_with("sh") {
        lista.push(format!("{nome}es"));
    } else if let Some(r) = nome.strip_suffix('y') {
        lista.push(format!("{r}ies"));
    }
    lista
}

// Singulares comuns (o caminho de volta de `plurais`)
fn singulares(nome: &str) -> Vec<String> {
    let mut lista = Vec::new();
    if let Some(r) = nome.strip_suffix("ões").or(nome.strip_suffix("ães")) {
        lista.push(format!("{r}ão"));
    }
    if let Some(r) = nome.strip_suffix("ies") {
        lista.push(format!("{r}y"));
    }
    if let Some(r) = nome.strip_suffix("is") {
        // animais → animal, papeis → papel
        if let Some(vogal) = r.chars().last().filter(|c| "aeou".contains(*c)) {
            lista.push(format!("{}{vogal}l", &r[..r.len() - vogal.len_utf8()]));
        }
    }
    if let Some(r) = nome.strip_suffix("ns") {
        lista.push(format!("{r}m"));
    }
    if let Some(r) = nome.strip_suffix("es") {
        lista.push(r.to_string());
    }
    if let Some(r) = nome.strip_suffix('s') {
        lista.push(r.to_string());
    }
    lista
}
// #endregion

// #region Auxiliares
// O campo já é origem de uma FK real
fn ja_tem_fk(diagrama: &Diagrama, tabela: &Tabela, campo: &str) -> bool {
    let id = tabela.id();
    diagrama
        .ligacoes
        .iter()
        .any(|l| l.de == id && l.de_colunas.iter().any(|c| c.eq_ignore_ascii_case(campo)))
}

// A tabela que o campo indica, preferindo o mesmo schema (nunca a própria tabela)
fn tabela_alvo<'a>(
    diagrama: &'a Diagrama,
    origem: &Tabela,
    base: &str,
    plural: bool,
) -> Option<&'a Tabela> {
    let nomes = formas(base, plural);
    let candidatas: Vec<&Tabela> = diagrama
        .tabelas
        .iter()
        .filter(|t| t.id() != origem.id() && !t.view)
        .filter(|t| nomes.iter().any(|n| t.nome.eq_ignore_ascii_case(n)))
        .collect();
    candidatas
        .iter()
        .find(|t| t.schema == origem.schema)
        .or(candidatas.first())
        .copied()
}

// O campo referenciado: a PK de um campo só, ou o campo `id`
fn chave_do_alvo(alvo: &Tabela) -> Option<String> {
    let pks: Vec<&str> = alvo
        .colunas
        .iter()
        .filter(|c| c.pk)
        .map(|c| c.nome.as_str())
        .collect();
    match pks.as_slice() {
        [uma] => Some((*uma).to_string()),
        [] => alvo.coluna("id").map(|c| c.nome.clone()),
        _ => None,
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::banco::modelo::{Coluna, Opcoes};

    // Tabela com uma PK `id` e os campos dados
    fn tabela(schema: &str, nome: &str, campos: &[&str]) -> Tabela {
        let mut colunas = vec![Coluna {
            nome: "id".into(),
            tipo: "integer".into(),
            pk: true,
            ..Default::default()
        }];
        colunas.extend(campos.iter().map(|c| Coluna {
            nome: (*c).into(),
            tipo: "integer".into(),
            nulo: true,
            ..Default::default()
        }));
        Tabela {
            schema: schema.into(),
            nome: nome.into(),
            colunas,
            ..Default::default()
        }
    }

    // Diagrama com as tabelas e as opções padrão
    fn diagrama(tabelas: Vec<Tabela>) -> Diagrama {
        Diagrama {
            tabelas,
            ..Default::default()
        }
    }

    #[test]
    fn sufixo_e_prefixo() {
        assert_eq!(
            base_do_campo("cliente_id", "_id").as_deref(),
            Some("cliente")
        );
        assert_eq!(
            base_do_campo("ID_Cliente", "_id").as_deref(),
            Some("cliente")
        );
        assert_eq!(base_do_campo("id", "_id"), None);
        assert_eq!(base_do_campo("nome", "_id"), None);
        assert_eq!(
            base_do_campo("cliente_cod", "_cod").as_deref(),
            Some("cliente")
        );
    }

    #[test]
    fn plural_e_singular() {
        assert!(formas("lote", true).contains(&"lotes".to_string()));
        assert!(formas("animal", true).contains(&"animais".to_string()));
        assert!(formas("animais", true).contains(&"animal".to_string()));
        assert!(formas("fornecedor", true).contains(&"fornecedores".to_string()));
        assert!(formas("razao", true).contains(&"razaos".to_string()));
        assert!(formas("vacinação", true).contains(&"vacinações".to_string()));
        assert!(formas("category", true).contains(&"categories".to_string()));
        assert_eq!(formas("lote", false), vec!["lote".to_string()]);
    }

    #[test]
    fn infere_com_plural() {
        let d = diagrama(vec![
            tabela("public", "animais", &["lote_id"]),
            tabela("public", "lotes", &[]),
        ]);
        let l = inferir(&d);
        assert_eq!(l.len(), 1);
        assert_eq!(
            (l[0].de.as_str(), l[0].para.as_str()),
            ("public.animais", "public.lotes")
        );
        assert_eq!(l[0].para_colunas, vec!["id".to_string()]);
        assert!(l[0].inferida);
    }

    #[test]
    fn sem_plural_nao_acha_lotes() {
        let mut d = diagrama(vec![
            tabela("public", "animais", &["lote_id"]),
            tabela("public", "lotes", &[]),
        ]);
        d.opcoes = Opcoes {
            plural: false,
            ..Opcoes::default()
        };
        assert!(inferir(&d).is_empty());
    }

    #[test]
    fn nao_repete_fk_real_nem_aponta_para_si() {
        let mut d = diagrama(vec![
            tabela("public", "pedido", &["cliente_id", "pedido_id"]),
            tabela("public", "cliente", &[]),
        ]);
        d.ligacoes.push(Ligacao {
            de: "public.pedido".into(),
            de_colunas: vec!["cliente_id".into()],
            para: "public.cliente".into(),
            ..Default::default()
        });
        assert!(inferir(&d).is_empty());
    }

    #[test]
    fn prefere_mesmo_schema() {
        let d = diagrama(vec![
            tabela("vendas", "pedido", &["cliente_id"]),
            tabela("auditoria", "cliente", &[]),
            tabela("vendas", "cliente", &[]),
        ]);
        assert_eq!(inferir(&d)[0].para, "vendas.cliente");
    }
}
// #endregion
