//! O DDL do diagrama: `CREATE TABLE` para PostgreSQL ou MySQL, com PK, únicos, comentários e as
//! FKs reais no fim (`ALTER TABLE ... ADD CONSTRAINT`, o que funciona mesmo com ciclos). Os
//! tipos vêm de outro banco são traduzidos (serial ↔ AUTO_INCREMENT, boolean, jsonb...).

use crate::modulos::banco::modelo::{
    Coluna, Diagrama, Indice, Politica, Regra, Tabela, TipoUsuario,
};
use crate::modulos::banco::seguro;
use crate::modulos::banco::traducao;

// #region Tipos
/// O banco de destino do DDL.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialeto {
    Postgres,
    Mysql,
}
// #endregion

// #region Geração
// O script inteiro: schemas, tipos (enum e domínio), tabelas com CHECK, índices e as FKs com
// as ações (as inferidas não entram: não existem no banco)
pub fn gerar(diagrama: &Diagrama, dialeto: Dialeto) -> String {
    // MySQL: nome de campo com espaço no fim não vale (erro 1166); sai sem o espaço, avisado
    let (ajustado, renomeados) = campos_sem_espaco_no_fim(diagrama, dialeto);
    let diagrama = ajustado.as_ref().unwrap_or(diagrama);
    // Postgres: o nome de índice (e de único/EXCLUDE) é único no schema; o repetido (que o
    // MySQL aceita entre tabelas) leva o nome da tabela na frente
    let (ajustado_indices, mut indices_renomeados) = indices_com_nome_unico(diagrama, dialeto);
    let diagrama = ajustado_indices.as_ref().unwrap_or(diagrama);
    // MySQL: nome de tabela (e de índice) com espaço no fim não vale (erro 1103); sai sem ele
    let (ajustado_tabelas, tabelas_renomeadas) = tabelas_sem_espaco_no_fim(diagrama, dialeto);
    let diagrama = ajustado_tabelas.as_ref().unwrap_or(diagrama);
    indices_renomeados.extend(tabelas_renomeadas);
    // MySQL: TEXT na chave da FK não vale (erro 1170): o campo da PK e das FKs vira VARCHAR
    let (ajustado_chaves, chaves_trocadas) = chaves_de_texto_em_varchar(diagrama, dialeto);
    let diagrama = ajustado_chaves.as_ref().unwrap_or(diagrama);
    indices_renomeados.extend(chaves_trocadas);
    let mut sql = String::new();
    let titulo = if diagrama.nome.is_empty() {
        "diagrama".to_string()
    } else {
        diagrama.nome.clone()
    };
    sql.push_str(&format!(
        "-- DDL gerado pelo AuraFetch ({}) a partir de \"{}\"\n",
        rotulo(dialeto),
        seguro::comentario(&titulo)
    ));
    // As partições e as herdeiras depois das mães (o PARTITION OF e o INHERITS precisam da
    // mãe criada)
    let tabelas = em_ordem_de_dependencia(diagrama);
    let nomes = Nomes::novo(&tabelas, dialeto);
    let ctx = Contexto {
        diagrama,
        dialeto,
        nomes: &nomes,
        perdas: Default::default(),
        setvals: Default::default(),
    };
    if dialeto == Dialeto::Mysql && !diagrama.extensoes.is_empty() {
        let nomes_ext: Vec<&str> = diagrama
            .extensoes
            .iter()
            .map(|e| e.rsplit_once('.').map_or(e.as_str(), |(_, n)| n))
            .collect();
        ctx.perdas.borrow_mut().insert(format!(
            "extensões do Postgres ({}) não existem no MySQL; o que dependia delas pode não funcionar",
            nomes_ext.join(", ")
        ));
    }
    // MySQL: sem schemas, s2.filho vira filho (o aviso de quando o nome se repetia é outro)
    if dialeto == Dialeto::Mysql && diagrama.origem != "mysql" {
        let achatadas: Vec<String> = tabelas
            .iter()
            .filter(|t| {
                !t.schema.is_empty()
                    && t.schema != "public"
                    && !nomes.renomeadas.iter().any(|(id, _)| t.tem_id(id))
            })
            .map(|t| t.id())
            .collect();
        if !achatadas.is_empty() {
            ctx.perdas.borrow_mut().insert(format!(
                "o MySQL não tem schemas: {} saem sem o schema, todas no mesmo banco",
                achatadas.join(", ")
            ));
        }
    }
    let cabecalho_mysql = |sql: &mut String, ctx: &Contexto| {
        sql.push_str("-- Requer MySQL 8.0.16 ou mais novo (DEFAULT de expressão e CHECK).\n");
        for (id, novo) in &nomes.renomeadas {
            sql.push_str(&format!(
                "-- {} vira {}: o MySQL não tem schemas e o nome se repetia.\n",
                seguro::comentario(id),
                seguro::comentario(novo)
            ));
        }
        let perdas = ctx.perdas.borrow();
        if !perdas.is_empty() {
            sql.push_str("-- Conversões com perda (confira antes de usar):\n");
            for p in perdas.iter() {
                sql.push_str(&format!("--   {}\n", seguro::comentario(p)));
            }
        }
    };
    let inicio = sql.len();
    sql.push('\n');

    if dialeto == Dialeto::Postgres {
        // Todo schema que o script cita: o das tabelas, dos tipos, das extensões (WITH SCHEMA)
        // e o das sequências dos defaults (nextval('s.x')), tenha ou não tabela
        let de_sequencias: Vec<String> = tabelas
            .iter()
            .flat_map(|t| t.colunas.iter())
            .filter_map(|c| {
                let i = c.padrao.find("nextval('")?;
                let resto = &c.padrao[i + 9..];
                let nome = resto[..resto.find('\'')?].replace("''", "'");
                let partes = crate::modulos::banco::edicao::separar_qualificado(&nome)?;
                (partes.len() == 2).then(|| partes[0].clone())
            })
            .collect();
        let mut schemas: Vec<&str> = tabelas
            .iter()
            .map(|t| t.schema.as_str())
            .chain(diagrama.tipos.iter().map(|t| t.schema.as_str()))
            .chain(
                diagrama
                    .extensoes
                    .iter()
                    .filter_map(|e| e.rsplit_once('.').map(|(s, _)| s)),
            )
            .chain(de_sequencias.iter().map(String::as_str))
            .chain(diagrama.schemas.iter().map(String::as_str))
            .filter(|s| !s.is_empty() && *s != "public" && *s != "pg_catalog")
            .collect();
        schemas.sort();
        schemas.dedup();
        for s in &schemas {
            sql.push_str(&format!(
                "CREATE SCHEMA IF NOT EXISTS {};\n",
                ident(s, dialeto)
            ));
        }
        if !schemas.is_empty() {
            sql.push('\n');
        }
        // As extensões antes dos tipos e das tabelas (o EXCLUDE com `=` em inteiro precisa da
        // btree_gist; um campo pode ser de um tipo da extensão)
        for e in &diagrama.extensoes {
            // O schema pode ter ponto (entre aspas); o nome da extensão, não
            let (esquema, nome) = e.rsplit_once('.').unwrap_or(("", e.as_str()));
            let com_schema = if esquema.is_empty() {
                String::new()
            } else {
                format!(" WITH SCHEMA {}", ident(esquema, dialeto))
            };
            sql.push_str(&format!(
                "CREATE EXTENSION IF NOT EXISTS {}{com_schema};\n",
                ident(nome, dialeto)
            ));
        }
        if !diagrama.extensoes.is_empty() {
            sql.push('\n');
        }
        // Os tipos antes das tabelas: enums primeiro (um domínio pode usar um enum)
        let tipos = tipos_postgres(diagrama);
        for t in tipos.iter().filter(|t| t.tipo == "enum") {
            let valores: Vec<String> = t.valores.iter().map(|v| texto(v)).collect();
            sql.push_str(&format!(
                "CREATE TYPE {} AS ENUM ({});\n",
                nome_qualificado(&t.schema, &t.nome, dialeto),
                valores.join(", ")
            ));
        }
        // Domínios e compostos na ordem das dependências (o composto pode usar um domínio, o
        // domínio pode ser de um composto): cada um depois dos tipos do usuário que ele usa
        let mut pendentes: Vec<&TipoUsuario> = tipos.iter().filter(|t| t.tipo != "enum").collect();
        let mut prontos: std::collections::BTreeSet<(String, String)> = tipos
            .iter()
            .filter(|t| t.tipo == "enum")
            .map(|t| (t.schema.clone(), t.nome.clone()))
            .collect();
        let mut ordem: Vec<&TipoUsuario> = Vec::new();
        while !pendentes.is_empty() {
            let usa = |t: &TipoUsuario| -> Vec<(String, String)> {
                std::iter::once(t.base.as_str())
                    .chain(t.campos.iter().map(|c| c.tipo.as_str()))
                    .filter_map(|tipo| tipo_do_usuario(diagrama, tipo))
                    .filter(|u| !(u.schema == t.schema && u.nome == t.nome))
                    .map(|u| (u.schema.clone(), u.nome.clone()))
                    .collect()
            };
            let pos = pendentes
                .iter()
                .position(|t| usa(t).iter().all(|u| prontos.contains(u)))
                .unwrap_or(0);
            let t = pendentes.remove(pos);
            prontos.insert((t.schema.clone(), t.nome.clone()));
            ordem.push(t);
        }
        for t in ordem {
            if t.tipo == "composto" {
                let mut campos = Vec::new();
                let mut erro = None;
                for c in &t.campos {
                    match seguro::tipo(&c.tipo, dialeto) {
                        Ok(tp) => campos.push(format!("{} {tp}", ident(&c.nome, dialeto))),
                        Err(e) => erro = Some(format!("{}: {e}", c.nome)),
                    }
                }
                if campos.is_empty() && erro.is_none() {
                    erro = Some("sem campos".into());
                }
                match erro {
                    Some(e) => sql.push_str(&format!(
                        "-- Tipo {} não gerado ({})\n",
                        seguro::comentario(&t.nome),
                        seguro::comentario(&e)
                    )),
                    None => sql.push_str(&format!(
                        "CREATE TYPE {} AS ({});\n",
                        nome_qualificado(&t.schema, &t.nome, dialeto),
                        campos.join(", ")
                    )),
                }
                continue;
            }
            if t.tipo != "dominio" {
                continue;
            }
            // O tipo base e as regras só depois de lidos e reescritos
            let base = seguro::tipo(&t.base, dialeto);
            let regras = if t.regra.trim().is_empty() {
                Ok(Vec::new())
            } else {
                seguro::regras_dominio(&t.regra, dialeto)
            };
            let (base, regras) = match (base, regras) {
                (Ok(b), Ok(r)) => (b, r),
                (Err(e), _) | (_, Err(e)) => {
                    sql.push_str(&format!(
                        "-- Domínio {} não gerado ({}): {} {}\n",
                        seguro::comentario(&t.nome),
                        seguro::comentario(&e),
                        seguro::comentario(&t.base),
                        seguro::comentario(&t.regra)
                    ));
                    continue;
                }
            };
            let mut linha = format!(
                "CREATE DOMAIN {} AS {base}",
                nome_qualificado(&t.schema, &t.nome, dialeto)
            );
            if t.nao_nulo {
                linha.push_str(" NOT NULL");
            }
            for r in regras {
                linha.push(' ');
                linha.push_str(&r);
            }
            sql.push_str(&linha);
            sql.push_str(";\n");
        }
        if !tipos.is_empty() {
            sql.push('\n');
        }
        // As sequências próprias (`DEFAULT nextval('sq')` que não é a do serial): criadas antes,
        // com o início e o passo de lá
        let mut feitas = std::collections::BTreeSet::new();
        for t in &tabelas {
            for c in &t.colunas {
                if let Some(nome) = sequencia_propria(t, c)
                    && feitas.insert(nome.to_lowercase())
                {
                    let mut linha = format!("CREATE SEQUENCE IF NOT EXISTS {nome}");
                    if let Some(n) = c.seq_inicio {
                        linha.push_str(&format!(" START WITH {n}"));
                    }
                    if let Some(n) = c.seq_passo.filter(|&n| n != 1) {
                        linha.push_str(&format!(" INCREMENT BY {n}"));
                    }
                    if c.seq_ciclo {
                        linha.push_str(" CYCLE");
                    }
                    sql.push_str(&linha);
                    sql.push_str(";\n");
                }
            }
        }
        if !feitas.is_empty() {
            sql.push('\n');
        }
    }

    for tabela in &tabelas {
        sql.push_str(&ctx.criar_tabela(tabela));
        sql.push('\n');
    }

    let fks: Vec<_> = diagrama.ligacoes.iter().filter(|l| !l.inferida).collect();
    for (i, l) in fks.iter().enumerate() {
        let (Some(de), Some(para)) = (diagrama.tabela(&l.de), diagrama.tabela(&l.para)) else {
            continue;
        };
        if de.view || para.view {
            continue;
        }
        let nome = if l.nome.is_empty() {
            format!("fk_{}_{}", de.nome, i + 1)
        } else {
            l.nome.clone()
        };
        let mut linha = format!(
            "ALTER TABLE {} ADD CONSTRAINT {} FOREIGN KEY ({}) REFERENCES {} ({})",
            nomes.de(de),
            ident(&nome, dialeto),
            lista(&l.de_colunas, dialeto),
            nomes.de(para),
            lista(&l.para_colunas, dialeto),
        );
        if l.completa {
            if dialeto == Dialeto::Postgres {
                linha.push_str(" MATCH FULL");
            } else {
                ctx.perdas.borrow_mut().insert(format!("{}: a FK {nome} era MATCH FULL; o InnoDB não tem (com um campo nulo a FK não é conferida)", de.nome));
            }
        }
        for (quando, acao) in [("DELETE", &l.ao_excluir), ("UPDATE", &l.ao_atualizar)] {
            let acao = acao.trim().to_uppercase();
            match acao.as_str() {
                "" | "NO ACTION" => {}
                // O InnoDB não aceita SET DEFAULT
                "SET DEFAULT" if dialeto == Dialeto::Mysql => {
                    ctx.perdas.borrow_mut().insert(format!(
                        "{}: a FK {nome} era ON {quando} SET DEFAULT; o MySQL (InnoDB) não aceita e ela sai sem a ação (NO ACTION)",
                        de.nome
                    ));
                    linha.push_str(&format!(
                        " /* ON {quando} SET DEFAULT: o MySQL não aceita */"
                    ))
                }
                "CASCADE" | "SET NULL" | "SET DEFAULT" | "RESTRICT" => {
                    linha.push_str(&format!(" ON {quando} {acao}"));
                    // Postgres 15+: SET NULL (b) só nesses campos
                    if quando == "DELETE" && acao.starts_with("SET") && !l.so_campos.is_empty() {
                        if dialeto == Dialeto::Postgres {
                            linha.push_str(&format!(" ({})", lista(&l.so_campos, dialeto)));
                        } else {
                            ctx.perdas.borrow_mut().insert(format!(
                                "{}: a FK {nome} anulava só {} ao apagar; no MySQL o {acao} vale para todos os campos dela",
                                de.nome,
                                l.so_campos.join(", ")
                            ));
                        }
                    }
                }
                _ => {}
            }
        }
        if !l.adiavel.is_empty() {
            if dialeto == Dialeto::Postgres {
                linha.push_str(if l.adiavel.contains("DEFERRED") {
                    " DEFERRABLE INITIALLY DEFERRED"
                } else {
                    " DEFERRABLE"
                });
            } else {
                ctx.perdas.borrow_mut().insert(format!(
                    "{}: a FK {nome} era {}; o MySQL confere na hora",
                    de.nome, l.adiavel
                ));
            }
        }
        // NOT VALID: no Postgres fica (as linhas que existem não são conferidas); o MySQL não tem
        if l.nao_validada {
            if dialeto == Dialeto::Postgres {
                linha.push_str(" NOT VALID");
            } else {
                ctx.perdas.borrow_mut().insert(format!(
                    "{}: a FK {nome} era NOT VALID e no MySQL sai validada (as linhas que existem são conferidas)",
                    de.nome
                ));
            }
        }
        sql.push_str(&linha);
        sql.push_str(";\n");
        if !l.comentario.is_empty() {
            if dialeto == Dialeto::Postgres {
                sql.push_str(&format!(
                    "COMMENT ON CONSTRAINT {} ON {} IS {};\n",
                    ident(&nome, dialeto),
                    nomes.de(de),
                    texto(&l.comentario)
                ));
            } else {
                ctx.perdas.borrow_mut().insert(format!(
                    "{}: o comentário da FK {nome} não vai para o MySQL",
                    de.nome
                ));
            }
        }
    }
    for aviso in indices_renomeados {
        ctx.perdas.borrow_mut().insert(aviso);
    }
    for (tabela, de, para) in renomeados {
        ctx.perdas.borrow_mut().insert(format!(
            "{tabela}.{de}: o MySQL não aceita nome de campo com espaço no fim; vira \"{para}\""
        ));
    }
    // MySQL: o nome é utf8mb3 (até 3 bytes por caractere); o emoji vira `?` no banco
    if dialeto == Dialeto::Mysql {
        let longo = |n: &str| n.chars().any(|c| c.len_utf8() > 3);
        let no_banco = |n: &str| -> String {
            n.chars()
                .map(|c| if c.len_utf8() > 3 { '?' } else { c })
                .collect()
        };
        for t in diagrama.tabelas.iter().filter(|t| !t.view) {
            let mut nomes = vec![t.nome.clone()];
            for x in t
                .colunas
                .iter()
                .map(|c| &c.nome)
                .chain(t.indices.iter().map(|i| &i.nome))
                .chain(t.regras.iter().map(|r| &r.nome))
            {
                nomes.push(format!("{}.{x}", t.nome));
            }
            for n in nomes.into_iter().filter(|n| longo(n)) {
                ctx.perdas.borrow_mut().insert(format!(
                    "{n}: o MySQL não guarda caractere de 4 bytes (emoji) em nome; no banco fica \"{}\"",
                    no_banco(&n)
                ));
            }
        }
    }
    // As views não entram (o DDL só cria tabelas): ficam avisadas
    for v in diagrama.tabelas.iter().filter(|t| t.view) {
        ctx.perdas.borrow_mut().insert(if v.materializada {
            format!(
                "{}: é uma view materializada e não entra no DDL (nem a definição nem os dados; só as tabelas são criadas)",
                v.id()
            )
        } else {
            format!(
                "{}: é uma view e não entra no DDL (só as tabelas são criadas)",
                v.id()
            )
        });
    }
    // A conferência de segurança antes do topo: o que ela recusar entra nos avisos
    let (corpo, recusados) = conferir_script(&sql[inicio..], dialeto);
    sql.truncate(inicio);
    sql.push_str(&corpo);
    for r in recusados {
        ctx.perdas.borrow_mut().insert(format!(
            "{r}: recusado na conferência de segurança (fica comentado no script)"
        ));
    }
    // A regra única: todo comentário no corpo (o que foi descartado ou mudou) tem o seu aviso
    // no topo, para a barra dizer "com N aviso(s)" e não só "salvo"
    let sem_aviso = comentarios_sem_aviso(&sql[inicio..], &ctx.perdas.borrow());
    ctx.perdas.borrow_mut().extend(sem_aviso);
    for aviso in &diagrama.avisos {
        ctx.perdas.borrow_mut().insert(aviso.clone());
    }
    if dialeto == Dialeto::Mysql {
        let mut topo = String::new();
        cabecalho_mysql(&mut topo, &ctx);
        sql.insert_str(inicio, &topo);
    } else if !ctx.perdas.borrow().is_empty() {
        // No Postgres também: o que não foi gerado como estava fica dito no topo
        let mut topo = String::from("-- Avisos (confira antes de usar):\n");
        for p in ctx.perdas.borrow().iter() {
            topo.push_str(&format!("--   {}\n", seguro::comentario(p)));
        }
        sql.insert_str(inicio, &topo);
    }
    sql
}

// As tabelas (sem as views) com cada mãe antes das filhas: a da partição (PARTITION OF) e as do
// INHERITS. Num ciclo (que o banco não deixa existir), o resto sai na ordem do diagrama
fn em_ordem_de_dependencia(diagrama: &Diagrama) -> Vec<&Tabela> {
    let mut pendentes: Vec<&Tabela> = diagrama.tabelas.iter().filter(|t| !t.view).collect();
    let ids: std::collections::BTreeSet<String> = pendentes.iter().map(|t| t.id()).collect();
    let mut feitas: std::collections::BTreeSet<String> = Default::default();
    let mut ordem = Vec::new();
    while !pendentes.is_empty() {
        let pronta = pendentes.iter().position(|t| {
            std::iter::once(&t.particao_de)
                .chain(&t.herda)
                .filter(|m| !m.is_empty() && ids.contains(*m))
                .all(|m| feitas.contains(m))
        });
        let t = pendentes.remove(pronta.unwrap_or(0));
        feitas.insert(t.id());
        ordem.push(t);
    }
    ordem
}

// O nome como o Postgres guarda: até 63 bytes (o resto ele corta, e dois nomes longos colidem)
pub(crate) fn nome_pg(nome: &str) -> String {
    cortar_bytes(nome, 63)
}

// O começo do texto com até `max` bytes, sem partir caractere
fn cortar_bytes(nome: &str, max: usize) -> String {
    let mut fim = nome.len().min(max);
    while !nome.is_char_boundary(fim) {
        fim -= 1;
    }
    nome[..fim].to_string()
}

// MySQL 3152: campo JSON não tem índice nem único direto; saem, avisados
fn sem_indice_em_json(diagrama: &Diagrama) -> (Option<Diagrama>, Vec<String>) {
    let mut d = diagrama.clone();
    let mut avisos = Vec::new();
    for t in d.tabelas.iter_mut().filter(|t| !t.view) {
        let json: Vec<String> = t
            .colunas
            .iter()
            .filter(|c| {
                traduzir_tipo(&c.tipo, &c.padrao, Dialeto::Mysql)
                    .0
                    .eq_ignore_ascii_case("JSON")
            })
            .map(|c| c.nome.clone())
            .collect();
        if json.is_empty() {
            continue;
        }
        for c in t
            .colunas
            .iter_mut()
            .filter(|c| c.unico && json.contains(&c.nome))
        {
            c.unico = false;
            avisos.push(format!(
                "{}.{}: o único em campo JSON não vai para o MySQL (erro 3152: só por campo gerado)",
                t.nome, c.nome
            ));
        }
        let nome_tabela = t.nome.clone();
        t.indices.retain(|i| {
            let fica = !i.colunas.iter().any(|c| json.contains(c));
            if !fica {
                avisos.push(format!(
                    "{nome_tabela}: o índice {} usa campo JSON e não vai para o MySQL (erro 3152: só por campo gerado)",
                    i.nome
                ));
            }
            fica
        });
    }
    if avisos.is_empty() {
        (None, avisos)
    } else {
        (Some(d), avisos)
    }
}

// Os índices, únicos e EXCLUDE com nome repetido no mesmo schema (ou com o nome de uma
// tabela), renomeados para `tabela_nome` (com número se ainda repetir), avisados
fn indices_com_nome_unico(
    diagrama: &Diagrama,
    dialeto: Dialeto,
) -> (Option<Diagrama>, Vec<String>) {
    if dialeto == Dialeto::Mysql {
        return sem_indice_em_json(diagrama);
    }
    if dialeto != Dialeto::Postgres {
        return (None, Vec::new());
    }
    let mut d = diagrama.clone();
    let mut avisos = Vec::new();
    let mut usados: std::collections::BTreeMap<String, std::collections::BTreeSet<String>> =
        Default::default();
    for t in &d.tabelas {
        usados
            .entry(t.schema.clone())
            .or_default()
            .insert(nome_pg(&t.nome));
    }
    for t in d.tabelas.iter_mut().filter(|t| !t.view) {
        let do_schema = usados.entry(t.schema.clone()).or_default();
        // A PK sem nome é `tabela_pkey`
        if t.colunas.iter().any(|c| c.pk) {
            do_schema.insert(nome_pg(&format!("{}_pkey", t.nome)));
        }
        let tabela = t.nome.clone();
        let nomes = t
            .indices
            .iter_mut()
            .map(|i| &mut i.nome)
            .chain(t.exclusoes.iter_mut().map(|x| &mut x.nome));
        for nome in nomes {
            if !do_schema.contains(&nome_pg(nome)) {
                do_schema.insert(nome_pg(nome));
                continue;
            }
            let base = nome_pg(&format!("{tabela}_{nome}"));
            let mut novo = base.clone();
            let mut n = 1;
            while do_schema.contains(&novo) {
                n += 1;
                let sufixo = format!("_{n}");
                novo = format!("{}{sufixo}", cortar_bytes(&base, 63 - sufixo.len()));
            }
            avisos.push(format!(
                "{tabela}.{nome}: no Postgres o nome de índice é único no schema e este se repete; sai como {tabela}.{novo}"
            ));
            do_schema.insert(novo.clone());
            *nome = novo;
        }
    }
    if avisos.is_empty() {
        (None, avisos)
    } else {
        (Some(d), avisos)
    }
}

// Os campos com espaço no fim, sem ele (no MySQL), com as FKs e os índices acompanhando
fn campos_sem_espaco_no_fim(
    diagrama: &Diagrama,
    dialeto: Dialeto,
) -> (Option<Diagrama>, Vec<(String, String, String)>) {
    let precisa = dialeto == Dialeto::Mysql
        && diagrama
            .tabelas
            .iter()
            .any(|t| t.colunas.iter().any(|c| c.nome != c.nome.trim_end()));
    if !precisa {
        return (None, Vec::new());
    }
    let mut d = diagrama.clone();
    let mut renomeados = Vec::new();
    for t in &mut d.tabelas {
        let id = t.id();
        let usados: std::collections::BTreeSet<String> =
            t.colunas.iter().map(|c| c.nome.to_lowercase()).collect();
        let mut trocas = Vec::new();
        for c in &mut t.colunas {
            if c.nome == c.nome.trim_end() {
                continue;
            }
            let mut novo = c.nome.trim_end().to_string();
            while novo.is_empty() || usados.contains(&novo.to_lowercase()) {
                novo.push('_');
            }
            trocas.push((c.nome.clone(), novo.clone()));
            renomeados.push((t.nome.clone(), c.nome.clone(), novo.clone()));
            c.nome = novo;
        }
        for (de, para) in &trocas {
            for i in &mut t.indices {
                for c in &mut i.colunas {
                    if c == de {
                        *c = para.clone();
                    }
                }
            }
            // O nome entre aspas nas expressões (CHECK, campo calculado): o novo
            let citado = |n: &str| format!("\"{}\"", n.replace('"', "\"\""));
            let (velho, novo) = (citado(de), citado(para));
            for r in &mut t.regras {
                r.expressao = r.expressao.replace(&velho, &novo);
            }
            for c in &mut t.colunas {
                c.gerada = c.gerada.replace(&velho, &novo);
            }
            for l in &mut d.ligacoes {
                for (lado, cols) in [(&l.de, &mut l.de_colunas), (&l.para, &mut l.para_colunas)] {
                    if *lado == id {
                        for c in cols.iter_mut() {
                            if c == de {
                                *c = para.clone();
                            }
                        }
                    }
                }
            }
        }
    }
    (Some(d), renomeados)
}

// MySQL: o campo de texto longo (text, citext, varchar sem tamanho) que está numa FK, dos
// dois lados, ou na PK de uma tabela que uma FK referencia: VARCHAR(255) (o MySQL não aceita
// TEXT na chave de FK, erro 1170); avisado
fn chaves_de_texto_em_varchar(
    diagrama: &Diagrama,
    dialeto: Dialeto,
) -> (Option<Diagrama>, Vec<String>) {
    if dialeto != Dialeto::Mysql || diagrama.origem == "mysql" {
        return (None, Vec::new());
    }
    let mut alvo: std::collections::BTreeSet<(String, String)> = Default::default();
    for l in &diagrama.ligacoes {
        for c in &l.de_colunas {
            alvo.insert((l.de.clone(), c.clone()));
        }
        for c in &l.para_colunas {
            alvo.insert((l.para.clone(), c.clone()));
        }
        // A FK sem campos do outro lado aponta para a PK
        if l.para_colunas.is_empty()
            && let Some(t) = diagrama.tabelas.iter().find(|t| t.tem_id(&l.para))
        {
            for c in t.colunas.iter().filter(|c| c.pk) {
                alvo.insert((l.para.clone(), c.nome.clone()));
            }
        }
    }
    let longo = |c: &Coluna| {
        tipo_do_usuario(diagrama, &c.tipo).is_none()
            && texto_longo(&traduzir_tipo(&c.tipo, &c.padrao, Dialeto::Mysql).0)
            && !c.tipo.to_lowercase().contains("bytea")
    };
    let precisa = diagrama.tabelas.iter().any(|t| {
        t.colunas
            .iter()
            .any(|c| alvo.contains(&(t.id(), c.nome.clone())) && longo(c))
    });
    if !precisa {
        return (None, Vec::new());
    }
    let mut d = diagrama.clone();
    let mut avisos = Vec::new();
    for t in &mut d.tabelas {
        let id = t.id();
        for c in &mut t.colunas {
            if alvo.contains(&(id.clone(), c.nome.clone())) && longo(c) {
                avisos.push(format!(
                    "{}.{}: {} vira VARCHAR(255) por estar numa FK (o MySQL não aceita TEXT na chave da FK); valores maiores que 255 caracteres não cabem",
                    t.nome, c.nome, c.tipo
                ));
                let collate = seguro::separar_collate(&c.tipo).1;
                c.tipo = match collate {
                    Some(col) => format!("varchar(255) COLLATE {col}"),
                    None => "varchar(255)".into(),
                };
            }
        }
    }
    (Some(d), avisos)
}

// MySQL: tabela e índice com espaço (ou quebra de linha) no fim do nome saem sem ele, com as
// referências (FK, partição, herança) acompanhando; avisados
fn tabelas_sem_espaco_no_fim(
    diagrama: &Diagrama,
    dialeto: Dialeto,
) -> (Option<Diagrama>, Vec<String>) {
    let precisa = dialeto == Dialeto::Mysql
        && diagrama.tabelas.iter().any(|t| {
            t.nome != t.nome.trim_end() || t.indices.iter().any(|i| i.nome != i.nome.trim_end())
        });
    if !precisa {
        return (None, Vec::new());
    }
    let mut d = diagrama.clone();
    let mut avisos = Vec::new();
    let mut usados: std::collections::BTreeSet<String> =
        d.tabelas.iter().map(|t| t.id().to_lowercase()).collect();
    let mut trocas: Vec<(String, String)> = Vec::new();
    for t in &mut d.tabelas {
        for i in t.indices.iter_mut().filter(|i| i.nome != i.nome.trim_end()) {
            let novo = format!("{}_", i.nome.trim_end());
            avisos.push(format!(
                "{}: o índice {} tem espaço no fim do nome, que o MySQL não aceita; sai como {novo}",
                t.nome, i.nome
            ));
            i.nome = novo;
        }
        if t.nome == t.nome.trim_end() {
            continue;
        }
        let antigo = t.id();
        let mut novo = t.nome.trim_end().to_string();
        loop {
            let candidato = if t.schema.is_empty() {
                novo.clone()
            } else {
                format!("{}.{novo}", t.schema)
            };
            if !novo.is_empty() && !usados.contains(&candidato.to_lowercase()) {
                break;
            }
            novo.push('_');
        }
        avisos.push(format!(
            "{}: o MySQL não aceita nome de tabela com espaço no fim; sai como {novo}",
            t.nome
        ));
        t.nome = novo;
        usados.insert(t.id().to_lowercase());
        trocas.push((antigo, t.id()));
    }
    for (de, para) in &trocas {
        for l in &mut d.ligacoes {
            if l.de == *de {
                l.de = para.clone();
            }
            if l.para == *de {
                l.para = para.clone();
            }
        }
        for t in &mut d.tabelas {
            if t.particao_de == *de {
                t.particao_de = para.clone();
            }
            for h in &mut t.herda {
                if h == de {
                    *h = para.clone();
                }
            }
        }
    }
    (Some(d), avisos)
}

// Os comentários do corpo do script que nenhum aviso do topo cobre (pelo objeto: a tabela.campo
// da linha, o nome do CHECK, do índice, do domínio ou da FK), cada um como um aviso
// As palavras da linha, com o nome entre aspas (que pode ter espaço) numa palavra só
fn palavras_com_aspas(l: &str) -> Vec<String> {
    let mut saida = Vec::new();
    let mut atual = String::new();
    let mut dentro: Option<char> = None;
    let mut chars = l.chars().peekable();
    while let Some(ch) = chars.next() {
        match dentro {
            Some(q) if ch == q => {
                atual.push(ch);
                if chars.peek() == Some(&q) {
                    atual.push(chars.next().unwrap_or(q));
                } else {
                    dentro = None;
                }
            }
            Some(_) => atual.push(ch),
            None if ch == '"' || ch == '`' => {
                dentro = Some(ch);
                atual.push(ch);
            }
            None if ch.is_whitespace() => {
                if !atual.is_empty() {
                    saida.push(std::mem::take(&mut atual));
                }
            }
            None => atual.push(ch),
        }
    }
    if !atual.is_empty() {
        saida.push(atual);
    }
    saida
}

fn comentarios_sem_aviso(corpo: &str, perdas: &std::collections::BTreeSet<String>) -> Vec<String> {
    // O último nome de `schema.tabela` (com aspas, o ponto de dentro não conta), sem as aspas
    let nome_limpo = |t: &str| -> String {
        let t = t.trim_end_matches(['(', ',', ';']);
        let mut ultimo_inicio = 0;
        let mut dentro: Option<char> = None;
        let cs: Vec<(usize, char)> = t.char_indices().collect();
        let mut k = 0;
        while k < cs.len() {
            let (i, ch) = cs[k];
            match dentro {
                Some(q) if ch == q => {
                    if cs.get(k + 1).map(|x| x.1) == Some(q) {
                        k += 1;
                    } else {
                        dentro = None;
                    }
                }
                Some(_) => {}
                None if ch == '"' || ch == '`' => dentro = Some(ch),
                None if ch == '.' => ultimo_inicio = i + 1,
                None => {}
            }
            k += 1;
        }
        let ultimo = &t[ultimo_inicio..];
        if let Some(d) = ultimo.strip_prefix('"').and_then(|x| x.strip_suffix('"')) {
            d.replace("\"\"", "\"")
        } else if let Some(d) = ultimo.strip_prefix('`').and_then(|x| x.strip_suffix('`')) {
            d.replace("``", "`")
        } else {
            ultimo.to_string()
        }
    };
    let mut tabela = String::new();
    let mut saida = Vec::new();
    for linha in corpo.lines() {
        let l = linha.trim_start();
        if let Some(resto) = l.strip_prefix("CREATE TABLE ") {
            tabela = nome_limpo(
                palavras_com_aspas(resto)
                    .first()
                    .map(String::as_str)
                    .unwrap_or(""),
            );
        }
        let (objeto, texto) = if let Some(resto) = l.strip_prefix("-- ") {
            if resto.starts_with("Comando recusado") {
                continue;
            }
            let p = palavras_com_aspas(resto);
            (
                nome_limpo(p.get(1).map(String::as_str).unwrap_or("")),
                resto.to_string(),
            )
        } else if let (Some(a), Some(b)) = {
            // O `/*` dentro de um texto ('...') é dado, não um comentário do gerador
            let m = textos_em_branco(l);
            (m.find("/*"), m.rfind("*/"))
        } {
            if b < a + 2 {
                continue;
            }
            let texto = l[a + 2..b].trim().to_string();
            let p = palavras_com_aspas(l);
            let objeto = if l.starts_with("ALTER TABLE") {
                nome_limpo(p.get(5).map(String::as_str).unwrap_or(""))
            } else {
                format!(
                    "{tabela}.{}",
                    nome_limpo(p.first().map(String::as_str).unwrap_or(""))
                )
            };
            (objeto, texto)
        } else {
            continue;
        };
        if objeto.is_empty() || perdas.iter().any(|p| p.contains(&objeto)) {
            continue;
        }
        let mut aviso = format!("{objeto}: {texto}");
        if aviso.chars().count() > 200 {
            aviso = aviso.chars().take(200).collect::<String>() + "…";
        }
        saida.push(aviso);
    }
    saida
}

/// Quantos avisos o topo do script tem (as linhas `--   …` antes do primeiro comando): o que
/// mudou ou ficou de fora, para a tela não dizer só "salvo".
pub fn avisos(sql: &str) -> usize {
    sql.lines()
        .take_while(|l| l.trim().is_empty() || l.starts_with("--"))
        .filter(|l| l.starts_with("--   "))
        .count()
}

// Defesa em profundidade: cada comando do script é lido de novo e tem de ser exatamente um,
// dos que o DDL gera (CREATE, COMMENT, ALTER TABLE ADD CONSTRAINT, o setval); o que não for
// vira comentário
fn conferir_script(sql: &str, dialeto: Dialeto) -> (String, Vec<String>) {
    let mut recusados = Vec::new();
    let mut saida = String::with_capacity(sql.len());
    let mut fim = 0;
    for (i, f) in seguro::dividir_em(sql, dialeto) {
        saida.push_str(&sql[fim..i]);
        let comando = &sql[i..f];
        match seguro::comando(comando, dialeto) {
            Ok(()) => saida.push_str(comando),
            Err(motivo) => {
                recusados.push(resumo_do_comando(comando));
                saida.push_str(&format!(
                    "-- Comando recusado na conferência de segurança ({}): {}",
                    seguro::comentario(&motivo),
                    seguro::comentario(comando)
                ))
            }
        }
        fim = f;
    }
    saida.push_str(&sql[fim..]);
    (saida, recusados)
}

// O começo de um comando recusado, para o aviso (as primeiras palavras, sem quebra)
fn resumo_do_comando(comando: &str) -> String {
    let palavras: Vec<&str> = comando.split_whitespace().take(6).collect();
    seguro::comentario(&palavras.join(" "))
}

/// O que a geração consulta: o diagrama, o dialeto e os nomes das tabelas no destino.
struct Contexto<'a> {
    diagrama: &'a Diagrama,
    dialeto: Dialeto,
    nomes: &'a Nomes,
    /// As conversões com perda (só MySQL), para o aviso no topo do script.
    perdas: std::cell::RefCell<std::collections::BTreeSet<String>>,
    /// As sequências que já receberam o setval (a compartilhada por duas tabelas, uma vez só).
    setvals: std::cell::RefCell<std::collections::BTreeSet<String>>,
}

impl Contexto<'_> {
    // O dialeto de onde o diagrama veio (o catálogo lido, o .sql importado), quando se sabe
    fn origem(&self) -> Option<Dialeto> {
        match self.diagrama.origem.as_str() {
            "mysql" => Some(Dialeto::Mysql),
            "postgres" => Some(Dialeto::Postgres),
            _ => None,
        }
    }

    // O CREATE TABLE de uma tabela, com CHECK, comentários (inline no MySQL, COMMENT ON no
    // Postgres) e os índices depois
    fn criar_tabela(&self, tabela: &Tabela) -> String {
        let dialeto = self.dialeto;
        let nome = self.nomes.de(tabela);
        // InnoDB: no máximo 1017 colunas por tabela (erro 1117); a tabela não sai, avisada
        if dialeto == Dialeto::Mysql && !tabela.view && tabela.colunas.len() > 1017 {
            self.perdas.borrow_mut().insert(format!(
                "{}: a tabela não foi criada: tem {} colunas e o InnoDB aceita no máximo 1017 (erro 1117); divida a tabela",
                tabela.nome,
                tabela.colunas.len()
            ));
            return format!(
                "-- {} NÃO criada: {} colunas passam do limite de 1017 do InnoDB\n\n",
                seguro::comentario(&tabela.nome),
                tabela.colunas.len()
            );
        }
        // Os nomes que passam de 63 bytes no Postgres: encurtados com resumo, avisado
        if dialeto == Dialeto::Postgres {
            for c in tabela.colunas.iter().filter(|c| c.nome.len() > 63) {
                self.perdas.borrow_mut().insert(format!(
                    "{}.{}: o nome passa de 63 bytes (o limite do Postgres) e vira {}.{}",
                    tabela.nome,
                    c.nome,
                    tabela.nome,
                    nome_curto_pg(&c.nome)
                ));
            }
            let nomes = std::iter::once(&tabela.nome)
                .chain(tabela.indices.iter().map(|i| &i.nome))
                .chain(tabela.regras.iter().map(|r| &r.nome));
            for n in nomes.filter(|n| n.len() > 63) {
                self.perdas.borrow_mut().insert(format!(
                    "{}: o nome {n} passa de 63 bytes (o limite do Postgres) e vira {}",
                    tabela.nome,
                    nome_curto_pg(n)
                ));
            }
        }
        // E os que passam de 64 caracteres no MySQL, do mesmo jeito
        if dialeto == Dialeto::Mysql {
            let nomes = std::iter::once(&tabela.nome)
                .chain(tabela.colunas.iter().map(|c| &c.nome))
                .chain(tabela.indices.iter().map(|i| &i.nome))
                .chain(tabela.regras.iter().map(|r| &r.nome));
            for n in nomes.filter(|n| n.chars().count() > 64) {
                self.perdas.borrow_mut().insert(format!(
                    "{}: o nome {n} passa de 64 caracteres (o limite do MySQL) e vira {}",
                    nome_curto_my(&tabela.nome),
                    nome_curto_my(n)
                ));
            }
        }
        // A partição: no Postgres, PARTITION OF a mãe; no MySQL as partições ficam na mãe
        if !tabela.particao_de.is_empty() {
            let mae = self.diagrama.tabela(&tabela.particao_de);
            let motivo = match (dialeto, mae) {
                (Dialeto::Mysql, _) => Err("no MySQL as partições ficam na própria tabela e o particionamento do Postgres não é convertido".to_string()),
                (_, None) => Err(format!("a tabela-mãe {} não está no diagrama", tabela.particao_de)),
                (_, Some(m)) if m.particao.is_empty() => Err(format!("a tabela-mãe {} não é particionada", m.nome)),
                (_, Some(m)) => seguro::limites_particao(&tabela.limites).map(|l| (m, l)),
            };
            return match motivo {
                Ok((mae, limites)) => {
                    let mut sql = format!(
                        "CREATE {}TABLE {nome} PARTITION OF {} {limites};\n",
                        if tabela.unlogged { "UNLOGGED " } else { "" },
                        self.nomes.de(mae)
                    );
                    if !tabela.comentario.is_empty() {
                        sql.push_str(&format!(
                            "COMMENT ON TABLE {nome} IS {};\n",
                            texto(&tabela.comentario)
                        ));
                    }
                    // A partição tem os próprios GRANT, RLS e comentários
                    sql.push_str(&self.depois_da_tabela(tabela, &nome));
                    sql
                }
                Err(e) => {
                    self.perdas
                        .borrow_mut()
                        .insert(format!("{}: a partição não foi gerada ({e})", tabela.nome));
                    format!(
                        "-- Partição {} não gerada ({})\n",
                        seguro::comentario(&tabela.nome),
                        seguro::comentario(&e)
                    )
                }
            };
        }
        let mut linhas: Vec<String> = Vec::new();
        let mut depois: Vec<String> = Vec::new();
        // INHERITS no Postgres: os campos e os CHECK da mãe vêm dela (a filha só declara os
        // próprios); no MySQL a herança não existe e tudo é copiado
        let maes: Vec<&Tabela> = tabela
            .herda
            .iter()
            .filter_map(|m| self.diagrama.tabela(m))
            .collect();
        let herda =
            dialeto == Dialeto::Postgres && !maes.is_empty() && maes.len() == tabela.herda.len();
        if !tabela.herda.is_empty() && !herda {
            self.perdas.borrow_mut().insert(if dialeto == Dialeto::Mysql {
                format!(
                    "{}: herdava de {} (INHERITS); o MySQL não tem herança e os campos saem copiados",
                    tabela.nome,
                    tabela.herda.join(", ")
                )
            } else {
                format!(
                    "{}: herdava de {} (INHERITS), mas a mãe não está no diagrama; os campos saem copiados",
                    tabela.nome,
                    tabela.herda.join(", ")
                )
            });
        }
        for c in tabela.colunas.iter().filter(|c| !(herda && c.herdada)) {
            let (linha, unico_a_parte) = self.coluna(tabela, c);
            linhas.push(format!("    {linha}"));
            if unico_a_parte {
                self.perdas.borrow_mut().insert(format!("{}.{}: o UNIQUE de um TEXT vira o índice uq_{}_{} com prefixo (255), que faz o único valer só para os 255 primeiros caracteres", tabela.nome, c.nome, tabela.nome, c.nome));
                depois.push(format!(
                    "    UNIQUE KEY {} ({}(255))",
                    ident(&format!("uq_{}_{}", tabela.nome, c.nome), dialeto),
                    ident(&c.nome, dialeto)
                ));
            }
        }
        // PK em TEXT/BLOB no MySQL: com prefixo (erro 1170 sem ele)
        let pks: Vec<String> = tabela
            .colunas
            .iter()
            .filter(|c| c.pk)
            .map(|c| {
                let longo = dialeto == Dialeto::Mysql && texto_longo(&self.tipo(tabela, c).0);
                if longo {
                    self.perdas.borrow_mut().insert(format!("{}.{}: o prefixo (255) faz a chave/único valer só para os 255 primeiros caracteres", tabela.nome, c.nome));
                }
                if longo { format!("{}(255)", ident(&c.nome, dialeto)) } else { ident(&c.nome, dialeto) }
            })
            .collect();
        if !pks.is_empty() {
            // O nome da PK que não é o padrão (no MySQL ela é sempre PRIMARY)
            if !tabela.pk_nome.is_empty() && dialeto == Dialeto::Postgres {
                linhas.push(format!(
                    "    CONSTRAINT {} PRIMARY KEY ({})",
                    ident(&tabela.pk_nome, dialeto),
                    pks.join(", ")
                ));
            } else {
                linhas.push(format!("    PRIMARY KEY ({})", pks.join(", ")));
            }
        }
        // MySQL 1075: o AUTO_INCREMENT que não é o primeiro da chave precisa ser o primeiro de
        // um índice já no CREATE TABLE (o CREATE INDEX depois chega tarde)
        let mut indice_dentro: Option<String> = None;
        if dialeto == Dialeto::Mysql {
            let primeiro_pk = tabela.colunas.iter().find(|c| c.pk).map(|c| c.nome.clone());
            let auto = tabela.colunas.iter().find(|c| {
                c.pk && c.gerada.trim().is_empty()
                    && (self.tipo(tabela, c).1 || !c.identidade.is_empty())
                    && Some(&c.nome) != primeiro_pk.as_ref()
            });
            if let Some(a) = auto {
                let existente = tabela
                    .indices
                    .iter()
                    .find(|i| !i.restricao && i.colunas.first() == Some(&a.nome));
                let linha = existente.and_then(|i| {
                    let criar = self.indice(tabela, i);
                    let resto = criar.strip_prefix("CREATE ")?.strip_suffix(";\n")?;
                    let (unico, resto) = match resto.strip_prefix("UNIQUE ") {
                        Some(r) => ("UNIQUE ", r),
                        None => ("", resto),
                    };
                    let resto = resto
                        .strip_prefix("INDEX ")?
                        .strip_prefix(&ident(&i.nome, dialeto))?
                        .strip_prefix(" ON ")?
                        .strip_prefix(&self.nomes.de(tabela))?
                        .strip_prefix(' ')?;
                    resto
                        .starts_with('(')
                        .then(|| format!("    {unico}KEY {} {resto}", ident(&i.nome, dialeto)))
                });
                match (linha, existente) {
                    (Some(l), Some(i)) => {
                        linhas.push(l);
                        indice_dentro = Some(i.nome.clone());
                    }
                    _ => {
                        let nome_ix = format!("ix_{}_{}", tabela.nome, a.nome);
                        self.perdas.borrow_mut().insert(format!(
                            "{}.{}: o AUTO_INCREMENT fora da primeira posição da chave ganhou o índice {nome_ix} (o MySQL exige, erro 1075)",
                            tabela.nome, a.nome
                        ));
                        linhas.push(format!(
                            "    KEY {} ({})",
                            ident(&nome_ix, dialeto),
                            ident(&a.nome, dialeto)
                        ));
                    }
                }
            }
        }
        linhas.extend(depois);
        // Os únicos com nome (de vários campos, ou com o nome que veio do banco)
        for i in tabela.indices.iter().filter(|i| i.restricao) {
            let campos: Vec<String> = i
                .colunas
                .iter()
                .filter(|c| tabela.coluna(c).is_some())
                .map(|c| {
                    let longo = dialeto == Dialeto::Mysql && tabela.coluna(c).is_some_and(|k| texto_longo(&self.tipo(tabela, k).0));
                    if longo {
                        self.perdas.borrow_mut().insert(format!("{}.{}: o prefixo (255) faz o único {} valer só para os 255 primeiros caracteres", tabela.nome, c, i.nome));
                        format!("{}(255)", ident(c, dialeto))
                    } else {
                        ident(c, dialeto)
                    }
                })
                .collect();
            if campos.len() == i.colunas.len()
                && !campos.is_empty()
                && i.invisivel
                && dialeto == Dialeto::Mysql
            {
                linhas.push(format!(
                    "    UNIQUE KEY {} ({}) INVISIBLE",
                    ident(&i.nome, dialeto),
                    campos.join(", ")
                ));
            } else if campos.len() == i.colunas.len() && !campos.is_empty() {
                if i.invisivel {
                    self.perdas.borrow_mut().insert(format!(
                        "{}: o único {} era INVISIBLE no MySQL; o Postgres não tem e ele fica visível",
                        tabela.nome, i.nome
                    ));
                }
                linhas.push(format!(
                    "    CONSTRAINT {} UNIQUE ({})",
                    ident(&i.nome, dialeto),
                    campos.join(", ")
                ));
            } else {
                self.perdas.borrow_mut().insert(format!(
                    "{}: o único {} usa campos que não estão na tabela e não foi gerado",
                    tabela.nome, i.nome
                ));
            }
        }
        // EXCLUDE: só o Postgres tem; a definição é conferida (campos, operadores, o método)
        for x in &tabela.exclusoes {
            if dialeto == Dialeto::Mysql {
                self.perdas.borrow_mut().insert(format!(
                    "{}: a restrição {} ({}) não existe no MySQL e ficou de fora",
                    tabela.nome, x.nome, x.expressao
                ));
                continue;
            }
            let campos: Vec<String> = tabela.colunas.iter().map(|c| c.nome.clone()).collect();
            match seguro::exclusao(&x.expressao, &campos) {
                Ok(def) => linhas.push(format!("    CONSTRAINT {} {def}", ident(&x.nome, dialeto))),
                Err(e) => {
                    self.perdas.borrow_mut().insert(format!(
                        "{}: a restrição {} não foi gerada ({e})",
                        tabela.nome, x.nome
                    ));
                }
            }
        }
        let mut avisos = Vec::new();
        let mut nao_validadas = Vec::new();
        // No MySQL, o CHECK do domínio vira um CHECK no campo (VALUE → o nome do campo)
        let mut regras: Vec<Regra> = tabela
            .regras
            .iter()
            .filter(|r| !(herda && r.herdada))
            .cloned()
            .collect();
        // O CHECK que veio do domínio: o nome do CHECK → o aviso (que diz se ele foi mantido)
        let mut do_dominio: std::collections::BTreeMap<String, String> = Default::default();
        if dialeto == Dialeto::Mysql {
            for c in &tabela.colunas {
                // A cadeia inteira (domínio sobre domínio): o CHECK de cada nível
                let cadeia = cadeia_de_dominio(self.diagrama, &c.tipo);
                let Some(base) = cadeia.last().map(|t| t.base.clone()) else {
                    continue;
                };
                let base_mysql = traduzir_tipo(&base, "", Dialeto::Mysql).0;
                for t in &cadeia {
                    let partes = seguro::regras_dominio(&t.regra, Dialeto::Postgres)
                        .unwrap_or_else(|_| {
                            if t.regra.trim().is_empty() {
                                Vec::new()
                            } else {
                                vec![t.regra.trim().to_string()]
                            }
                        });
                    let varias = partes.len() > 1;
                    for (k, regra) in partes.iter().enumerate() {
                        let expressao = regra
                            .trim()
                            .strip_prefix("CHECK")
                            .unwrap_or(regra.trim())
                            .trim();
                        let expressao = trocar_palavra(
                            expressao,
                            "VALUE",
                            &format!("\"{}\"", c.nome.replace('"', "\"\"")),
                        );
                        let nome = if varias {
                            format!("{}_{}_{}_{}", tabela.nome, c.nome, t.nome, k + 1)
                        } else {
                            format!("{}_{}_{}", tabela.nome, c.nome, t.nome)
                        };
                        do_dominio.insert(
                            nome.clone(),
                            format!(
                                "{}.{}: o domínio {} vira {base_mysql} (o tipo base {base})",
                                tabela.nome, c.nome, t.nome
                            ),
                        );
                        regras.push(Regra {
                            nome,
                            expressao,
                            ..Default::default()
                        });
                    }
                }
            }
        }
        // MySQL: o nome do CHECK é único no banco inteiro; o herdado (copiado da mãe) leva o
        // nome da filha na frente
        if dialeto == Dialeto::Mysql {
            for r in regras.iter_mut().filter(|r| r.herdada) {
                let novo = format!("{}_{}", tabela.nome, r.nome);
                self.perdas.borrow_mut().insert(format!(
                    "{}.{}: no MySQL o nome do CHECK é único no banco; o herdado sai como {}.{novo}",
                    tabela.nome, r.nome, tabela.nome
                ));
                r.nome = novo;
            }
        }
        // MySQL 3823: um CHECK não pode usar campo de FK com ação (CASCADE, SET NULL...)
        let com_acao: Vec<&String> = self
            .diagrama
            .ligacoes
            .iter()
            .filter(|l| {
                !l.inferida
                    && tabela.tem_id(&l.de)
                    && [&l.ao_excluir, &l.ao_atualizar].iter().any(|a| {
                        !a.trim().is_empty()
                            && !a.eq_ignore_ascii_case("NO ACTION")
                            && !a.eq_ignore_ascii_case("RESTRICT")
                    })
            })
            .flat_map(|l| l.de_colunas.iter())
            .collect();
        let campos: Vec<String> = tabela.colunas.iter().map(|c| c.nome.clone()).collect();
        // MySQL 3818: um CHECK não pode usar o campo AUTO_INCREMENT
        let autos: Vec<&String> = tabela
            .colunas
            .iter()
            .filter(|c| {
                (self.tipo(tabela, c).1 || !c.identidade.is_empty()) && c.gerada.trim().is_empty()
            })
            .map(|c| &c.nome)
            .collect();
        for r in &regras {
            let bloqueia = com_acao.iter().find(|c| usa_campo(&r.expressao, c));
            let auto = autos.iter().find(|c| usa_campo(&r.expressao, c));
            // A regra é lida e reescrita (a do Postgres direto; a do MySQL depois de traduzida)
            let expressao = match dialeto {
                // Do MySQL: traduzida pela árvore (REGEXP, CASE com 0/1, INTERVAL...)
                Dialeto::Postgres if self.origem() == Some(Dialeto::Mysql) => traducao::traduzir(&r.expressao, Dialeto::Mysql, dialeto, tabela, traducao::Uso::Check)
                    .and_then(|e| seguro::expressao(&e, dialeto, seguro::Uso::Campos(&campos))),
                // `x = ANY ((ARRAY[...])::text[])` (o IN como o Postgres guarda) volta a IN: senão
                // o Postgres o guarda de outro jeito ao reler
                Dialeto::Postgres if r.expressao.to_uppercase().contains("ANY") => traducao::traduzir(&r.expressao, dialeto, dialeto, tabela, traducao::Uso::Check)
                    .and_then(|e| seguro::expressao(&e, dialeto, seguro::Uso::Campos(&campos)))
                    .or_else(|_| seguro::expressao(&r.expressao, dialeto, seguro::Uso::Campos(&campos))),
                Dialeto::Postgres => seguro::expressao(&r.expressao, dialeto, seguro::Uso::Campos(&campos)),
                Dialeto::Mysql if bloqueia.is_some() => Err(format!("o campo {} é de uma FK com ação; o MySQL recusa, erro 3823", bloqueia.unwrap())),
                Dialeto::Mysql if auto.is_some() => Err(format!("usa {}, que é AUTO_INCREMENT; o MySQL recusa, erro 3818", auto.unwrap())),
                // Do Postgres: só pela tradução da árvore (o que ela não conhece fica de fora)
                Dialeto::Mysql if self.origem() != Some(Dialeto::Mysql) => seguro::expressao(&r.expressao, Dialeto::Postgres, seguro::Uso::Campos(&campos))
                    .and_then(|_| traducao::traduzir(&r.expressao, Dialeto::Postgres, dialeto, tabela, traducao::Uso::Check))
                    .and_then(|e| seguro::expressao(&e, dialeto, seguro::Uso::Campos(&campos))),
                Dialeto::Mysql => seguro::expressao(&r.expressao, Dialeto::Postgres, seguro::Uso::Campos(&campos))
                    .and_then(|e| if seguro::tem_divisao(&e) { Err("tem divisão: no Postgres int / int corta as casas e no MySQL o / dá decimal; reescreva com DIV ou com cast".into()) } else { Ok(e) })
                    .and_then(|_| expressao_mysql(&r.expressao).ok_or_else(|| "usa o que o MySQL não tem".to_string()))
                    .and_then(|e| seguro::expressao(&e, dialeto, seguro::Uso::Campos(&campos)))
                    // Do próprio MySQL: a função nativa de lá (LOCATE, INSTR...) vale, conferida
                    // pelas regras do MySQL
                    .or_else(|e| {
                        if self.origem() == Some(Dialeto::Mysql) {
                            expressao_mysql(&r.expressao)
                                .ok_or(e)
                                .and_then(|x| seguro::expressao(&x, dialeto, seguro::Uso::Campos(&campos)))
                        } else {
                            Err(e)
                        }
                    }),
            };
            if let Some(base) = do_dominio.get(&r.nome) {
                self.perdas.borrow_mut().insert(match &expressao {
                    Ok(_) => format!("{base} com o CHECK {} (o MySQL não tem domínio)", r.nome),
                    Err(motivo) => format!(
                        "{base} SEM o CHECK do domínio (o MySQL não tem domínio e o CHECK não converte: {motivo})"
                    ),
                });
            }
            match expressao {
                // NOT VALID só no ALTER TABLE (depois do CREATE)
                Ok(e) if r.nao_validada && dialeto == Dialeto::Postgres => {
                    nao_validadas.push(format!(
                        "ALTER TABLE {nome} ADD CONSTRAINT {} CHECK ({e}) NOT VALID;\n",
                        ident(&r.nome, dialeto)
                    ))
                }
                Ok(e) => {
                    if r.nao_validada {
                        self.perdas.borrow_mut().insert(format!(
                            "{}: o CHECK {} era NOT VALID e no MySQL sai validado",
                            tabela.nome, r.nome
                        ));
                    }
                    linhas.push(format!(
                        "    CONSTRAINT {} CHECK ({e})",
                        ident(&r.nome, dialeto)
                    ))
                }
                Err(motivo) => avisos.push(format!(
                    "-- CHECK {} {} ({}): {}\n",
                    seguro::comentario(&r.nome),
                    if dialeto == Dialeto::Mysql {
                        "não convertido para o MySQL"
                    } else {
                        "não gerado"
                    },
                    seguro::comentario(&motivo),
                    seguro::comentario(&r.expressao)
                )),
            }
        }
        let unlogged = if tabela.unlogged {
            if dialeto == Dialeto::Postgres {
                "UNLOGGED "
            } else {
                self.perdas.borrow_mut().insert(format!(
                    "{}: era UNLOGGED; o MySQL não tem (sai como tabela comum)",
                    tabela.nome
                ));
                ""
            }
        } else {
            ""
        };
        let mut sql = format!("CREATE {unlogged}TABLE {nome} (\n{}\n)", linhas.join(",\n"));
        if herda {
            let nomes_maes: Vec<String> = maes.iter().map(|m| self.nomes.de(m)).collect();
            sql.push_str(&format!(" INHERITS ({})", nomes_maes.join(", ")));
        }
        let campos_da_tabela: Vec<String> = tabela.colunas.iter().map(|c| c.nome.clone()).collect();
        let mut particao_mysql = None;
        if !tabela.particao.is_empty() {
            let de_mysql = self.origem() == Some(Dialeto::Mysql);
            let r = match (dialeto, de_mysql) {
                (Dialeto::Postgres, false) => {
                    seguro::chave_particao(&tabela.particao, &campos_da_tabela).map(|k| {
                        sql.push_str(&format!(" PARTITION BY {k}"));
                    })
                }
                (Dialeto::Mysql, true) => {
                    seguro::particao_mysql(&tabela.particao, Some(&campos_da_tabela)).map(|k| {
                        particao_mysql = Some(k);
                    })
                }
                (Dialeto::Mysql, false) => {
                    Err("o particionamento do Postgres não é convertido para o MySQL".into())
                }
                (Dialeto::Postgres, true) => {
                    Err("o particionamento do MySQL não é convertido para o Postgres".into())
                }
            };
            if let Err(e) = r {
                self.perdas.borrow_mut().insert(format!(
                    "{}: era particionada ({}) e sai sem partições ({e})",
                    tabela.nome, tabela.particao
                ));
            }
        }
        // MySQL: o AUTO_INCREMENT da tabela começa no START (ou depois do último id usado); o
        // passo é do servidor inteiro (auto_increment_increment), então só avisa
        if dialeto == Dialeto::Mysql {
            if let Some(c) = tabela
                .colunas
                .iter()
                .find(|c| c.pk && !c.identidade.is_empty() && c.gerada.trim().is_empty())
            {
                let proximo = proximo_valor(c);
                if proximo.is_some_and(|n| n > 1) {
                    sql.push_str(&format!(" AUTO_INCREMENT = {}", proximo.unwrap()));
                }
                if c.seq_passo.is_some_and(|p| p != 1) {
                    self.perdas.borrow_mut().insert(format!("{}.{}: INCREMENT BY {} não existe por tabela no MySQL (é o auto_increment_increment do servidor); ficou de 1 em 1", tabela.nome, c.nome, c.seq_passo.unwrap()));
                }
                // O que a sequência tem e o AUTO_INCREMENT não
                let mut sem: Vec<String> = Vec::new();
                if let Some(n) = c.seq_min {
                    sem.push(format!("MINVALUE {n}"));
                }
                if let Some(n) = c.seq_max {
                    sem.push(format!("MAXVALUE {n}"));
                }
                if let Some(n) = c.seq_cache {
                    sem.push(format!("CACHE {n}"));
                }
                if c.seq_ciclo {
                    sem.push("CYCLE".into());
                }
                if !sem.is_empty() {
                    self.perdas.borrow_mut().insert(format!("{}.{}: a identidade tinha {}, que o AUTO_INCREMENT do MySQL não tem; sai sem isso", tabela.nome, c.nome, sem.join(", ")));
                }
                if let Some(n) = c.seq_inicio.filter(|&n| n < 1) {
                    self.perdas.borrow_mut().insert(format!("{}.{}: a identidade começava em {n}; o AUTO_INCREMENT do MySQL só conta de 1 para cima e começa em 1", tabela.nome, c.nome));
                }
            }
        }
        // ENGINE e charset da tabela do MySQL: ficam no MySQL; no Postgres, o aviso
        if dialeto == Dialeto::Mysql {
            if !tabela.motor.is_empty() {
                match seguro::nome_simples(&tabela.motor) {
                    Ok(m) => sql.push_str(&format!(" ENGINE = {m}")),
                    Err(e) => {
                        self.perdas.borrow_mut().insert(format!(
                            "{}: o ENGINE {} foi recusado ({e}); a tabela sai InnoDB",
                            tabela.nome, tabela.motor
                        ));
                    }
                }
            }
            for (rotulo, v) in [
                ("DEFAULT CHARSET", &tabela.charset),
                ("COLLATE", &tabela.collation),
            ] {
                if v.is_empty() {
                    continue;
                }
                match seguro::nome_simples(v) {
                    Ok(n) => sql.push_str(&format!(" {rotulo} = {n}")),
                    Err(e) => {
                        self.perdas.borrow_mut().insert(format!(
                            "{}: o {rotulo} {v} foi recusado ({e}); a tabela sai utf8mb4",
                            tabela.nome
                        ));
                    }
                }
            }
        } else {
            let mut opcoes = Vec::new();
            if !tabela.motor.is_empty() {
                opcoes.push(format!("ENGINE={}", tabela.motor));
            }
            if !tabela.charset.is_empty() {
                opcoes.push(format!("CHARSET={}", tabela.charset));
            }
            if !tabela.collation.is_empty() {
                opcoes.push(format!("COLLATE={}", tabela.collation));
            }
            if !opcoes.is_empty() {
                self.perdas.borrow_mut().insert(format!(
                    "{}: {} do MySQL não vão para o Postgres (lá o armazenamento e a codificação são do banco)",
                    tabela.nome,
                    opcoes.join(", ")
                ));
            }
        }
        if dialeto == Dialeto::Mysql && !tabela.comentario.is_empty() {
            sql.push_str(&format!(" COMMENT = {}", texto_mysql(&tabela.comentario)));
        }
        if let Some(p) = particao_mysql {
            sql.push(' ');
            sql.push_str(&p);
        }
        sql.push_str(";\n");
        for a in nao_validadas {
            sql.push_str(&a);
        }
        if dialeto == Dialeto::Postgres {
            if !tabela.comentario.is_empty() {
                sql.push_str(&format!(
                    "COMMENT ON TABLE {nome} IS {};\n",
                    texto(&tabela.comentario)
                ));
            }
            for c in tabela.colunas.iter().filter(|c| !c.comentario.is_empty()) {
                sql.push_str(&format!(
                    "COMMENT ON COLUMN {nome}.{} IS {};\n",
                    ident(&c.nome, dialeto),
                    texto(&c.comentario)
                ));
            }
        }
        // Postgres: a identidade continua depois do último id usado (não colide com os dados)
        if dialeto == Dialeto::Postgres {
            for c in &tabela.colunas {
                if let (Some(nome), Some(atual)) = (sequencia_propria(tabela, c), c.seq_atual)
                    && self.setvals.borrow_mut().insert(nome.to_lowercase())
                {
                    sql.push_str(&format!("SELECT setval({}, {atual});\n", texto(&nome)));
                }
            }
            for c in tabela
                .colunas
                .iter()
                .filter(|c| !c.identidade.is_empty() && c.gerada.trim().is_empty())
            {
                // setval com o último usado: o próximo nextval é ele mais o passo (tabela vazia,
                // com o último abaixo do início: nada, a sequência começa do início)
                // (a que desce: o último abaixo do início)
                let desce = c.seq_passo.is_some_and(|p| p < 0);
                if let Some(atual) = c.seq_atual.filter(|&a| {
                    let inicio = c.seq_inicio.unwrap_or(if desce { -1 } else { 1 });
                    if desce { a <= inicio } else { a >= inicio }
                }) {
                    sql.push_str(&format!(
                        "SELECT setval(pg_get_serial_sequence({}, {}), {atual});\n",
                        texto(&nome),
                        texto(&c.nome)
                    ));
                }
            }
        }
        for a in avisos {
            sql.push_str(&a);
        }
        for i in tabela
            .indices
            .iter()
            .filter(|i| !i.restricao && indice_dentro.as_ref() != Some(&i.nome))
        {
            sql.push_str(&self.indice(tabela, i));
        }
        sql.push_str(&self.depois_da_tabela(tabela, &nome));
        sql
    }

    // O que vem depois do CREATE TABLE no Postgres: STORAGE/COMPRESSION, comentários de índice
    // e de restrição, segurança por linha e políticas, privilégios. No MySQL, avisos
    fn depois_da_tabela(&self, tabela: &Tabela, nome: &str) -> String {
        let dialeto = self.dialeto;
        let mut sql = String::new();
        let perda = |p: String| {
            self.perdas.borrow_mut().insert(p);
        };
        for c in &tabela.colunas {
            for (o_que, valor) in [
                ("STORAGE", &c.armazenamento),
                ("COMPRESSION", &c.compressao),
            ] {
                if valor.is_empty() {
                    continue;
                }
                let valido = match o_que {
                    "STORAGE" => ["PLAIN", "EXTERNAL", "EXTENDED", "MAIN"]
                        .contains(&valor.to_uppercase().as_str()),
                    _ => ["pglz", "lz4"].contains(&valor.to_lowercase().as_str()),
                };
                if dialeto == Dialeto::Mysql {
                    perda(format!(
                        "{}.{}: o {o_que} {valor} do Postgres não existe no MySQL",
                        tabela.nome, c.nome
                    ));
                } else if !valido {
                    perda(format!(
                        "{}.{}: {o_que} {valor} desconhecido, não foi gerado",
                        tabela.nome, c.nome
                    ));
                } else {
                    let valor = if o_que == "STORAGE" {
                        valor.to_uppercase()
                    } else {
                        valor.to_lowercase()
                    };
                    sql.push_str(&format!(
                        "ALTER TABLE ONLY {nome} ALTER COLUMN {} SET {o_que} {valor};\n",
                        ident(&c.nome, dialeto)
                    ));
                }
            }
        }
        // Comentários de índice e de restrição (a PK sem nome é `tabela_pkey`)
        let pk_padrao = nome_pg(&format!("{}_pkey", tabela.nome));
        let mut comentarios: Vec<(bool, &str, &str)> = Vec::new();
        if tabela.colunas.iter().any(|c| c.pk) {
            let pk = if tabela.pk_nome.is_empty() {
                pk_padrao.as_str()
            } else {
                tabela.pk_nome.as_str()
            };
            comentarios.push((false, pk, &tabela.pk_comentario));
        }
        for i in &tabela.indices {
            comentarios.push((!i.restricao, &i.nome, &i.comentario));
        }
        for r in tabela.regras.iter().chain(&tabela.exclusoes) {
            comentarios.push((false, &r.nome, &r.comentario));
        }
        for (indice, alvo, comentario) in comentarios.into_iter().filter(|c| !c.2.is_empty()) {
            if dialeto == Dialeto::Mysql {
                perda(format!(
                    "{}: o comentário de {alvo} não vai para o MySQL",
                    tabela.nome
                ));
            } else if indice {
                sql.push_str(&format!(
                    "COMMENT ON INDEX {} IS {};\n",
                    nome_qualificado(&tabela.schema, alvo, dialeto),
                    texto(comentario)
                ));
            } else {
                sql.push_str(&format!(
                    "COMMENT ON CONSTRAINT {} ON {nome} IS {};\n",
                    ident(alvo, dialeto),
                    texto(comentario)
                ));
            }
        }
        // Segurança por linha: ligada, forçada e as políticas
        if tabela.rls || tabela.rls_forcada || !tabela.politicas.is_empty() {
            if dialeto == Dialeto::Mysql {
                let nomes: Vec<&str> = tabela.politicas.iter().map(|p| p.nome.as_str()).collect();
                perda(format!(
                    "{}: a segurança por linha (RLS{}) não existe no MySQL; a tabela fica sem essa proteção",
                    tabela.nome,
                    if nomes.is_empty() {
                        String::new()
                    } else {
                        format!(", políticas {}", nomes.join(", "))
                    }
                ));
            } else {
                if tabela.rls {
                    sql.push_str(&format!("ALTER TABLE {nome} ENABLE ROW LEVEL SECURITY;\n"));
                }
                if tabela.rls_forcada {
                    sql.push_str(&format!("ALTER TABLE {nome} FORCE ROW LEVEL SECURITY;\n"));
                }
                for p in &tabela.politicas {
                    match self.politica(tabela, nome, p) {
                        Ok(linha) => sql.push_str(&linha),
                        Err(e) => perda(format!(
                            "{}: a política {} não foi gerada ({e}); sem ela a segurança por linha recusa tudo",
                            tabela.nome, p.nome
                        )),
                    }
                }
            }
        }
        // Privilégios dados a outros papéis
        if !tabela.privilegios.is_empty() {
            if dialeto == Dialeto::Mysql {
                let papeis: std::collections::BTreeSet<&str> = tabela
                    .privilegios
                    .iter()
                    .map(|p| p.papel.as_str())
                    .collect();
                perda(format!(
                    "{}: os privilégios (GRANT) para {} não vão para o MySQL (lá os usuários e a sintaxe são outros)",
                    tabela.nome,
                    papeis.into_iter().collect::<Vec<_>>().join(", ")
                ));
            } else {
                let papeis: std::collections::BTreeSet<&str> = tabela
                    .privilegios
                    .iter()
                    .map(|p| p.papel.as_str())
                    .filter(|p| !p.eq_ignore_ascii_case("PUBLIC"))
                    .collect();
                if !papeis.is_empty() {
                    perda(format!(
                        "{}: os privilégios (GRANT) exigem no destino os papéis {}; para papel que não existir lá, o GRANT fica de fora (WARNING no script)",
                        tabela.nome,
                        papeis.into_iter().collect::<Vec<_>>().join(", ")
                    ));
                }
                for p in &tabela.privilegios {
                    let privilegio = p.privilegio.to_uppercase();
                    if ![
                        "SELECT",
                        "INSERT",
                        "UPDATE",
                        "DELETE",
                        "TRUNCATE",
                        "REFERENCES",
                        "TRIGGER",
                    ]
                    .contains(&privilegio.as_str())
                    {
                        perda(format!(
                            "{}: o privilégio {} para {} não foi gerado",
                            tabela.nome, p.privilegio, p.papel
                        ));
                        continue;
                    }
                    let campo = if p.coluna.is_empty() {
                        String::new()
                    } else {
                        format!(" ({})", ident(&p.coluna, dialeto))
                    };
                    let sufixo = if p.repassa { " WITH GRANT OPTION" } else { "" };
                    let prefixo = format!("GRANT {privilegio}{campo} ON TABLE {nome} TO ");
                    if p.papel.eq_ignore_ascii_case("PUBLIC") {
                        sql.push_str(&format!("{prefixo}PUBLIC{sufixo};\n"));
                        continue;
                    }
                    // O papel pode não existir no destino: o bloco só aplica se ele existir
                    match seguro::com_papeis(&prefixo, std::slice::from_ref(&p.papel), sufixo) {
                        Ok(bloco) => {
                            sql.push_str(&bloco);
                            sql.push('\n');
                        }
                        Err(e) => perda(format!(
                            "{}: o privilégio {} para {} não foi gerado ({e})",
                            tabela.nome, p.privilegio, p.papel
                        )),
                    }
                }
            }
        }
        sql
    }

    // CREATE POLICY, com as expressões lidas e reescritas
    fn politica(&self, tabela: &Tabela, nome: &str, p: &Politica) -> Result<String, String> {
        let dialeto = self.dialeto;
        let campos: Vec<String> = tabela.colunas.iter().map(|c| c.nome.clone()).collect();
        let comando = p.comando.to_uppercase();
        if !["ALL", "SELECT", "INSERT", "UPDATE", "DELETE", ""].contains(&comando.as_str()) {
            return Err(format!("comando {} desconhecido", p.comando));
        }
        let mut linha = format!("CREATE POLICY {} ON {nome}", ident(&p.nome, dialeto));
        let mut sufixo = String::new();
        if p.restritiva {
            linha.push_str(" AS RESTRICTIVE");
        }
        if !comando.is_empty() && comando != "ALL" {
            linha.push_str(&format!(" FOR {comando}"));
        }
        let papeis: Vec<String> = p
            .papeis
            .iter()
            .map(|r| match seguro::papel_palavra(r) {
                Some(k) => k.to_string(),
                None => ident(r, dialeto),
            })
            .collect();
        for (palavra, e) in [("USING", &p.usando), ("WITH CHECK", &p.verificacao)] {
            if !e.trim().is_empty() {
                let conhecidas: Vec<(String, String, Vec<String>)> = self
                    .diagrama
                    .tabelas
                    .iter()
                    .map(|t| {
                        (
                            t.schema.clone(),
                            t.nome.clone(),
                            t.colunas.iter().map(|c| c.nome.clone()).collect(),
                        )
                    })
                    .collect();
                let e = seguro::expressao(e, dialeto, seguro::Uso::Politica(&campos, &conhecidas))?;
                sufixo.push_str(&format!(" {palavra} ({e})"));
            }
        }
        if papeis.is_empty() || papeis == ["PUBLIC"] {
            return Ok(format!("{linha}{sufixo};\n"));
        }
        // Só PUBLIC e os papéis da sessão: existem em qualquer destino
        if p.papeis.iter().all(|r| seguro::papel_palavra(r).is_some()) {
            return Ok(format!("{linha} TO {}{sufixo};\n", papeis.join(", ")));
        }
        // Os papéis podem não existir no destino: a política vale para os que existirem
        let _ = papeis;
        self.perdas.borrow_mut().insert(format!(
            "{}: a política {} exige no destino os papéis {}; sem nenhum deles ela fica de fora (WARNING no script), e vale só para os que existirem",
            tabela.nome,
            p.nome,
            p.papeis.join(", ")
        ));
        let papeis_origem: Vec<String> = p
            .papeis
            .iter()
            .map(|r| {
                seguro::papel_palavra(r)
                    .map(str::to_string)
                    .unwrap_or_else(|| r.clone())
            })
            .collect();
        let bloco = seguro::com_papeis(&format!("{linha} TO "), &papeis_origem, &sufixo)?;
        Ok(format!("{bloco}\n"))
    }

    // CREATE INDEX: pelos campos (vale em qualquer dialeto); o de expressão só no Postgres de origem
    fn indice(&self, tabela: &Tabela, i: &Indice) -> String {
        let sql = self.indice_visivel(tabela, i);
        if !i.invisivel {
            return sql;
        }
        if self.dialeto == Dialeto::Postgres {
            self.perdas.borrow_mut().insert(format!(
                "{}: o índice {} era INVISIBLE no MySQL; o Postgres não tem e ele fica visível",
                tabela.nome, i.nome
            ));
            return sql;
        }
        // MySQL: o INVISIBLE no fim do CREATE INDEX (o otimizador não usa)
        match sql.strip_suffix(";\n") {
            Some(c) if c.starts_with("CREATE") => format!("{c} INVISIBLE;\n"),
            _ => sql,
        }
    }

    fn indice_visivel(&self, tabela: &Tabela, i: &Indice) -> String {
        let dialeto = self.dialeto;
        let campos_da_tabela: Vec<String> = tabela.colunas.iter().map(|c| c.nome.clone()).collect();
        let definicao = i.definicao.trim();
        // A definição lida do banco ou do .sql vale no dialeto dela: reconstruída pela árvore,
        // presa à tabela dona, com as expressões e o WHERE conferidos
        let espacial = definicao.to_uppercase().starts_with("CREATE SPATIAL");
        if dialeto == Dialeto::Postgres && espacial && !i.colunas.is_empty() {
            self.perdas.borrow_mut().insert(format!(
                "{}: o índice SPATIAL {} vira GiST no Postgres (confira o tipo: o point do MySQL vira o do Postgres)",
                tabela.nome, i.nome
            ));
            return format!(
                "CREATE INDEX {} ON {} USING gist ({});\n",
                ident(&i.nome, dialeto),
                self.nomes.de(tabela),
                lista(&i.colunas, dialeto)
            );
        }
        // No MySQL, o índice só de campos vai pelos campos (o prefixo do texto longo entra)
        let pelos_campos =
            dialeto == Dialeto::Mysql && !i.colunas.is_empty() && seguro::indice_simples(definicao);
        let reconstruida = if definicao.is_empty() || pelos_campos {
            None
        } else {
            Some(match dialeto {
                // A do MySQL (com crase) passa a aspas duplas antes; o FULLTEXT e o prefixo não
                Dialeto::Postgres => {
                    let texto = if definicao.contains('`') || self.origem() == Some(Dialeto::Mysql)
                    {
                        seguro::indice_mysql_para_pg(definicao)
                    } else {
                        Ok(definicao.to_string())
                    };
                    texto.and_then(|t| {
                        seguro::indice(
                            &t,
                            (&tabela.schema, &tabela.nome),
                            &self.nomes.de(tabela),
                            &ident(&i.nome, dialeto),
                            &campos_da_tabela,
                            dialeto,
                        )
                    })
                }
                Dialeto::Mysql => self
                    .indice_pg_para_mysql(tabela, definicao)
                    .and_then(|definicao| {
                        seguro::indice_mysql(
                            &definicao,
                            &tabela.nome,
                            &self.nomes.de(tabela),
                            &ident(&i.nome, dialeto),
                            &campos_da_tabela,
                        )
                    })
                    .map_err(|e| {
                        // A do Postgres: o aviso diz o que o MySQL não tem
                        if self.origem() == Some(Dialeto::Mysql) || definicao.contains('`') {
                            e
                        } else {
                            seguro::por_que_nao_mysql(definicao)
                        }
                    }),
            })
        };
        let motivo = match reconstruida {
            Some(Ok(def)) => return format!("{def}\n"),
            Some(Err(e)) => Some(e),
            None => None,
        };
        // Sem a definição (ou ela não vale aqui): pelos campos, dizendo o que ficou de fora
        let simples = definicao.is_empty() || seguro::indice_simples(definicao);
        if i.colunas.is_empty()
            || (dialeto == Dialeto::Mysql
                && i.colunas.iter().any(|c| {
                    tabela
                        .coluna(c)
                        .is_some_and(|k| self.tipo(tabela, k).0 == "JSON")
                }))
        {
            let e = motivo.unwrap_or_else(|| "sem campos".into());
            self.perdas.borrow_mut().insert(format!(
                "{}: o índice {} não foi gerado ({e})",
                tabela.nome, i.nome
            ));
            return format!(
                "-- Índice {} não gerado ({}): {}\n",
                seguro::comentario(&i.nome),
                seguro::comentario(&e),
                seguro::comentario(definicao)
            );
        }
        if !simples {
            self.perdas.borrow_mut().insert(format!(
                "{}: o índice {} sai só pelos campos ({}), sem o resto da definição ({})",
                tabela.nome,
                i.nome,
                i.colunas.join(", "),
                motivo.unwrap_or_default()
            ));
        }
        let campos: Vec<String> = i
            .colunas
            .iter()
            .map(|c| {
                let longo = dialeto == Dialeto::Mysql && tabela.coluna(c).is_some_and(|k| texto_longo(&self.tipo(tabela, k).0));
                if longo && i.unico {
                    self.perdas.borrow_mut().insert(format!("{}.{}: o prefixo (255) faz o índice único {} valer só para os 255 primeiros caracteres", tabela.nome, c, i.nome));
                }
                if longo { format!("{}(255)", ident(c, dialeto)) } else { ident(c, dialeto) }
            })
            .collect();
        format!(
            "CREATE {}INDEX {} ON {} ({});\n",
            if i.unico { "UNIQUE " } else { "" },
            ident(&i.nome, dialeto),
            self.nomes.de(tabela),
            campos.join(", ")
        )
    }

    // A definição do Postgres com as expressões traduzidas para o MySQL (o `||` vira CONCAT; o
    // que não tem tradução recusa); a do MySQL passa igual
    fn indice_pg_para_mysql(&self, tabela: &Tabela, definicao: &str) -> Result<String, String> {
        use sqlparser::ast::{Expr, Statement};
        if self.origem() == Some(Dialeto::Mysql) || definicao.contains('`') {
            return Ok(definicao.to_string());
        }
        let Ok(v) = sqlparser::parser::Parser::parse_sql(
            &sqlparser::dialect::PostgreSqlDialect {},
            definicao.trim_end_matches(';'),
        ) else {
            return Ok(definicao.to_string());
        };
        let [Statement::CreateIndex(ci)] = v.as_slice() else {
            return Ok(definicao.to_string());
        };
        // Só campos: vai como veio, a não ser que tenha DESC, NULLS ou classe de operador
        // num índice btree simples (sem WHERE nem INCLUDE), que se reescreve pelos campos
        let com_opcoes = ci.columns.iter().any(|c| {
            c.column.options.sort.is_some()
                || c.column.options.nulls_first.is_some()
                || c.operator_class.is_some()
        });
        let simples = ci.predicate.is_none()
            && ci.include.is_empty()
            && ci
                .using
                .as_ref()
                .is_none_or(|u| u.to_string().eq_ignore_ascii_case("btree"));
        if !ci
            .columns
            .iter()
            .any(|c| !matches!(c.column.expr, Expr::Identifier(_)))
            && !(com_opcoes && simples)
        {
            return Ok(definicao.to_string());
        }
        // O MySQL não indexa expressão que dá TEXT/BLOB (erro 3757)
        if let Some(c) = tabela.colunas.iter().find(|c| {
            texto_longo(&self.tipo(tabela, c).0)
                && ci.columns.iter().any(|k| {
                    !matches!(k.column.expr, Expr::Identifier(_))
                        && usa_campo(&k.column.expr.to_string(), &c.nome)
                })
        }) {
            return Err(format!(
                "a expressão usa {}, que no MySQL é TEXT (erro 3757)",
                c.nome
            ));
        }
        let nada = |_: &str| false;
        let mut itens = Vec::new();
        let mut sem: Vec<String> = Vec::new();
        for c in &ci.columns {
            if let Some(op) = &c.operator_class {
                sem.push(format!("a classe de operador {op}"));
            }
            if let Some(n) = c.column.options.nulls_first {
                sem.push(if n {
                    "NULLS FIRST".into()
                } else {
                    "NULLS LAST".into()
                });
            }
            let texto = match &c.column.expr {
                // O texto longo no MySQL precisa de prefixo
                Expr::Identifier(i)
                    if tabela
                        .coluna(&i.value)
                        .is_some_and(|k| texto_longo(&self.tipo(tabela, k).0)) =>
                {
                    format!("{}(255)", ident(&i.value, Dialeto::Mysql))
                }
                Expr::Identifier(i) => ident(&i.value, Dialeto::Mysql),
                Expr::Nested(e) => format!("({})", gerada_mysql(&e.to_string(), tabela, &nada)?),
                e => format!("({})", gerada_mysql(&e.to_string(), tabela, &nada)?),
            };
            let ordem = match c.column.options.sort {
                Some(sqlparser::ast::OrderBySort::Desc) => " DESC",
                _ => "",
            };
            itens.push(format!("{texto}{ordem}"));
        }
        if !sem.is_empty() {
            sem.dedup();
            self.perdas.borrow_mut().insert(format!(
                "{}: o índice {} sai sem {} (o MySQL não tem)",
                tabela.nome,
                i_nome(ci),
                sem.join(", ")
            ));
        }
        Ok(format!(
            "CREATE {}INDEX {} ON {} ({})",
            if ci.unique { "UNIQUE " } else { "" },
            ident(&i_nome(ci), Dialeto::Mysql),
            ident(&tabela.nome, Dialeto::Mysql),
            itens.join(", ")
        ))
    }

    // Uma linha de campo: nome, tipo, NOT NULL, UNIQUE, DEFAULT (e o comentário no MySQL); e
    // se o UNIQUE vai à parte (texto longo no MySQL precisa de prefixo)
    fn coluna(&self, tabela: &Tabela, c: &Coluna) -> (String, bool) {
        let dialeto = self.dialeto;
        let (tipo, autoincremento) = self.tipo(tabela, c);
        // O tipo só se for exatamente um tipo; senão, texto (e o aviso)
        let tipo = match seguro::tipo(&tipo, dialeto) {
            Ok(t) => t,
            Err(e) => {
                self.perdas.borrow_mut().insert(format!(
                    "{}.{}: o tipo foi recusado ({e}) e ficou texto",
                    tabela.nome, c.nome
                ));
                if dialeto == Dialeto::Mysql {
                    "TEXT".into()
                } else {
                    "text".into()
                }
            }
        };
        let gerada = c.gerada.trim();
        // A identidade do Postgres só vale em smallint/integer/bigint: o bigint unsigned
        // (numeric(20)) da identidade fica bigint, avisado
        let tipo = if dialeto == Dialeto::Postgres
            && !c.identidade.is_empty()
            && gerada.is_empty()
            && tipo.starts_with("numeric")
        {
            self.perdas.borrow_mut().insert(format!(
                "{}.{}: {} da identidade vira bigint (a identidade do Postgres não aceita numeric; valores acima de 9223372036854775807 não cabem)",
                tabela.nome, c.nome, c.tipo
            ));
            "bigint".to_string()
        } else {
            tipo
        };
        let campos: Vec<String> = tabela.colunas.iter().map(|k| k.nome.clone()).collect();
        let autoincremento = (autoincremento || !c.identidade.is_empty()) && gerada.is_empty();
        let mut partes = vec![ident(&c.nome, dialeto), tipo.clone()];
        // Calculada: a expressão vai igual nos dois (a sintaxe é a mesma, STORED)
        if !gerada.is_empty() {
            match dialeto {
                // O Postgres (até o 17) só tem STORED: a VIRTUAL do MySQL vira STORED, com aviso
                Dialeto::Postgres => {
                    // A calculada que usa outra calculada (o MySQL aceita, o Postgres não): a
                    // expressão da outra vai no lugar do nome, avisado
                    let (expandida, usadas) = expandir_geradas(gerada, tabela, 0);
                    if !usadas.is_empty() {
                        self.perdas.borrow_mut().insert(format!(
                            "{}.{}: usa a calculada {}; o Postgres não deixa uma calculada usar outra, e a expressão dela vai no lugar",
                            tabela.nome,
                            c.nome,
                            usadas.join(", ")
                        ));
                    }
                    let gerada = expandida.as_str();
                    let traduzida = if self.origem() == Some(Dialeto::Mysql) {
                        traducao::traduzir(
                            gerada,
                            Dialeto::Mysql,
                            dialeto,
                            tabela,
                            traducao::Uso::Calculada,
                        )
                        .map(|e| {
                            // O -> / ->> dá JSON/texto; o MySQL converte sozinho para o tipo
                            // do campo, o Postgres precisa do cast
                            let t = tipo.to_lowercase();
                            let texto_ou_json = ["json", "text", "varchar", "character", "char"]
                                .iter()
                                .any(|p| t.starts_with(p));
                            if e.contains("->") && !texto_ou_json {
                                format!("CAST(({e}) AS {tipo})")
                            } else {
                                e
                            }
                        })
                    } else {
                        Ok(gerada.to_string())
                    };
                    match traduzida
                        .and_then(|g| seguro::expressao(&g, dialeto, seguro::Uso::Campos(&campos)))
                        .and_then(|e| seguro::imutavel_pg(&e).map(|_| e))
                    {
                        Ok(expr) => {
                            partes.push(format!("GENERATED ALWAYS AS ({expr}) STORED"));
                            if c.gerada_virtual {
                                partes.push(
                                    "/* era VIRTUAL na origem: no Postgres fica STORED */".into(),
                                );
                            }
                        }
                        Err(motivo) => {
                            self.perdas.borrow_mut().insert(format!(
                                "{}.{}: a coluna calculada virou campo comum ({motivo})",
                                tabela.nome, c.nome
                            ));
                            partes.push(format!(
                                "/* calculada recusada ({}): {} */",
                                seguro::comentario(&motivo),
                                seguro::comentario(gerada)
                            ))
                        }
                    }
                }
                // Só o conjunto seguro é traduzido; o resto vira campo comum, nunca uma
                // expressão que o MySQL leria diferente
                Dialeto::Mysql => {
                    let auto = |nome: &str| {
                        tabela.coluna(nome).is_some_and(|k| {
                            k.gerada.trim().is_empty()
                                && (self.tipo(tabela, k).1 || !k.identidade.is_empty())
                        })
                    };
                    // Do próprio MySQL: vai como veio (conferida); do Postgres, só o que traduz
                    // (o que o tradutor não traduz, do próprio MySQL, vai como veio)
                    let traduzida = seguro::expressao(
                        gerada,
                        self.origem().unwrap_or(Dialeto::Postgres),
                        seguro::Uso::Campos(&campos),
                    )
                    .and_then(|_| {
                        if tabela
                            .colunas
                            .iter()
                            .any(|k| auto(&k.nome) && usa_campo(gerada, &k.nome))
                        {
                            return Err(
                                "usa o campo AUTO_INCREMENT; o MySQL recusa, erro 3109".to_string()
                            );
                        }
                        // Do MySQL: relida e reescrita com os nomes entre crases
                        if self.origem() == Some(Dialeto::Mysql) {
                            return traducao::traduzir(
                                gerada,
                                Dialeto::Mysql,
                                dialeto,
                                tabela,
                                traducao::Uso::Calculada,
                            )
                            .or_else(|_| gerada_mysql(gerada, tabela, &auto));
                        }
                        traducao::traduzir(
                            gerada,
                            Dialeto::Postgres,
                            dialeto,
                            tabela,
                            traducao::Uso::Calculada,
                        )
                        .or_else(|_| gerada_mysql(gerada, tabela, &auto))
                    })
                    .and_then(|e| seguro::expressao(&e, dialeto, seguro::Uso::Campos(&campos)))
                    .or_else(|e| {
                        if self.origem() == Some(Dialeto::Mysql) {
                            seguro::expressao(gerada, dialeto, seguro::Uso::Campos(&campos))
                        } else {
                            Err(e)
                        }
                    });
                    match traduzida {
                        Ok(expr) => {
                            // O numeric sem casas do Postgres vira DECIMAL(65,30): a calculada que
                            // o usa (num texto, por exemplo) sai com as 30 casas
                            for k in tabela.colunas.iter().filter(|k| {
                                let t = k.tipo.trim().to_lowercase();
                                (t == "numeric" || t == "decimal") && usa_campo(gerada, &k.nome)
                            }) {
                                self.perdas.borrow_mut().insert(format!(
                                    "{}.{}: a calculada usa {}, numeric sem limite de casas que vira DECIMAL(65,30); o valor pode sair com as 30 casas",
                                    tabela.nome, c.nome, k.nome
                                ));
                            }
                            partes.push(format!(
                                "GENERATED ALWAYS AS ({expr}) {}",
                                if c.gerada_virtual {
                                    "VIRTUAL"
                                } else {
                                    "STORED"
                                }
                            ))
                        }
                        Err(motivo) => {
                            partes.push(format!(
                                "/* calculada na origem: {} — recalcular no app */",
                                seguro::comentario(gerada)
                            ));
                            self.perdas.borrow_mut().insert(format!("{}.{}: a coluna calculada virou campo comum ({motivo}); recalcule no app", tabela.nome, c.nome));
                        }
                    }
                }
            }
        }
        if dialeto == Dialeto::Postgres
            && !c.identidade.is_empty()
            && gerada.is_empty()
            && !tipo.contains("serial")
        {
            let modo = if c.identidade.eq_ignore_ascii_case("BY DEFAULT") {
                "BY DEFAULT"
            } else {
                "ALWAYS"
            };
            let mut opcoes = Vec::new();
            if let Some(n) = c.seq_inicio.filter(|&n| n != 1) {
                opcoes.push(format!("START WITH {n}"));
            }
            if let Some(n) = c.seq_passo.filter(|&n| n != 1) {
                opcoes.push(format!("INCREMENT BY {n}"));
            }
            if let Some(n) = c.seq_min {
                opcoes.push(format!("MINVALUE {n}"));
            }
            if let Some(n) = c.seq_max {
                opcoes.push(format!("MAXVALUE {n}"));
            }
            if let Some(n) = c.seq_cache {
                opcoes.push(format!("CACHE {n}"));
            }
            if c.seq_ciclo {
                opcoes.push("CYCLE".into());
            }
            partes.push(if opcoes.is_empty() {
                format!("GENERATED {modo} AS IDENTITY")
            } else {
                format!("GENERATED {modo} AS IDENTITY ({})", opcoes.join(" "))
            });
        }
        if !c.nulo || c.pk {
            partes.push("NOT NULL".into());
        }
        if autoincremento && dialeto == Dialeto::Mysql {
            // O MySQL aceita um só AUTO_INCREMENT por tabela, e ele precisa ser chave (erro 1075)
            let primeira = tabela
                .colunas
                .iter()
                .find(|k| {
                    k.pk && k.gerada.trim().is_empty()
                        && (self.tipo(tabela, k).1 || !k.identidade.is_empty())
                })
                .is_some_and(|k| k.nome == c.nome);
            // O aviso da sequência só quando ela vira mesmo AUTO_INCREMENT
            let propria = sequencia_propria(tabela, c);
            if primeira {
                partes.push("AUTO_INCREMENT".into());
                if let Some(nome) = &propria {
                    self.perdas.borrow_mut().insert(format!(
                        "{}.{}: a sequência {nome} vira AUTO_INCREMENT",
                        tabela.nome, c.nome
                    ));
                }
                if c.identidade.eq_ignore_ascii_case("ALWAYS") {
                    self.perdas.borrow_mut().insert(format!(
                        "{}.{}: GENERATED ALWAYS AS IDENTITY vira AUTO_INCREMENT, que aceita valor informado no INSERT (o ALWAYS recusava)",
                        tabela.nome, c.nome
                    ));
                }
            } else {
                partes.push(format!(
                    "/* era {}: sequência não convertida */",
                    seguro::comentario(c.tipo.trim())
                ));
                self.perdas.borrow_mut().insert(match &propria {
                    Some(nome) => format!(
                        "{}.{}: a sequência {nome} fora da chave vira inteiro sem AUTO_INCREMENT",
                        tabela.nome, c.nome
                    ),
                    None => format!(
                        "{}.{}: {} fora da chave vira inteiro sem AUTO_INCREMENT",
                        tabela.nome,
                        c.nome,
                        c.tipo.trim()
                    ),
                });
            }
        }
        let unico_a_parte = c.unico && !c.pk && dialeto == Dialeto::Mysql && texto_longo(&tipo);
        if c.unico && !c.pk && !unico_a_parte {
            partes.push("UNIQUE".into());
        }
        let padrao = c.padrao.trim();
        if !padrao.is_empty() && !autoincremento && gerada.is_empty() {
            // O default é lido e reescrito; no MySQL, a tradução também é conferida
            let lido =
                seguro::expressao(padrao, Dialeto::Postgres, seguro::Uso::Padrao).or_else(|e| {
                    seguro::expressao(padrao, Dialeto::Mysql, seguro::Uso::Padrao).map_err(|_| e)
                });
            let convertido: Result<Option<String>, String> =
                lido.and_then(|reescrito| match dialeto {
                    Dialeto::Postgres => padrao_postgres(&reescrito, &tipo)
                        .map(|t| {
                            // Expressão do MySQL que passou igual: pela árvore, nunca crua
                            if self.origem() == Some(Dialeto::Mysql) && !literal_simples(&t) && {
                                // Passou igual (fora os parênteses de fora, que o padrao_postgres tira)
                                let mut r = reescrito.trim();
                                while r.starts_with('(') && r.ends_with(')') && parenteses_externos(r) {
                                    r = r[1..r.len() - 1].trim();
                                }
                                t.trim() == r || t.trim() == reescrito.trim()
                            } {
                                traducao::traduzir(&t, Dialeto::Mysql, dialeto, tabela, traducao::Uso::Padrao)
                            } else {
                                Ok(t)
                            }
                        })
                        .transpose()
                        .and_then(|t| t.map(|t| seguro::expressao(&t, dialeto, seguro::Uso::Padrao)).transpose()),
                    // O DEFAULT de enum do Postgres (`'v'::tipo`): o valor, que está no ENUM
                    Dialeto::Mysql if valor_de_enum(self.diagrama, &c.tipo, padrao).is_some() => {
                        let v = valor_de_enum(self.diagrama, &c.tipo, padrao).unwrap_or_default();
                        seguro::expressao(&texto_mysql(&v), dialeto, seguro::Uso::Padrao).map(Some)
                    }
                    Dialeto::Mysql if data_zero(&tirar_casts(padrao)) => Err(
                        "a data zero não vale no MySQL 8 com o sql_mode padrão (NO_ZERO_DATE, NO_ZERO_IN_DATE)".to_string(),
                    ),
                    Dialeto::Mysql if tem_fuso(&c.tipo, &tirar_casts(padrao)) => Err(
                        "o DEFAULT tem fuso horário, que o MySQL não guarda; defina o valor na hora da sessão".to_string(),
                    ),
                    Dialeto::Mysql => {
                        let traduzido = if eh_array(&c.tipo) {
                            padrao_array_mysql(padrao, &c.tipo)
                        } else {
                            // Intervalo e data ± dias: só pela árvore (tirar o cast mudaria o valor)
                            // (e a divisão: no Postgres a de inteiros corta as casas, no MySQL não)
                            let com_intervalo = COM_INTERVALO.as_ref().is_ok_and(|r| r.is_match(&fora_de_texto(padrao)));
                            if com_intervalo {
                                traducao::traduzir(padrao, self.origem().unwrap_or(Dialeto::Postgres), dialeto, tabela, traducao::Uso::Padrao)
                                    .ok()
                                    .map(|e| format!("({e})"))
                            } else {
                            padrao_mysql(padrao, &tipo).or_else(|| {
                                // NaN/infinito: o MySQL não tem (o texto não serve no lugar)
                                let m = tirar_casts(padrao).to_lowercase();
                                // (e as datas especiais 'today', 'epoch'..., que o padrao_mysql já recusou)
                                if ["nan", "infinity", "-infinity", "inf", "-inf", "today", "tomorrow", "yesterday", "epoch"].contains(&m.trim().trim_matches('\'')) {
                                    return None;
                                }
                                traducao::traduzir(padrao, Dialeto::Postgres, dialeto, tabela, traducao::Uso::Padrao)
                                    .ok()
                                    .map(|e| format!("({e})"))
                            })
                            }
                        };
                        traduzido
                            .map(|t| seguro::expressao(&t, dialeto, seguro::Uso::Padrao))
                            .transpose()
                    }
                });
            // O 'now' do Postgres é fixado quando a tabela é criada; o CURRENT_TIMESTAMP do
            // MySQL é a hora de cada gravação
            if dialeto == Dialeto::Mysql
                && tirar_casts(padrao).trim().eq_ignore_ascii_case("'now'")
                && let Ok(Some(p)) = &convertido
                && let Some(vira) = [
                    "CURRENT_TIMESTAMP",
                    "(CURRENT_DATE)",
                    "CURRENT_DATE",
                    "(CURRENT_TIME)",
                    "CURRENT_TIME",
                ]
                .iter()
                .find(|v| p.starts_with(*v))
            {
                let quando = if vira.contains("DATE") {
                    "o dia"
                } else {
                    "a hora"
                };
                self.perdas.borrow_mut().insert(format!(
                    "{}.{}: o DEFAULT 'now' (que o Postgres fixa na criação da tabela) vira {}, {quando} de cada gravação",
                    tabela.nome,
                    c.nome,
                    vira.trim_matches(['(', ')'])
                ));
            }
            match convertido {
                Ok(Some(p))
                    if dialeto == Dialeto::Mysql && padrao_nao_cabe(&tipo, &p).is_some() =>
                {
                    let motivo = padrao_nao_cabe(&tipo, &p).unwrap_or_default();
                    partes.push(format!(
                        "/* DEFAULT {} não cabe no {tipo} */",
                        seguro::comentario(&p)
                    ));
                    self.perdas.borrow_mut().insert(format!(
                        "{}.{}: o DEFAULT foi descartado ({motivo}; o MySQL recusa, erro 1067)",
                        tabela.nome, c.nome
                    ));
                }
                Ok(Some(p)) => partes.push(format!("DEFAULT {p}")),
                Ok(None) if !padrao_e_sequencia(padrao) => {
                    partes.push(format!(
                        "/* DEFAULT {} não convertido */",
                        seguro::comentario(padrao)
                    ));
                    self.perdas.borrow_mut().insert(format!(
                        "{}.{}: DEFAULT {} sem equivalente, ficou sem default",
                        tabela.nome, c.nome, padrao
                    ));
                }
                Ok(None) => {}
                Err(motivo) => {
                    partes.push(format!(
                        "/* DEFAULT recusado ({}): {} */",
                        seguro::comentario(&motivo),
                        seguro::comentario(padrao)
                    ));
                    self.perdas.borrow_mut().insert(format!(
                        "{}.{}: o DEFAULT foi recusado ({motivo})",
                        tabela.nome, c.nome
                    ));
                }
            }
        }
        // ON UPDATE CURRENT_TIMESTAMP: só o MySQL tem (no Postgres seria um trigger)
        if let Some(agora) = ao_atualizar_valido(&c.ao_atualizar) {
            if dialeto == Dialeto::Mysql {
                partes.push(format!("ON UPDATE {agora}"));
            } else {
                self.perdas.borrow_mut().insert(format!(
                    "{}.{}: o ON UPDATE {agora} não existe no Postgres (use um trigger)",
                    tabela.nome, c.nome
                ));
            }
        } else if !c.ao_atualizar.trim().is_empty() {
            self.perdas.borrow_mut().insert(format!(
                "{}.{}: o ON UPDATE {} foi recusado (só CURRENT_TIMESTAMP)",
                tabela.nome,
                c.nome,
                c.ao_atualizar.trim()
            ));
        }
        if !c.srid.is_empty() {
            match (dialeto, c.srid.parse::<u32>()) {
                (Dialeto::Mysql, Ok(n)) => partes.push(format!("SRID {n}")),
                _ => {
                    self.perdas.borrow_mut().insert(format!(
                        "{}.{}: o SRID {} não vai para o {}",
                        tabela.nome,
                        c.nome,
                        c.srid,
                        rotulo(dialeto)
                    ));
                }
            }
        }
        if c.invisivel {
            if dialeto == Dialeto::Mysql {
                partes.push("INVISIBLE".into());
            } else {
                self.perdas.borrow_mut().insert(format!("{}.{}: era INVISIBLE (fora do SELECT *); o Postgres não tem e o campo fica visível", tabela.nome, c.nome));
            }
        }
        if dialeto == Dialeto::Mysql && !c.comentario.is_empty() {
            partes.push(format!("COMMENT {}", texto_mysql(&c.comentario)));
        }
        (partes.join(" "), unico_a_parte)
    }

    // O tipo do campo no destino: enum e domínio do usuário viram o equivalente do dialeto
    fn tipo(&self, tabela: &Tabela, c: &Coluna) -> (String, bool) {
        let texto = c.tipo.trim();
        // O `auto_increment` que a importação do MySQL deixa no tipo não conta para a conferência
        let sem_auto = texto
            .split_whitespace()
            .filter(|p| !p.eq_ignore_ascii_case("auto_increment"))
            .collect::<Vec<_>>()
            .join(" ");
        // O tipo de um JSON ou .sql: só se for exatamente um tipo (nos dois dialetos); senão,
        // texto e o aviso (que diz a verdade sobre o que saiu)
        if !sem_auto.is_empty()
            && seguro::tipo(&sem_auto, Dialeto::Postgres).is_err()
            && seguro::tipo(&sem_auto, Dialeto::Mysql).is_err()
        {
            self.perdas.borrow_mut().insert(format!(
                "{}.{}: o tipo \"{}\" não é um tipo válido e ficou texto",
                tabela.nome, c.nome, texto
            ));
            return (
                if self.dialeto == Dialeto::Mysql {
                    "TEXT".into()
                } else {
                    "text".into()
                },
                false,
            );
        }
        let origem = self.origem();
        // MySQL para MySQL: o tipo vai como veio (unsigned, timestamp, varbinary, COLLATE),
        // conferido; o AUTO_INCREMENT sai do tipo e vira a opção do campo
        if self.dialeto == Dialeto::Mysql && origem == Some(Dialeto::Mysql) {
            if tipo_do_usuario(self.diagrama, &sem_auto).is_none()
                && seguro::tipo(&sem_auto, Dialeto::Mysql).is_ok()
            {
                return (sem_auto, traduzir_tipo(texto, &c.padrao, self.dialeto).1);
            }
        }
        // COLLATE: fica no mesmo dialeto; entre dialetos os nomes de collation são outros
        let (base, collate) = seguro::separar_collate(texto);
        if let Some(col) = collate {
            // No mesmo dialeto o nome da collation vale: fica
            if self.dialeto == Dialeto::Postgres && origem != Some(Dialeto::Mysql)
                || self.dialeto == Dialeto::Mysql && origem == Some(Dialeto::Mysql)
            {
                let sem = Coluna {
                    tipo: base.clone(),
                    ..c.clone()
                };
                let (t, auto) = self.tipo(tabela, &sem);
                return (format!("{t} COLLATE {col}"), auto);
            }
            self.perdas.borrow_mut().insert(format!(
                "{}.{}: o COLLATE {col} não vai para o {} (os nomes de collation são outros)",
                tabela.nome,
                c.nome,
                rotulo(self.dialeto)
            ));
        }
        let bruto = base.as_str();
        // Do MySQL para o Postgres: o que lá tem outro nome ou não existe
        if self.dialeto == Dialeto::Postgres && origem == Some(Dialeto::Mysql) {
            let minusculo = bruto.to_lowercase();
            let raiz = minusculo.split('(').next().unwrap_or("").trim().to_string();
            if minusculo.contains("unsigned") {
                let mut destino = traduzir_tipo(bruto, &c.padrao, Dialeto::Postgres).0;
                // Na identidade o numeric(20) não vale: fica bigint (o campo diz o mesmo)
                if destino.starts_with("numeric")
                    && !c.identidade.is_empty()
                    && c.gerada.trim().is_empty()
                {
                    destino = "bigint".into();
                }
                let cabe = !(raiz == "bigint" && (destino == "bigserial" || destino == "bigint"));
                self.perdas.borrow_mut().insert(if cabe {
                    format!("{}.{}: {bruto} vira {destino} (o Postgres não tem unsigned; o tipo maior guarda toda a faixa, sem a garantia de não negativo)", tabela.nome, c.nome)
                } else {
                    format!("{}.{}: {bruto} vira {destino} (o Postgres não tem unsigned; valores acima de 9223372036854775807 não cabem)", tabela.nome, c.nome)
                });
            }
            let trocado = match raiz.as_str() {
                "timestamp" => Some("timestamp with time zone".to_string()),
                "year" => {
                    self.perdas.borrow_mut().insert(format!(
                        "{}.{}: year vira smallint (o Postgres não tem YEAR; sem a faixa 1901..2155)",
                        tabela.nome, c.nome
                    ));
                    Some("smallint".to_string())
                }
                // O espacial do MySQL sem tipo nativo no Postgres: o geometry é do PostGIS,
                // que o destino pode não ter; vai bytea (o WKB), avisado
                "geometry" | "linestring" | "multipoint" | "multilinestring" | "multipolygon"
                | "geometrycollection" | "geomcollection" => {
                    self.perdas.borrow_mut().insert(format!(
                        "{}.{}: {bruto} vira bytea (o Postgres só tem esse tipo com a extensão PostGIS; com ela instalada, troque por geometry)",
                        tabela.nome, c.nome
                    ));
                    Some("bytea".to_string())
                }
                r if r.starts_with("set") => {
                    self.perdas.borrow_mut().insert(format!(
                        "{}.{}: {bruto} vira text (o Postgres não tem SET)",
                        tabela.nome, c.nome
                    ));
                    Some("text".to_string())
                }
                _ => None,
            };
            if let Some(t) = trocado {
                return (t, false);
            }
        }
        if self.dialeto == Dialeto::Postgres && bruto.to_lowercase().starts_with("enum(") {
            return (
                nome_qualificado(&tabela.schema, &nome_enum_mysql(tabela, c), self.dialeto),
                false,
            );
        }
        if self.dialeto == Dialeto::Mysql {
            if let Some(t) = tipo_do_usuario(self.diagrama, bruto) {
                // Array de enum ou de domínio: JSON, como os outros arrays
                if bruto.ends_with(']') {
                    self.perdas.borrow_mut().insert(format!("{}.{}: {bruto} vira JSON (array guardado como JSON, sem conferir os valores do {})", tabela.nome, c.nome, t.tipo));
                    return ("JSON".into(), false);
                }
                return match t.tipo.as_str() {
                    "composto" => {
                        self.perdas.borrow_mut().insert(format!(
                            "{}.{}: o tipo composto {} vira JSON (o MySQL não tem tipo composto; os campos {} ficam dentro do JSON, sem conferir)",
                            tabela.nome,
                            c.nome,
                            t.nome,
                            t.campos.iter().map(|k| k.nome.as_str()).collect::<Vec<_>>().join(", ")
                        ));
                        ("JSON".into(), false)
                    }
                    "enum" => (
                        {
                            if t.valores
                                .iter()
                                .any(|v| v.chars().any(|c| c as u32 > 0xFFFF))
                            {
                                self.perdas.borrow_mut().insert(format!(
                                    "{}.{}: o enum {} tem caractere fora do básico (emoji); o MySQL guarda, mas o catálogo dele (information_schema) devolve ? no lugar",
                                    tabela.nome, c.nome, t.nome
                                ));
                            }
                            // Valores que só diferem na caixa ('x' e 'X'): o MySQL compara sem
                            // caixa e recusa (erro 1291); com a collation binária são dois
                            let mut vistos = std::collections::BTreeSet::new();
                            let caixa = t.valores.iter().any(|v| !vistos.insert(v.to_lowercase()));
                            format!(
                                "ENUM({}){}",
                                t.valores
                                    .iter()
                                    .map(|v| texto_mysql(v))
                                    .collect::<Vec<_>>()
                                    .join(", "),
                                if caixa { " COLLATE utf8mb4_bin" } else { "" }
                            )
                        },
                        false,
                    ),
                    // O domínio: o tipo base do fim da cadeia (domínio sobre domínio)
                    _ => {
                        let base = cadeia_de_dominio(self.diagrama, bruto)
                            .last()
                            .map(|d| d.base.clone())
                            .unwrap_or_else(|| t.base.clone());
                        traduzir_tipo(&base, &c.padrao, self.dialeto)
                    }
                };
            }
        }
        // tinyint(1) que um CHECK, campo calculado ou índice usa: o boolean do Postgres não
        // compara com 0/1, então fica smallint (com aviso)
        if self.dialeto == Dialeto::Postgres
            && origem != Some(Dialeto::Postgres)
            && traduzir_tipo(bruto, &c.padrao, self.dialeto).0 == "boolean"
            && bruto.to_lowercase().starts_with("tinyint")
            && expressoes_da_tabela(tabela).any(|e| menciona(e, &c.nome))
        {
            self.perdas.borrow_mut().insert(format!(
                "{}.{}: {bruto} vira smallint, não boolean (uma expressão da tabela compara o campo com número)",
                tabela.nome, c.nome
            ));
            return ("smallint".into(), false);
        }
        // A sequência própria fica no Postgres: o campo é o inteiro, com o DEFAULT nextval
        let propria = self.dialeto == Dialeto::Postgres && sequencia_propria(tabela, c).is_some();
        let traduzido = traduzir_tipo(bruto, if propria { "" } else { &c.padrao }, self.dialeto);
        // FLOAT(7,3) do MySQL arredonda para 3 casas ao gravar; o real do Postgres não
        let b = bruto.trim().to_lowercase();
        if self.dialeto == Dialeto::Postgres
            && (b.starts_with("float") || b.starts_with("double") || b.starts_with("real"))
            && b.contains(',')
        {
            self.perdas.borrow_mut().insert(format!(
                "{}.{}: {} vira {} (sem o arredondamento das casas que o MySQL fazia ao gravar)",
                tabela.nome,
                c.nome,
                bruto.trim(),
                traduzido.0
            ));
        }
        if self.dialeto == Dialeto::Mysql {
            if let Some(motivo) = perda_mysql(bruto, &traduzido.0) {
                self.perdas
                    .borrow_mut()
                    .insert(format!("{}.{}: {motivo}", tabela.nome, c.nome));
            }
        }
        traduzido
    }
}

// O nome do CREATE INDEX lido (o diagrama dá o nome de verdade; este só fecha o comando)
fn i_nome(ci: &sqlparser::ast::CreateIndex) -> String {
    ci.name
        .as_ref()
        .map(|n| n.to_string().trim_matches('"').to_string())
        .unwrap_or_else(|| "ix".into())
}

// Por que a tradução para o MySQL perde algo (None quando é equivalente)
fn perda_mysql(original: &str, traduzido: &str) -> Option<String> {
    let t = original.trim().to_lowercase();
    let raiz = t.split('(').next().unwrap_or("").trim();
    let de_para = |explica: &str| Some(format!("{} vira {traduzido} ({explica})", original.trim()));
    match raiz {
        _ if t.contains('[') => de_para("array guardado como JSON"),
        "inet" | "cidr" | "macaddr" | "macaddr8" => {
            de_para("texto, sem a validação e os operadores de rede do Postgres")
        }
        "numeric" | "decimal" if !t.contains('(') => {
            de_para("o numeric do Postgres não tem limite de casas")
        }
        _ if t.starts_with("timestamptz")
            || t.starts_with("timetz")
            || t.contains("with time zone") =>
        {
            de_para("sem o fuso horário: o valor fica na hora da sessão que gravou")
        }
        "interval" => de_para("texto, sem aritmética de datas"),
        "character varying" | "varchar" if !t.contains('(') => {
            de_para("o Postgres não limita o tamanho")
        }
        "money" => de_para("sem a moeda"),
        "numeric" | "decimal"
            if traduzido.starts_with("DECIMAL")
                && !traduzido.ends_with(&t[raiz.len()..].replace(' ', "").to_uppercase()) =>
        {
            de_para(
                "o MySQL aceita até 65 dígitos e 30 casas, sem escala negativa nem escala maior que a precisão",
            )
        }
        "character varying" | "varchar" if traduzido.ends_with("TEXT") => {
            de_para("acima de 16383 caracteres o VARCHAR passa do limite de linha do MySQL")
        }
        _ if traduzido == "TEXT"
            && !matches!(
                raiz,
                "text" | "citext" | "tinytext" | "mediumtext" | "longtext"
            ) =>
        {
            de_para("tipo que o MySQL não tem")
        }
        _ => None,
    }
}

/// Os nomes das tabelas no destino: no MySQL não há schema, e um nome que se repete entre
/// schemas ganha o schema na frente (`vendas_fazenda`).
struct Nomes {
    dialeto: Dialeto,
    por_id: std::collections::BTreeMap<String, String>,
    /// As tabelas que mudaram de nome (id → nome novo), para o aviso no topo do script.
    renomeadas: Vec<(String, String)>,
}

impl Nomes {
    fn novo(tabelas: &[&Tabela], dialeto: Dialeto) -> Nomes {
        let mut por_id = std::collections::BTreeMap::new();
        let mut renomeadas = Vec::new();
        if dialeto == Dialeto::Mysql {
            let mut usados: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
            let mut quantas: std::collections::HashMap<String, usize> = Default::default();
            for t in tabelas {
                *quantas.entry(t.nome.to_ascii_lowercase()).or_default() += 1;
            }
            let repetido = |t: &Tabela| {
                quantas
                    .get(&t.nome.to_ascii_lowercase())
                    .copied()
                    .unwrap_or(0)
                    > 1
            };
            // Primeiro as que ficam com o nome (sem schema ou no schema padrão)
            let padrao =
                |t: &Tabela| t.schema.is_empty() || matches!(t.schema.as_str(), "public" | "dbo");
            let mut ordem: Vec<&&Tabela> = tabelas.iter().collect();
            ordem.sort_by_key(|t| !padrao(t));
            for t in ordem {
                let mut nome =
                    if repetido(t) && !(padrao(t) && !usados.contains(&t.nome.to_lowercase())) {
                        format!("{}_{}", t.schema, t.nome)
                    } else {
                        t.nome.clone()
                    };
                let base = nome.clone();
                let mut n = 2;
                while usados.contains(&nome.to_lowercase()) {
                    nome = format!("{base}_{n}");
                    n += 1;
                }
                usados.insert(nome.to_lowercase());
                if nome != t.nome {
                    renomeadas.push((t.id(), nome.clone()));
                }
                por_id.insert(t.id(), nome);
            }
            renomeadas.sort();
        }
        Nomes {
            dialeto,
            por_id,
            renomeadas,
        }
    }

    // O nome da tabela no DDL (no Postgres, com o schema fora o public)
    fn de(&self, tabela: &Tabela) -> String {
        match self.dialeto {
            Dialeto::Postgres if !tabela.schema.is_empty() && tabela.schema != "public" => {
                nome_qualificado(&tabela.schema, &tabela.nome, self.dialeto)
            }
            Dialeto::Postgres => ident(&tabela.nome, self.dialeto),
            Dialeto::Mysql => ident(
                self.por_id.get(&tabela.id()).unwrap_or(&tabela.nome),
                self.dialeto,
            ),
        }
    }
}

// Os tipos que o Postgres precisa criar: os do usuário e os enums inline vindos do MySQL
fn tipos_postgres(diagrama: &Diagrama) -> Vec<TipoUsuario> {
    let mut tipos = diagrama.tipos.clone();
    for t in diagrama.tabelas.iter().filter(|t| !t.view) {
        for c in &t.colunas {
            let tipo = c.tipo.trim();
            if tipo.to_lowercase().starts_with("enum(") {
                let dentro = &tipo[5..tipo.rfind(')').unwrap_or(tipo.len())];
                tipos.push(TipoUsuario {
                    schema: t.schema.clone(),
                    nome: nome_enum_mysql(t, c),
                    tipo: "enum".into(),
                    // O ENUM do MySQL escreve a barra escapada (`'d\\e'` é d\e)
                    valores: valores_entre_aspas(dentro)
                        .into_iter()
                        .map(|v| sem_escape_mysql(&v))
                        .collect(),
                    ..Default::default()
                });
            }
        }
    }
    tipos
}

// O nome do tipo criado para um ENUM(...) do MySQL
fn nome_enum_mysql(tabela: &Tabela, c: &Coluna) -> String {
    format!("{}_{}", tabela.nome, c.nome)
}

// `'a', 'b'` → [a, b]
// O valor com o escape de barra do MySQL desfeito (`\\` é a barra, `\'` a aspa)
fn sem_escape_mysql(v: &str) -> String {
    let mut saida = String::new();
    let mut chars = v.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => saida.push('\n'),
                Some('t') => saida.push('\t'),
                Some('0') => saida.push('\0'),
                Some(d) => saida.push(d),
                None => saida.push('\\'),
            }
        } else {
            saida.push(c);
        }
    }
    saida
}

fn valores_entre_aspas(texto: &str) -> Vec<String> {
    let mut valores = Vec::new();
    let mut atual = String::new();
    let mut dentro = false;
    let mut chars = texto.chars().peekable();
    while let Some(c) = chars.next() {
        match (dentro, c) {
            (false, '\'') => dentro = true,
            (true, '\'') if chars.peek() == Some(&'\'') => {
                atual.push('\'');
                chars.next();
            }
            (true, '\'') => {
                dentro = false;
                valores.push(std::mem::take(&mut atual));
            }
            (true, c) => atual.push(c),
            _ => {}
        }
    }
    valores
}

// O tipo do usuário pelo nome que aparece no campo (`tipo_animal`, `vendas.tipo_x`, `"Tipo"`)
// Os domínios de um tipo, do próprio ao do fim da cadeia (o `base` do último é o tipo de
// verdade); vazio quando não é domínio
fn cadeia_de_dominio<'a>(diagrama: &'a Diagrama, tipo: &str) -> Vec<&'a TipoUsuario> {
    let mut cadeia: Vec<&TipoUsuario> = Vec::new();
    let mut atual = tipo.to_string();
    while let Some(t) = tipo_do_usuario(diagrama, &atual).filter(|t| t.tipo == "dominio") {
        if cadeia.iter().any(|x| std::ptr::eq(*x, t)) || cadeia.len() > 32 {
            break;
        }
        cadeia.push(t);
        atual = t.base.clone();
    }
    cadeia
}

fn tipo_do_usuario<'a>(diagrama: &'a Diagrama, tipo: &str) -> Option<&'a TipoUsuario> {
    // As partes do nome, com as aspas desfeitas (`"e""q"` é e"q)
    let mut partes = vec![String::new()];
    let mut aspas = false;
    let mut chars = tipo.trim().trim_end_matches("[]").chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if aspas && chars.peek() == Some(&'"') => {
                partes.last_mut()?.push('"');
                chars.next();
            }
            '"' => aspas = !aspas,
            '.' if !aspas => partes.push(String::new()),
            _ => partes.last_mut()?.push(c),
        }
    }
    let nome = partes.pop()?;
    let schema = partes.pop();
    diagrama
        .tipos
        .iter()
        .find(|t| t.nome == nome && schema.as_ref().is_none_or(|s| *s == t.schema))
}
// #endregion

// #region Defaults e expressões no MySQL
// O default no MySQL: sem os casts do Postgres (`'x'::text`), now() vira CURRENT_TIMESTAMP e
// o que não for literal simples vai entre parênteses (default de expressão); em TEXT/BLOB/
// JSON todo default precisa de parênteses
// O (n) do DATETIME(n)/TIMESTAMP(n) do MySQL (0 quando não tem)
fn precisao_mysql(tipo: &str) -> u32 {
    tipo.split_once('(')
        .and_then(|(_, r)| r.split_once(')'))
        .and_then(|(n, _)| n.trim().parse().ok())
        .unwrap_or(0)
}

pub fn padrao_mysql(padrao: &str, tipo_mysql: &str) -> Option<String> {
    let sem_cast = tirar_casts(padrao.trim());
    let mut v = sem_cast.trim().to_string();
    while v.starts_with('(') && v.ends_with(')') && parenteses_externos(&v) {
        v = v[1..v.len() - 1].trim().to_string();
    }
    let minusculo = v.to_lowercase();
    if minusculo.starts_with("nextval(") {
        return None;
    }
    let t = tipo_mysql.to_uppercase();
    let de_hora = ["DATE", "TIME", "DATETIME", "TIMESTAMP"]
        .iter()
        .any(|p| t.starts_with(p));
    let entre_aspas = v.len() >= 2 && v.starts_with('\'') && v.ends_with('\'');
    let dentro = if entre_aspas {
        minusculo[1..minusculo.len() - 1].trim().to_string()
    } else {
        String::new()
    };
    // O boolean do Postgres aceita 't', 'yes', 'on', '1'...; o TINYINT(1) do MySQL só o número
    if entre_aspas && (t == "TINYINT(1)" || t.starts_with("BOOL")) {
        match dentro.as_str() {
            "t" | "true" | "y" | "yes" | "on" | "1" => return Some("1".into()),
            "f" | "false" | "n" | "no" | "of" | "off" | "0" => return Some("0".into()),
            _ => {}
        }
    }
    // As datas especiais do Postgres: 'now' é a hora da gravação; 'epoch' é 1970-01-01 (o
    // TIMESTAMP do MySQL começa um segundo depois); 'today', 'tomorrow' e 'yesterday' são o
    // dia de quando a tabela foi criada, que o MySQL não guarda: ficam sem default
    let v = if entre_aspas && de_hora && dentro == "now" {
        "now()".to_string()
    } else {
        v
    };
    if entre_aspas && de_hora {
        match dentro.as_str() {
            "epoch" if t.starts_with("TIMESTAMP") => return None,
            "epoch" if t.starts_with("DATETIME") => return Some("'1970-01-01 00:00:00'".into()),
            "epoch" if t.starts_with("DATE") => return Some("'1970-01-01'".into()),
            "epoch" => return Some("'00:00:00'".into()),
            "today" | "tomorrow" | "yesterday" => return None,
            _ => {}
        }
    }
    let minusculo = v.to_lowercase();
    let tempo = [
        "now()",
        "current_timestamp",
        "current_timestamp()",
        "localtimestamp",
        "transaction_timestamp()",
        "statement_timestamp()",
        "clock_timestamp()",
    ];
    if tempo.contains(&minusculo.as_str())
        || minusculo == "current_date"
        || minusculo == "current_time"
    {
        // DATE e TIME não aceitam CURRENT_TIMESTAMP: a expressão do próprio tipo; texto não
        // aceita nenhum dos dois: a data vira texto (`now()::text`)
        let de_tempo = ["DATE", "TIME", "DATETIME", "TIMESTAMP"]
            .iter()
            .any(|p| t.starts_with(p))
            || t.starts_with("YEAR");
        if !de_tempo {
            return Some("(CAST(NOW() AS CHAR))".into());
        }
        return Some(if t == "DATE" {
            "(CURRENT_DATE)".into()
        } else if t.starts_with("TIME") && !t.starts_with("TIMESTAMP") {
            "(CURRENT_TIME)".into()
        } else if minusculo == "current_date" {
            "(CURRENT_DATE)".into()
        } else {
            // DATETIME(n) só aceita o CURRENT_TIMESTAMP(n) da mesma precisão (erro 1067)
            match precisao_mysql(&t) {
                0 => "CURRENT_TIMESTAMP".into(),
                n => format!("CURRENT_TIMESTAMP({n})"),
            }
        });
    }
    // CURRENT_TIMESTAMP(3) / now(3) em DATETIME/TIMESTAMP: o literal com a precisão (como o
    // MySQL escreve), não a expressão
    if let Some(n) = minusculo
        .strip_prefix("current_timestamp(")
        .or_else(|| minusculo.strip_prefix("now("))
        .and_then(|r| r.strip_suffix(')'))
        .filter(|n| !n.is_empty() && n.len() <= 1 && n.chars().all(|c| c.is_ascii_digit()))
        && (t.starts_with("DATETIME") || t.starts_with("TIMESTAMP"))
    {
        return Some(format!("CURRENT_TIMESTAMP({n})"));
    }
    if minusculo == "gen_random_uuid()" || minusculo == "uuid_generate_v4()" {
        return Some("(UUID())".into());
    }
    // O MySQL não tem NaN nem infinito
    if matches!(
        minusculo.trim_matches('\''),
        "nan" | "infinity" | "-infinity" | "inf" | "-inf"
    ) {
        return None;
    }
    // bytea '\x00ff' → X'00ff'
    if let Some(hexa) = v.strip_prefix("'\\x").and_then(|r| r.strip_suffix('\'')) {
        if hexa.len() % 2 == 0 && hexa.chars().all(|c| c.is_ascii_hexdigit()) {
            return Some(format!("(X'{hexa}')"));
        }
    }
    // `'a' || 'b'`: no MySQL o || é OU lógico; vira CONCAT (pelo mesmo tradutor da calculada)
    if seguro::tem_concatenacao(&v) {
        return gerada_mysql(&v, &Tabela::default(), &|_| false)
            .ok()
            .map(|e| format!("({e})"));
    }
    // O texto do Postgres tem a barra literal; no MySQL ela escapa, então vai dobrada
    let v = barras_mysql(&v);
    let minusculo = v.to_lowercase();
    let literal = v.starts_with('\'')
        && v.ends_with('\'')
        && v.len() >= 2
        && !v[1..v.len() - 1].replace("''", "").contains('\'')
        || v.parse::<f64>().is_ok()
        // O hexadecimal (X'6162' ou 0x6162) é literal: sem parênteses (senão vira expressão)
        || (minusculo.starts_with("x'") && minusculo.ends_with('\'') && minusculo.len() >= 3
            && minusculo[2..minusculo.len() - 1].chars().all(|c| c.is_ascii_hexdigit()))
        || (minusculo.starts_with("0x") && minusculo.len() > 2
            && minusculo[2..].chars().all(|c| c.is_ascii_hexdigit()))
        // O de bits (b'0101') também
        || (minusculo.starts_with("b'") && minusculo.ends_with('\'') && minusculo.len() >= 3
            && minusculo[2..minusculo.len() - 1].chars().all(|c| c == '0' || c == '1'))
        || matches!(
            minusculo.as_str(),
            "true" | "false" | "null" | "current_date" | "current_time"
        );
    if literal && !texto_longo(tipo_mysql) {
        Some(v)
    } else {
        funcoes_do_mysql(&aspas_mysql(&v)).map(|e| format!("({e})"))
    }
}

/// As funções que o MySQL tem (o resto num DEFAULT do Postgres, como initcap, não vai).
const FUNCOES_MYSQL: &[&str] = &[
    "now",
    "current_timestamp",
    "current_date",
    "current_time",
    "curdate",
    "curtime",
    "utc_timestamp",
    "sysdate",
    "localtimestamp",
    "uuid",
    "coalesce",
    "nullif",
    "ifnull",
    "if",
    "upper",
    "lower",
    "ucase",
    "lcase",
    "length",
    "char_length",
    "character_length",
    "abs",
    "round",
    "floor",
    "ceil",
    "ceiling",
    "truncate",
    "greatest",
    "least",
    "concat",
    "concat_ws",
    "trim",
    "ltrim",
    "rtrim",
    "md5",
    "sha1",
    "sha2",
    "replace",
    "substr",
    "substring",
    "left",
    "right",
    "lpad",
    "rpad",
    "reverse",
    "repeat",
    "power",
    "pow",
    "mod",
    "sign",
    "exp",
    "ln",
    "log",
    "log10",
    "sqrt",
    "ascii",
    "char",
    "hex",
    "unhex",
    "json_object",
    "json_array",
    "json_quote",
    "cast",
    "convert",
    "date",
    "time",
    "year",
    "month",
    "day",
    "date_format",
    "date_add",
    "date_sub",
    "from_unixtime",
    "unix_timestamp",
    "regexp_replace",
    "regexp_like",
    "instr",
    "locate",
    "space",
    "bin",
    "oct",
    "conv",
    "pi",
    "rand",
    "radians",
    "degrees",
    "x",
    "point",
];

// A expressão de DEFAULT para o MySQL: só funções de lá, e o CAST para um tipo que o CAST
// do MySQL aceita (AS TEXT/VARCHAR vira AS CHAR, AS INTEGER vira AS SIGNED); None se não dá
fn funcoes_do_mysql(expr: &str) -> Option<String> {
    use sqlparser::tokenizer::{Token, Tokenizer};
    let fichas = Tokenizer::new(&sqlparser::dialect::MySqlDialect {}, expr)
        .tokenize()
        .ok()?;
    let mut saida = String::new();
    let mut anterior_as = false;
    for (i, f) in fichas.iter().enumerate() {
        let proxima = fichas[i + 1..]
            .iter()
            .find(|t| !matches!(t, Token::Whitespace(_)));
        match f {
            Token::Word(w)
                if w.quote_style.is_none() && proxima == Some(&Token::LParen) && !anterior_as =>
            {
                if !FUNCOES_MYSQL.contains(&w.value.to_lowercase().as_str()) {
                    return None;
                }
                saida.push_str(&w.value);
            }
            Token::Word(w) if w.quote_style.is_none() && anterior_as => {
                let tipo = match w.value.to_lowercase().as_str() {
                    "text" | "varchar" | "character" | "char" | "bpchar" | "citext" => "CHAR",
                    "integer" | "int" | "bigint" | "smallint" | "int4" | "int8" | "int2" => {
                        "SIGNED"
                    }
                    "numeric" | "decimal" => "DECIMAL",
                    "date" => "DATE",
                    "time" => "TIME",
                    "timestamp" | "datetime" => "DATETIME",
                    "json" | "jsonb" => "JSON",
                    "double" | "float" | "real" => "DOUBLE",
                    "binary" | "bytea" => "BINARY",
                    "signed" | "unsigned" => &w.value,
                    _ => return None,
                };
                saida.push_str(tipo);
            }
            // O texto volta como o MySQL lê: aspas dobradas e a barra escapada
            Token::SingleQuotedString(t) => saida.push_str(&seguro::literal(t, Dialeto::Mysql)),
            _ => saida.push_str(&f.to_string()),
        }
        if !matches!(f, Token::Whitespace(_)) {
            anterior_as = matches!(f, Token::Word(w) if w.quote_style.is_none() && w.value.eq_ignore_ascii_case("as"));
        }
    }
    Some(saida)
}

// Uma expressão de CHECK para o MySQL (sem casts e com crases); None se usa o que o MySQL não tem
fn expressao_mysql(expressao: &str) -> Option<String> {
    // O texto do Postgres tem a barra como caractere; no MySQL ela escapa, e vai dobrada
    let e = aspas_mysql(&tirar_casts(&barras_mysql(expressao)));
    let maiusculo = e.to_uppercase();
    if maiusculo.contains("ARRAY[")
        || maiusculo.contains(" ANY ")
        || maiusculo.contains("ANY (")
        || e.contains('~')
        || e.contains("::")
        || maiusculo.contains("ILIKE")
    {
        return None;
    }
    Some(e)
}

// Tira os `::tipo` fora das aspas (o tipo pode ter várias palavras e parênteses)
fn tirar_casts(texto: &str) -> String {
    let chars: Vec<char> = texto.chars().collect();
    let mut saida = String::new();
    let mut i = 0;
    let mut aspas: Option<char> = None;
    while i < chars.len() {
        let c = chars[i];
        match aspas {
            Some(a) => {
                saida.push(c);
                if c == a {
                    aspas = None;
                }
                i += 1;
            }
            None if c == '\'' || c == '"' => {
                aspas = Some(c);
                saida.push(c);
                i += 1;
            }
            None if c == ':' && chars.get(i + 1) == Some(&':') => {
                i += 2;
                // O tipo: palavras (com espaço entre elas), aspas, ponto, (n) e []
                loop {
                    while i < chars.len()
                        && (chars[i].is_alphanumeric() || matches!(chars[i], '_' | '.' | '"'))
                    {
                        i += 1;
                    }
                    if i < chars.len() && chars[i] == '(' {
                        while i < chars.len() && chars[i] != ')' {
                            i += 1;
                        }
                        // (o parêntese sem fechar não passa do fim)
                        i = (i + 1).min(chars.len());
                    }
                    while i + 1 < chars.len() && chars[i] == '[' && chars[i + 1] == ']' {
                        i += 2;
                    }
                    // Mais uma palavra do mesmo tipo (`character varying`, `with time zone`)
                    let resto: String = chars[i..].iter().collect();
                    let proxima = resto
                        .trim_start()
                        .split(|c: char| !c.is_alphanumeric() && c != '_')
                        .next()
                        .unwrap_or("")
                        .to_lowercase();
                    if resto.starts_with(' ')
                        && ["varying", "precision", "with", "without", "time", "zone"]
                            .contains(&proxima.as_str())
                    {
                        i += resto.len() - resto.trim_start().len();
                        continue;
                    }
                    break;
                }
            }
            None => {
                saida.push(c);
                i += 1;
            }
        }
    }
    saida
}

// Troca "nome" (aspas duplas do Postgres) por `nome` fora dos textos
fn aspas_mysql(texto: &str) -> String {
    let mut saida = String::new();
    let mut simples = false;
    let mut nome = false;
    let mut chars = texto.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\'' if !nome => {
                simples = !simples;
                saida.push(c);
            }
            // O nome entre aspas duplas vira nome entre crases: o "" de dentro é uma aspa,
            // e a crase de dentro vai dobrada
            '"' if !simples && nome && chars.peek() == Some(&'"') => {
                chars.next();
                saida.push('"');
            }
            '"' if !simples => {
                nome = !nome;
                saida.push('`');
            }
            '`' if nome => saida.push_str("``"),
            _ => saida.push(c),
        }
    }
    saida
}

// Dobra a barra invertida dentro dos textos entre aspas simples (no MySQL ela escapa)
fn barras_mysql(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    let mut dentro = false;
    for c in texto.chars() {
        if c == '\'' {
            dentro = !dentro;
        }
        if c == '\\' && dentro {
            saida.push('\\');
        }
        saida.push(c);
    }
    saida
}

// O texto inteiro está dentro de um único par de parênteses
fn parenteses_externos(v: &str) -> bool {
    let mut nivel = 0;
    let mut aspas = false;
    for (i, c) in v.char_indices() {
        match c {
            '\'' => aspas = !aspas,
            '(' if !aspas => nivel += 1,
            ')' if !aspas => {
                nivel -= 1;
                if nivel == 0 && i + 1 < v.len() {
                    return false;
                }
            }
            _ => {}
        }
    }
    true
}

// O campo é um array do Postgres
fn eh_array(tipo: &str) -> bool {
    tipo.trim().ends_with(']')
}

// Default de array no MySQL (JSON): '{}' vira '[]'; '{a,b}' vira o array JSON
fn padrao_array_mysql(padrao: &str, tipo: &str) -> Option<String> {
    let v = tirar_casts(padrao.trim());
    let literal = v
        .trim()
        .strip_prefix('\'')?
        .strip_suffix('\'')?
        .replace("''", "'");
    // Array de número: os itens ficam números no JSON
    let base = tipo.trim().to_lowercase();
    let numerico = [
        "int", "smallint", "bigint", "integer", "numeric", "decimal", "real", "double", "float",
    ]
    .iter()
    .any(|n| base.starts_with(n));
    let cs: Vec<char> = literal.trim().chars().collect();
    let mut i = 0;
    let valor = array_pg(&cs, &mut i, numerico)?;
    if i != cs.len() {
        return None;
    }
    Some(format!("('{}')", valor.to_string().replace('\'', "''")))
}

// O literal de array do Postgres (`{{1,2},{3,4}}`, `{"a b",NULL}`) como JSON, com o
// aninhamento; None quando não é um literal bem formado
fn array_pg(cs: &[char], i: &mut usize, numerico: bool) -> Option<serde_json::Value> {
    use serde_json::Value;
    if cs.get(*i) != Some(&'{') {
        return None;
    }
    *i += 1;
    let mut itens = Vec::new();
    loop {
        while cs.get(*i).is_some_and(|c| c.is_whitespace()) {
            *i += 1;
        }
        match cs.get(*i)? {
            '}' if itens.is_empty() => {
                *i += 1;
                return Some(Value::Array(itens));
            }
            '{' => itens.push(array_pg(cs, i, numerico)?),
            '"' => {
                *i += 1;
                let mut t = String::new();
                loop {
                    match cs.get(*i)? {
                        '\\' => {
                            t.push(*cs.get(*i + 1)?);
                            *i += 2;
                        }
                        '"' => {
                            *i += 1;
                            break;
                        }
                        c => {
                            t.push(*c);
                            *i += 1;
                        }
                    }
                }
                itens.push(Value::String(t));
            }
            _ => {
                let ini = *i;
                while cs.get(*i).is_some_and(|c| *c != ',' && *c != '}') {
                    *i += 1;
                }
                let t: String = cs[ini..*i].iter().collect::<String>().trim().to_string();
                itens.push(if t.eq_ignore_ascii_case("null") {
                    Value::Null
                } else if numerico && t.parse::<f64>().is_ok() {
                    serde_json::from_str(&t).ok().unwrap_or(Value::String(t))
                } else {
                    Value::String(t)
                });
            }
        }
        while cs.get(*i).is_some_and(|c| c.is_whitespace()) {
            *i += 1;
        }
        match cs.get(*i)? {
            ',' => *i += 1,
            '}' => {
                *i += 1;
                return Some(Value::Array(itens));
            }
            _ => return None,
        }
    }
}

// nextval/serial: o default não é perdido, vira AUTO_INCREMENT
// (só um `nextval(...)` sozinho e válido: `nextval('x'); drop` não vira serial, e cai no aviso)
// A sequência de um `DEFAULT nextval('nome')` quando não é a que o serial criaria
// (`tabela_campo_seq`): o nome já pronto para o DDL (cada parte um identificador)
// `'valor'::tipo` com o tipo um enum do diagrama e o valor um dos rótulos: o valor
fn valor_de_enum(d: &Diagrama, tipo: &str, padrao: &str) -> Option<String> {
    let t = tipo_do_usuario(d, tipo).filter(|t| t.tipo == "enum")?;
    let resto = padrao.trim().strip_prefix('\'')?;
    let mut v = String::new();
    let mut chars = resto.char_indices().peekable();
    let fim = loop {
        let (i, ch) = chars.next()?;
        if ch == '\'' {
            if chars.peek().map(|x| x.1) == Some('\'') {
                chars.next();
                v.push('\'');
                continue;
            }
            break i + 1;
        }
        v.push(ch);
    };
    let depois = resto[fim..].trim();
    (depois.is_empty() || depois.starts_with("::")).then_some(())?;
    t.valores.contains(&v).then_some(v)
}

// O DEFAULT literal que o tipo do MySQL não comporta: o número com mais dígitos inteiros
// que o DECIMAL(p,s) (ou que nem é um número finito) e o texto maior que o VARCHAR(n)/CHAR(n)
fn padrao_nao_cabe(tipo: &str, padrao: &str) -> Option<String> {
    let t = tipo.trim().to_uppercase();
    let v = padrao.trim();
    let sem_aspas = v
        .strip_prefix('\'')
        .and_then(|x| x.strip_suffix('\''))
        .map(|x| x.replace("''", "'"));
    if let Some(dentro) = t.strip_prefix("DECIMAL(").and_then(|r| r.strip_suffix(')')) {
        let mut n = dentro.split(',').map(|x| x.trim().parse::<usize>().ok());
        let (p, s) = (n.next().flatten()?, n.next().flatten().unwrap_or(0));
        let num = sem_aspas.clone().unwrap_or_else(|| v.to_string());
        let num = num.trim().trim_start_matches(['-', '+']);
        if !num
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit() || c == '.')
        {
            return None;
        }
        let f: f64 = num.parse().ok()?;
        if !f.is_finite() {
            return Some(format!("{num} não é um número que o DECIMAL guarde"));
        }
        let inteiros = if num.contains(['e', 'E']) {
            if f < 1.0 {
                0
            } else {
                f.log10().floor() as usize + 1
            }
        } else {
            num.split('.')
                .next()
                .unwrap_or("")
                .trim_start_matches('0')
                .len()
        };
        return (inteiros > p - s.min(p)).then(|| {
            format!(
                "o valor tem {inteiros} dígitos inteiros e o {t} guarda {}",
                p - s.min(p)
            )
        });
    }
    for prefixo in ["VARCHAR(", "CHAR("] {
        if let Some(n) = t
            .strip_prefix(prefixo)
            .and_then(|r| r.split(')').next())
            .and_then(|n| n.trim().parse::<usize>().ok())
        {
            let texto = sem_aspas?.replace("\\\\", "\\");
            let tam = texto.chars().count();
            return (tam > n).then(|| format!("o texto tem {tam} caracteres e o {t} guarda {n}"));
        }
    }
    None
}

// A expressão com cada calculada da tabela que ela cita trocada por `(a expressão dela)`,
// até o fim da cadeia; e os nomes trocados
fn expandir_geradas(expr: &str, t: &Tabela, nivel: usize) -> (String, Vec<String>) {
    let mut saida = String::new();
    let mut usadas: Vec<String> = Vec::new();
    let cs: Vec<char> = expr.chars().collect();
    let mut i = 0;
    let palavra = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    while i < cs.len() {
        let c = cs[i];
        // O texto vai como está
        if c == '\'' {
            let ini = i;
            i += 1;
            while i < cs.len() {
                if cs[i] == '\\' {
                    i += 2;
                    continue;
                }
                if cs[i] == '\'' {
                    if cs.get(i + 1) == Some(&'\'') {
                        i += 2;
                        continue;
                    }
                    break;
                }
                i += 1;
            }
            i = (i + 1).min(cs.len());
            saida.extend(&cs[ini..i]);
            continue;
        }
        let (nome, ini, fim) = if c == '"' || c == '`' {
            let ini = i;
            let mut n = String::new();
            i += 1;
            while i < cs.len() {
                if cs[i] == c {
                    if cs.get(i + 1) == Some(&c) {
                        n.push(c);
                        i += 2;
                        continue;
                    }
                    break;
                }
                n.push(cs[i]);
                i += 1;
            }
            i = (i + 1).min(cs.len());
            (n, ini, i)
        } else if palavra(c) && !(i > 0 && (palavra(cs[i - 1]) || cs[i - 1] == '.')) {
            let ini = i;
            while i < cs.len() && palavra(cs[i]) {
                i += 1;
            }
            (cs[ini..i].iter().collect::<String>(), ini, i)
        } else {
            saida.push(c);
            i += 1;
            continue;
        };
        let funcao = cs[fim..].iter().find(|x| !x.is_whitespace()) == Some(&'(');
        let outra = (!funcao && nivel < 8)
            .then(|| {
                t.colunas.iter().find(|k| {
                    !k.gerada.trim().is_empty()
                        && (k.nome == nome
                            || c != '"' && c != '`' && k.nome.eq_ignore_ascii_case(&nome))
                })
            })
            .flatten();
        match outra {
            Some(k) => {
                let (dentro, mais) = expandir_geradas(k.gerada.trim(), t, nivel + 1);
                saida.push_str(&format!("({dentro})"));
                usadas.push(k.nome.clone());
                usadas.extend(mais);
            }
            None => saida.extend(&cs[ini..fim]),
        }
    }
    usadas.dedup();
    (saida, usadas)
}

// As expressões da tabela que podem citar um campo: CHECK, campo calculado, índice
fn expressoes_da_tabela(t: &Tabela) -> impl Iterator<Item = &str> {
    t.regras
        .iter()
        .map(|r| r.expressao.as_str())
        .chain(t.colunas.iter().map(|c| c.gerada.as_str()))
        .chain(t.indices.iter().map(|i| i.definicao.as_str()))
        .filter(|e| !e.is_empty())
}

// A expressão cita o campo (o nome solto, entre aspas ou entre crases); na dúvida, cita
fn menciona(expressao: &str, nome: &str) -> bool {
    let e = expressao.to_lowercase();
    let n = nome.to_lowercase();
    if e.contains(&format!("\"{}\"", n.replace('"', "\"\"")))
        || e.contains(&format!("`{}`", n.replace('`', "``")))
    {
        return true;
    }
    let palavra = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    e.match_indices(&n).any(|(i, _)| {
        let antes = e[..i].chars().next_back();
        let depois = e[i + n.len()..].chars().next();
        !antes.is_some_and(palavra) && !depois.is_some_and(palavra)
    })
}

// As partes do nome em `nextval('schema.nome'...)`: o texto com '' e o nome com aspas (que pode
// ter `.`, `'` e `;` dentro) lidos de verdade, não cortados no primeiro ponto
pub fn partes_do_nextval(padrao: &str) -> Option<Vec<String>> {
    let resto = padrao.trim().strip_prefix("nextval('")?;
    let mut nome = String::new();
    let mut chars = resto.chars().peekable();
    loop {
        match chars.next()? {
            '\'' if chars.peek() == Some(&'\'') => {
                chars.next();
                nome.push('\'');
            }
            '\'' => break,
            ch => nome.push(ch),
        }
    }
    let mut partes = Vec::new();
    let mut chars = nome.chars().peekable();
    loop {
        let mut parte = String::new();
        if chars.peek() == Some(&'"') {
            chars.next();
            loop {
                match chars.next()? {
                    '"' if chars.peek() == Some(&'"') => {
                        chars.next();
                        parte.push('"');
                    }
                    '"' => break,
                    ch => parte.push(ch),
                }
            }
        } else {
            while let Some(&ch) = chars.peek() {
                if ch == '.' {
                    break;
                }
                if !(ch.is_alphanumeric() || ch == '_' || ch == '$') {
                    return None;
                }
                parte.push(ch.to_ascii_lowercase());
                chars.next();
            }
            if parte.is_empty() {
                return None;
            }
        }
        partes.push(parte);
        match chars.next() {
            None => return Some(partes),
            Some('.') => {}
            Some(_) => return None,
        }
    }
}

fn sequencia_propria(tabela: &Tabela, c: &Coluna) -> Option<String> {
    if !padrao_e_sequencia(&c.padrao) {
        return None;
    }
    let partes = partes_do_nextval(&c.padrao)?;
    let ultima = partes.last()?;
    let do_serial = format!("{}_{}_seq", tabela.nome, c.nome);
    if partes.len() > 2 || ultima.eq_ignore_ascii_case(&do_serial) {
        return None;
    }
    Some(
        partes
            .iter()
            .map(|p| ident(p, Dialeto::Postgres))
            .collect::<Vec<_>>()
            .join("."),
    )
}

// O ON UPDATE aceito: CURRENT_TIMESTAMP, com a precisão opcional (`CURRENT_TIMESTAMP(3)`)
fn ao_atualizar_valido(texto: &str) -> Option<String> {
    let t = texto.trim().to_uppercase();
    let t = if t == "NOW()" {
        "CURRENT_TIMESTAMP".to_string()
    } else {
        t
    };
    let resto = t.strip_prefix("CURRENT_TIMESTAMP")?;
    let ok = resto.is_empty()
        || resto == "()"
        || resto
            .strip_prefix('(')
            .and_then(|r| r.strip_suffix(')'))
            .is_some_and(|n| n.len() == 1 && n.chars().all(|c| c.is_ascii_digit()));
    ok.then_some(t)
}

// O default no Postgres: o que é do MySQL ganha o nome de lá (curdate, uuid, 0x…, o 1 do
// boolean); None quando não tem equivalente
// O texto sem o que está entre aspas simples (para procurar operadores)
// A linha com o miolo dos textos entre aspas simples trocado por espaços (as posições ficam):
// o `''` e a barra (do MySQL) não fecham o texto
fn textos_em_branco(l: &str) -> String {
    let mut b = l.as_bytes().to_vec();
    let mut dentro = false;
    let mut i = 0;
    while i < b.len() {
        if dentro {
            if b[i] == b'\\' && i + 1 < b.len() {
                b[i] = b' ';
                b[i + 1] = b' ';
                i += 2;
                continue;
            }
            if b[i] == b'\'' {
                if b.get(i + 1) == Some(&b'\'') {
                    b[i] = b' ';
                    b[i + 1] = b' ';
                    i += 2;
                    continue;
                }
                dentro = false;
            } else {
                b[i] = b' ';
            }
        } else if b[i] == b'\'' {
            dentro = true;
        }
        i += 1;
    }
    String::from_utf8(b).unwrap_or_default()
}

fn fora_de_texto(v: &str) -> String {
    let mut saida = String::new();
    let mut dentro = false;
    for c in v.chars() {
        if c == '\'' {
            dentro = !dentro;
        } else if !dentro {
            saida.push(c);
        }
    }
    saida
}

// Número, texto entre aspas simples, ou true/false/null: vai sem tradução
fn literal_simples(v: &str) -> bool {
    let v = v.trim();
    let m = v.to_lowercase();
    v.parse::<f64>().is_ok()
        || matches!(m.as_str(), "true" | "false" | "null")
        || (v.len() >= 2
            && v.starts_with('\'')
            && v.ends_with('\'')
            && !v[1..v.len() - 1].replace("''", "").contains('\''))
}

fn padrao_postgres(padrao: &str, tipo_pg: &str) -> Option<String> {
    let mut p = padrao.trim();
    // Os parênteses do DEFAULT de expressão do MySQL (`(uuid())`) saem
    while p.starts_with('(') && p.ends_with(')') && parenteses_externos(p) {
        p = p[1..p.len() - 1].trim();
    }
    let minusculo = p.to_lowercase();
    let tipo = tipo_pg.to_lowercase();
    // A data zero do MySQL ('0000-00-00', com ou sem hora) não existe no Postgres: fica sem
    // default (avisado por quem chama)
    if data_zero(p) {
        return None;
    }
    // JSON_OBJECT/JSON_ARRAY do MySQL: os do jsonb no Postgres (o leitor confere depois)
    if (minusculo.starts_with("json_object(") || minusculo.starts_with("json_array("))
        && tipo.starts_with("json")
    {
        let resto = &p[p.find('(').unwrap_or(0)..];
        let nome = if minusculo.starts_with("json_object(") {
            "jsonb_build_object"
        } else {
            "jsonb_build_array"
        };
        return Some(format!("{nome}{resto}"));
    }
    // O hexadecimal (o mysqldump escreve o texto com acento assim) num campo de texto: o texto
    // em UTF-8; o que não é UTF-8 não vai (como bytea leria outra coisa)
    let de_texto = ["varchar", "character", "char", "text", "citext", "bpchar"]
        .iter()
        .any(|p| tipo.starts_with(p));
    let hexa = if minusculo.starts_with("0x") {
        Some(&minusculo[2..])
    } else if minusculo.starts_with("x'") && minusculo.ends_with('\'') && minusculo.len() >= 3 {
        Some(&minusculo[2..minusculo.len() - 1])
    } else {
        None
    };
    if de_texto
        && let Some(h) =
            hexa.filter(|h| h.len() % 2 == 0 && h.chars().all(|c| c.is_ascii_hexdigit()))
    {
        let bytes: Option<Vec<u8>> = (0..h.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&h[i..i + 2], 16).ok())
            .collect();
        return bytes
            .and_then(|b| String::from_utf8(b).ok())
            .filter(|t| !t.contains('\0'))
            .map(|t| format!("'{}'", t.replace('\'', "''")));
    }
    Some(match minusculo.as_str() {
        "curdate()" | "current_date()" => "CURRENT_DATE".into(),
        "curtime()" | "current_time()" => "CURRENT_TIME".into(),
        "sysdate()" | "current_timestamp()" => "now()".into(),
        "utc_timestamp()" => return None,
        "uuid()" if tipo == "uuid" => "gen_random_uuid()".into(),
        "uuid()" => "(gen_random_uuid())::text".into(),
        "1" | "'1'" if tipo == "boolean" => "true".into(),
        "0" | "'0'" if tipo == "boolean" => "false".into(),
        m if m.starts_with("0x")
            && m.len() > 2
            && m[2..].chars().all(|c| c.is_ascii_hexdigit()) =>
        {
            format!("'\\x{}'::bytea", &m[2..])
        }
        // X'6162' (o 0x6162 relido pelo MySQL)
        m if m.starts_with("x'")
            && m.ends_with('\'')
            && m.len() > 3
            && m[2..m.len() - 1].chars().all(|c| c.is_ascii_hexdigit()) =>
        {
            format!("'\\x{}'::bytea", &m[2..m.len() - 1])
        }
        _ => p.to_string(),
    })
}

fn padrao_e_sequencia(padrao: &str) -> bool {
    seguro::expressao(padrao, Dialeto::Postgres, seguro::Uso::Padrao)
        .is_ok_and(|e| e.to_lowercase().starts_with("nextval("))
}

// A palavra inteira trocada fora de aspas (VALUE → o campo)
fn trocar_palavra(texto: &str, palavra: &str, por: &str) -> String {
    let mut saida = String::new();
    let chars: Vec<char> = texto.chars().collect();
    let p: Vec<char> = palavra.chars().collect();
    let mut i = 0;
    let mut aspas = false;
    while i < chars.len() {
        let c = chars[i];
        if c == '\'' {
            aspas = !aspas;
        }
        let borda_antes = i == 0 || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '_');
        let casa = !aspas
            && borda_antes
            && chars[i..].len() >= p.len()
            && chars[i..i + p.len()]
                .iter()
                .zip(&p)
                .all(|(a, b)| a.eq_ignore_ascii_case(b));
        let borda_depois = chars
            .get(i + p.len())
            .is_none_or(|d| !(d.is_alphanumeric() || *d == '_'));
        if casa && borda_depois {
            saida.push_str(por);
            i += p.len();
        } else {
            saida.push(c);
            i += 1;
        }
    }
    saida
}

// A expressão usa o campo (como palavra inteira, com ou sem aspas)
fn usa_campo(expressao: &str, campo: &str) -> bool {
    expressao.contains(&format!("\"{campo}\""))
        || trocar_palavra(expressao, campo, "\u{1}").contains('\u{1}')
}

// TEXT, BLOB e JSON no MySQL: índice/único precisam de prefixo e default de parênteses
// #region Expressão calculada no MySQL
/// Um pedaço da expressão calculada.
#[derive(Clone, Debug, PartialEq)]
enum Ficha {
    Numero(String),
    Texto(String),
    Nome(String),
    Simbolo(&'static str),
}

// Os pedaços da expressão; None se aparece algo fora do conjunto seguro
fn fichas(expr: &str) -> Option<Vec<Ficha>> {
    let c: Vec<char> = expr.chars().collect();
    let mut i = 0;
    let mut saida = Vec::new();
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() {
            i += 1;
        } else if ch.is_ascii_digit()
            || (ch == '.' && c.get(i + 1).is_some_and(char::is_ascii_digit))
        {
            let inicio = i;
            while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.') {
                i += 1;
            }
            saida.push(Ficha::Numero(c[inicio..i].iter().collect()));
        } else if ch == '\'' {
            let mut t = String::new();
            i += 1;
            loop {
                match (c.get(i), c.get(i + 1)) {
                    (Some('\''), Some('\'')) => {
                        t.push('\'');
                        i += 2;
                    }
                    (Some('\''), _) => {
                        i += 1;
                        break;
                    }
                    // A barra muda de sentido entre os dois bancos: fora do seguro
                    (Some('\\'), _) | (None, _) => return None,
                    (Some(&x), _) => {
                        t.push(x);
                        i += 1;
                    }
                }
            }
            saida.push(Ficha::Texto(t));
        } else if ch == '"' {
            let fim = c[i + 1..].iter().position(|&x| x == '"')? + i + 1;
            saida.push(Ficha::Nome(c[i + 1..fim].iter().collect()));
            i = fim + 1;
        } else if ch.is_alphabetic() || ch == '_' {
            let inicio = i;
            while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') {
                i += 1;
            }
            saida.push(Ficha::Nome(c[inicio..i].iter().collect()));
        } else {
            let dois: String = c[i..(i + 2).min(c.len())].iter().collect();
            let simbolo = match (dois.as_str(), ch) {
                ("||", _) => "||",
                ("::", _) => "::",
                (_, '+') => "+",
                (_, '-') => "-",
                (_, '*') => "*",
                (_, '/') => "/",
                (_, '%') => "%",
                (_, '(') => "(",
                (_, ')') => ")",
                (_, ',') => ",",
                _ => return None,
            };
            i += simbolo.len();
            saida.push(Ficha::Simbolo(simbolo));
        }
    }
    Some(saida)
}

/// As funções que o MySQL tem com o mesmo sentido.
const FUNCOES_SEGURAS: [&str; 3] = ["coalesce", "upper", "lower"];

/// Lê a expressão (aritmética, `||`, COALESCE/UPPER/LOWER, casts simples) e escreve a do MySQL.
struct Tradutor<'a> {
    f: Vec<Ficha>,
    i: usize,
    tabela: &'a Tabela,
    auto: &'a dyn Fn(&str) -> bool,
    /// Se o último pedaço lido é inteiro (para a divisão: int / int no Postgres é DIV no MySQL).
    inteiro: bool,
}

impl Tradutor<'_> {
    fn ver(&self) -> Option<&Ficha> {
        self.f.get(self.i)
    }

    fn simbolo(&mut self, s: &str) -> bool {
        if self.ver()
            == Some(&Ficha::Simbolo(match s {
                "(" => "(",
                ")" => ")",
                "," => ",",
                "::" => "::",
                "||" => "||",
                _ => return false,
            }))
        {
            self.i += 1;
            return true;
        }
        false
    }

    // concatenação: o || tem precedência menor que + e - no Postgres
    fn expressao(&mut self) -> Result<String, String> {
        let mut partes = vec![self.aritmetica()?];
        while self.simbolo("||") {
            partes.push(self.aritmetica()?);
        }
        if partes.len() > 1 {
            self.inteiro = false;
        }
        Ok(if partes.len() == 1 {
            partes.remove(0)
        } else {
            format!("CONCAT({})", partes.join(", "))
        })
    }

    fn aritmetica(&mut self) -> Result<String, String> {
        // * / % antes de + e - (como nos dois bancos): a divisão sabe se os dois lados são inteiros
        let mut saida = self.produto()?;
        let mut inteiro = self.inteiro;
        while let Some(Ficha::Simbolo(op @ ("+" | "-"))) = self.ver().cloned() {
            self.i += 1;
            saida = format!("{saida} {op} {}", self.produto()?);
            inteiro &= self.inteiro;
        }
        self.inteiro = inteiro;
        Ok(saida)
    }

    fn produto(&mut self) -> Result<String, String> {
        let mut saida = self.termo()?;
        let mut inteiro = self.inteiro;
        while let Some(Ficha::Simbolo(op @ ("*" | "/" | "%"))) = self.ver().cloned() {
            self.i += 1;
            let direita = self.termo()?;
            // No Postgres int / int corta as casas; no MySQL o / dá decimal: DIV faz igual
            let op = if op == "/" && inteiro && self.inteiro {
                "DIV"
            } else {
                op
            };
            saida = format!("{saida} {op} {direita}");
            inteiro = inteiro && self.inteiro && op != "/";
        }
        self.inteiro = inteiro;
        Ok(saida)
    }

    fn termo(&mut self) -> Result<String, String> {
        let negativo = self.ver() == Some(&Ficha::Simbolo("-"));
        if negativo {
            self.i += 1;
        }
        let mut atomo = self.primario()?;
        while self.simbolo("::") {
            atomo = self.cast(atomo)?;
        }
        Ok(if negativo { format!("-{atomo}") } else { atomo })
    }

    fn primario(&mut self) -> Result<String, String> {
        match self.ver().cloned() {
            Some(Ficha::Numero(n)) => {
                self.i += 1;
                self.inteiro = n.chars().all(|c| c.is_ascii_digit());
                Ok(n)
            }
            Some(Ficha::Texto(t)) => {
                self.i += 1;
                self.inteiro = false;
                Ok(texto_mysql(&t))
            }
            Some(Ficha::Simbolo("(")) => {
                self.i += 1;
                let dentro = self.expressao()?;
                if !self.simbolo(")") {
                    return Err("parênteses sem fechar".into());
                }
                Ok(format!("({dentro})"))
            }
            Some(Ficha::Nome(nome)) => {
                self.i += 1;
                if self.ver() == Some(&Ficha::Simbolo("(")) {
                    let funcao = nome.to_lowercase();
                    if !FUNCOES_SEGURAS.contains(&funcao.as_str()) {
                        return Err(format!(
                            "usa {nome}(), que não está entre as funções traduzidas ({})",
                            FUNCOES_SEGURAS
                                .iter()
                                .map(|f| f.to_uppercase())
                                .collect::<Vec<_>>()
                                .join(", ")
                        ));
                    }
                    self.i += 1;
                    let mut args = vec![self.expressao()?];
                    while self.simbolo(",") {
                        args.push(self.expressao()?);
                    }
                    if !self.simbolo(")") {
                        return Err("parênteses sem fechar".into());
                    }
                    self.inteiro = false;
                    return Ok(format!("{}({})", funcao.to_uppercase(), args.join(", ")));
                }
                let Some(coluna) = self.tabela.coluna(&nome).or_else(|| {
                    self.tabela
                        .colunas
                        .iter()
                        .find(|c| c.nome.eq_ignore_ascii_case(&nome))
                }) else {
                    return Err(format!("usa {nome}, que não é campo da tabela"));
                };
                if (self.auto)(&coluna.nome) {
                    return Err(format!(
                        "usa {}, que é AUTO_INCREMENT; o MySQL recusa, erro 3109",
                        coluna.nome
                    ));
                }
                let base = coluna.tipo.trim().to_lowercase();
                self.inteiro = [
                    "smallint",
                    "integer",
                    "int",
                    "bigint",
                    "int2",
                    "int4",
                    "int8",
                    "tinyint",
                    "mediumint",
                    "serial",
                    "bigserial",
                    "smallserial",
                    "serial4",
                    "serial8",
                    "serial2",
                ]
                .contains(&base.as_str());
                Ok(ident(&coluna.nome, Dialeto::Mysql))
            }
            _ => Err("tem uma construção fora das traduzidas".into()),
        }
    }

    // `x::tipo` → CAST(x AS tipo do MySQL), só os tipos simples
    fn cast(&mut self, atomo: String) -> Result<String, String> {
        let mut nome = Vec::new();
        while let Some(Ficha::Nome(n)) = self.ver().cloned() {
            nome.push(n.to_lowercase());
            self.i += 1;
        }
        let mut args = Vec::new();
        if self.simbolo("(") {
            while let Some(Ficha::Numero(n)) = self.ver().cloned() {
                args.push(n);
                self.i += 1;
                if !self.simbolo(",") {
                    break;
                }
            }
            if !self.simbolo(")") {
                return Err("cast com tamanho mal escrito".into());
            }
        }
        let alvo = match nome.join(" ").as_str() {
            "integer" | "int" | "int4" | "bigint" | "int8" | "smallint" | "int2" => {
                "SIGNED".to_string()
            }
            "numeric" | "decimal" => {
                if args.is_empty() {
                    "DECIMAL(65,30)".into()
                } else {
                    format!("DECIMAL({})", args.join(","))
                }
            }
            "text" | "varchar" | "character varying" => {
                if args.is_empty() {
                    "CHAR".into()
                } else {
                    format!("CHAR({})", args[0])
                }
            }
            "double precision" | "float8" | "real" | "float4" => "DOUBLE".into(),
            outro => {
                return Err(format!(
                    "tem cast para {outro}, que não está entre os traduzidos"
                ));
            }
        };
        self.inteiro = alvo == "SIGNED";
        Ok(format!("CAST({atomo} AS {alvo})"))
    }
}

// A expressão calculada no MySQL, ou por que não dá
fn gerada_mysql(
    expr: &str,
    tabela: &Tabela,
    auto: &dyn Fn(&str) -> bool,
) -> Result<String, String> {
    let f = fichas(expr).ok_or("tem símbolos fora dos traduzidos")?;
    let mut t = Tradutor {
        f,
        i: 0,
        tabela,
        auto,
        inteiro: false,
    };
    let saida = t.expressao()?;
    if t.i != t.f.len() {
        return Err("tem uma construção fora das traduzidas".into());
    }
    Ok(saida)
}
// #endregion

// O próximo valor da identidade: depois do último usado (no sentido do passo), ou o START
fn proximo_valor(c: &Coluna) -> Option<i64> {
    let passo = c.seq_passo.unwrap_or(1);
    match (c.seq_atual, c.seq_inicio) {
        (Some(atual), _) => atual.checked_add(passo),
        (None, Some(inicio)) => Some(inicio),
        _ => None,
    }
}

// Os números de `(p)` ou `(p, s)`
// `(p, s)` do numeric, com a escala que pode ser negativa (Postgres 15+)
fn precisao_escala(parenteses: &str) -> Option<(u64, i64)> {
    let dentro = parenteses.trim().strip_prefix('(')?.strip_suffix(')')?;
    let mut n = dentro.split(',').map(str::trim);
    let p = n.next()?.parse::<u64>().ok()?;
    let s = match n.next() {
        Some(v) => v.parse::<i64>().ok()?,
        None => 0,
    };
    Some((p, s))
}

fn tamanho(parenteses: &str) -> Option<(u64, u64)> {
    let dentro = parenteses.trim().strip_prefix('(')?.strip_suffix(')')?;
    let mut n = dentro.split(',').map(|x| x.trim().parse::<u64>());
    let p = n.next()?.ok()?;
    let s = match n.next() {
        Some(v) => v.ok()?,
        None => 0,
    };
    Some((p, s))
}

// Os dígitos de fração do tipo de tempo do Postgres (6 quando não vem)
fn precisao_tempo(base: &str) -> u32 {
    base.split_once('(')
        .and_then(|(_, r)| r.split_once(')'))
        .and_then(|(n, _)| n.trim().parse::<u32>().ok())
        .map(|n| n.min(6))
        .unwrap_or(6)
}

// O literal de data/hora traz fuso (`+03`, `-0300`, `Z`, ` UTC`) depois da hora: só num campo
// de hora (timestamp, datetime, time); a data comum e o texto ('Luiz', 'A1-20') não
fn tem_fuso(tipo: &str, v: &str) -> bool {
    tipo.to_lowercase().contains("time") && COM_FUSO.as_ref().is_ok_and(|r| r.is_match(v.trim()))
}

/// A data zero do MySQL, inteira ou em parte ('0000-00-00', '2020-00-00', '0000-01-01'):
/// não existe no Postgres e o MySQL 8 a recusa com o sql_mode padrão.
fn data_zero(v: &str) -> bool {
    DATA_ZERO
        .as_ref()
        .ok()
        .and_then(|r| r.captures(v.trim()))
        .is_some_and(|c| {
            ["a", "m", "d"].iter().any(|g| {
                c.name(g)
                    .is_some_and(|x| x.as_str().bytes().all(|b| b == b'0'))
            })
        })
}

// As expressões regulares, compiladas uma vez (por campo, com milhares de tabelas, pesava)
type Expressao = std::sync::LazyLock<Result<regex::Regex, regex::Error>>;
static COM_FUSO: Expressao = std::sync::LazyLock::new(|| {
    regex::Regex::new(
        r"(?i)^'(\d{4}-\d{2}-\d{2}[ t])?\d{2}:\d{2}(:\d{2}(\.\d+)?)?\s*([+-]\d{2}(:?\d{2})?|z|utc|gmt)'$",
    )
});
static DATA_ZERO: Expressao = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"^'(?P<a>\d{4})-(?P<m>\d{2})-(?P<d>\d{2})( \d{2}:\d{2}:\d{2}(\.\d+)?)?'$")
});
static COM_INTERVALO: Expressao = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"(?i)interval|current_date\s*[-+]|now\(\)\s*[-+]|/")
});

fn texto_longo(tipo_mysql: &str) -> bool {
    let t = tipo_mysql.to_uppercase();
    t.ends_with("TEXT") || t.ends_with("BLOB") || t == "JSON" || t == "GEOMETRY"
}
// #endregion

// #region Tipos entre bancos
// O tipo no banco de destino, e se o campo é autoincremento (serial, nextval, AUTO_INCREMENT)
pub fn traduzir_tipo(tipo: &str, padrao: &str, dialeto: Dialeto) -> (String, bool) {
    let t = tipo.trim().to_lowercase();
    let auto = t.contains("serial")
        || padrao_e_sequencia(padrao)
        || t.contains("auto_increment")
        || t.contains("identity");
    let base = t
        .replace("auto_increment", "")
        .replace("unsigned", "")
        .replace("zerofill", "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace(" (", "(");
    let parenteses = base
        .find('(')
        .map(|i| base[i..].to_string())
        .unwrap_or_default();
    let raiz = base.split('(').next().unwrap_or("").trim().to_string();
    // MySQL unsigned: o Postgres não tem; vai o inteiro maior, em que toda a faixa cabe
    let sem_sinal = t.contains("unsigned");
    let traduzido = match dialeto {
        Dialeto::Postgres => match raiz.as_str() {
            _ if auto && sem_sinal && matches!(raiz.as_str(), "int" | "integer") => {
                "bigserial".to_string()
            }
            _ if auto && sem_sinal && raiz == "smallint" => "serial".to_string(),
            _ if auto
                && (raiz.contains("big")
                    || raiz == "bigserial"
                    || raiz == "serial8"
                    || raiz == "int8") =>
            {
                "bigserial".to_string()
            }
            _ if auto
                && (raiz.contains("small")
                    || matches!(raiz.as_str(), "serial2" | "int2" | "tinyint")) =>
            {
                "smallserial".to_string()
            }
            _ if auto => "serial".to_string(),
            "tinyint" if parenteses == "(1)" && !sem_sinal => "boolean".into(),
            "smallint" if sem_sinal => "integer".into(),
            "int" | "integer" if sem_sinal => "bigint".into(),
            "bigint" if sem_sinal => "numeric(20)".into(),
            "tinyint" | "smallint" => "smallint".into(),
            "int" | "integer" | "mediumint" => "integer".into(),
            "bigint" => "bigint".into(),
            "datetime" if parenteses.is_empty() => "timestamp(0)".into(),
            "datetime" => format!("timestamp{parenteses}"),
            "double" => "double precision".into(),
            "float" => "real".into(),
            "longtext" | "mediumtext" | "tinytext" => "text".into(),
            "blob" | "longblob" | "mediumblob" | "tinyblob" | "varbinary" | "binary" => {
                "bytea".into()
            }
            "json" => "jsonb".into(),
            "char" if parenteses == "(36)" => "uuid".into(),
            // Nome entre aspas (o tipo de uma extensão em `"Ext Ç".hstore`): a caixa conta
            _ if tipo.contains('"') => tipo.trim().to_string(),
            _ => base.clone(),
        },
        // Todo array do Postgres (`text[]`, `varchar(30)[]`, `_int4`) vira JSON no MySQL
        Dialeto::Mysql if t.contains('[') || t.starts_with('_') && !t.starts_with("__") => {
            "JSON".into()
        }
        Dialeto::Mysql => match raiz.as_str() {
            "serial" | "serial4" => "INT".into(),
            "bigserial" | "serial8" => "BIGINT".into(),
            "smallserial" => "SMALLINT".into(),
            "integer" | "int4" | "int" => "INT".into(),
            "int8" | "bigint" => "BIGINT".into(),
            "int2" | "smallint" => "SMALLINT".into(),
            "boolean" | "bool" => "TINYINT(1)".into(),
            "text" => "TEXT".into(),
            "character varying" | "varchar" => match tamanho(&parenteses) {
                None if parenteses.is_empty() => "VARCHAR(255)".into(),
                // utf8mb4: 4 bytes por caractere, a linha toda cabe em 65535 bytes
                // O MEDIUMTEXT guarda 16 MB em bytes: n caracteres utf8mb4 podem ocupar 4n
                Some((n, _)) if n > 16383 => {
                    if n.saturating_mul(4) > 16_777_215 {
                        "LONGTEXT".into()
                    } else {
                        "MEDIUMTEXT".into()
                    }
                }
                _ => format!("VARCHAR{parenteses}"),
            },
            "character" | "char" => format!(
                "CHAR{}",
                if parenteses.is_empty() {
                    "(1)"
                } else {
                    &parenteses
                }
            ),
            "uuid" => "CHAR(36)".into(),
            "jsonb" | "json" => "JSON".into(),
            "bytea" => "LONGBLOB".into(),
            "double precision" | "float8" => "DOUBLE".into(),
            "real" | "float4" => "FLOAT".into(),
            // Sem precisão: DECIMAL no MySQL é (10,0) e perderia os decimais
            "numeric" | "decimal" => match precisao_escala(&parenteses) {
                None if parenteses.is_empty() => "DECIMAL(65,30)".into(),
                // Escala negativa (numeric(10,-3): inteiro arredondado em milhar) vira
                // inteiro com os dígitos todos; escala maior que a precisão (numeric(5,8))
                // vira DECIMAL(8,8); tudo dentro de 65 dígitos e 30 casas
                Some((p, s)) => {
                    let (p, s) = if s < 0 {
                        (p + (-s) as u64, 0)
                    } else {
                        (p.max(s as u64), s as u64)
                    };
                    let p = p.clamp(1, 65);
                    format!("DECIMAL({p},{})", s.min(30).min(p))
                }
                None => format!("DECIMAL{}", parenteses.replace(' ', "")),
            },
            // A precisão do Postgres é 6 quando não vem; o MySQL, sem ela, corta as frações
            r if r.starts_with("timestamp") => format!("DATETIME({})", precisao_tempo(&base)),
            r if r.starts_with("time") => format!("TIME({})", precisao_tempo(&base)),
            "date" => "DATE".into(),
            "inet" | "cidr" => "VARCHAR(45)".into(),
            "enum" | "set" => tipo.trim().to_string(),
            "macaddr" => "VARCHAR(17)".into(),
            "interval" => "VARCHAR(64)".into(),
            "money" => "DECIMAL(19,2)".into(),
            "citext" | "xml" | "tsvector" => "TEXT".into(),
            r if r.ends_with("[]") => "JSON".into(),
            r if MYSQL.contains(&r) => base.to_uppercase(),
            // Um tipo que o MySQL não conhece (de outro banco): texto
            _ => "TEXT".into(),
        },
    };
    let traduzido = if traduzido.is_empty() {
        "text".to_string()
    } else {
        traduzido
    };
    (traduzido, auto)
}
// #endregion

// #region Auxiliares
// O nome do banco no cabeçalho
fn rotulo(dialeto: Dialeto) -> &'static str {
    match dialeto {
        Dialeto::Postgres => "PostgreSQL",
        Dialeto::Mysql => "MySQL",
    }
}

// `schema.nome` com cada parte entre aspas quando precisa (sem schema: só o nome)
fn nome_qualificado(schema: &str, nome: &str, dialeto: Dialeto) -> String {
    if schema.is_empty() {
        ident(nome, dialeto)
    } else {
        format!("{}.{}", ident(schema, dialeto), ident(nome, dialeto))
    }
}

// Um identificador entre aspas só quando precisa (maiúsculas, espaço, palavra reservada)
pub fn ident(nome: &str, dialeto: Dialeto) -> String {
    let simples = nome
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c == '_')
        && nome
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && !RESERVADAS.contains(&nome)
        && !super::reservadas::reservada(nome, dialeto == Dialeto::Mysql);
    if simples && (dialeto == Dialeto::Mysql && nome.len() <= 64 || nome.len() <= 63) {
        return nome.to_string();
    }
    match dialeto {
        Dialeto::Postgres => format!("\"{}\"", nome_curto_pg(nome).replace('"', "\"\"")),
        Dialeto::Mysql => format!("`{}`", nome_curto_my(nome).replace('`', "``")),
    }
}

/// O MySQL recusa nome com mais de 64 caracteres (erro 1059/1103): o que passa disso fica com
/// os primeiros caracteres e um resumo do nome todo, como no Postgres.
pub fn nome_curto_my(nome: &str) -> std::borrow::Cow<'_, str> {
    if nome.chars().count() <= 64 {
        return std::borrow::Cow::Borrowed(nome);
    }
    let mut h: u32 = 0x811c_9dc5;
    for b in nome.as_bytes() {
        h ^= u32::from(*b);
        h = h.wrapping_mul(0x0100_0193);
    }
    let inicio: String = nome.chars().take(55).collect();
    std::borrow::Cow::Owned(format!("{inicio}_{h:08x}"))
}

/// O Postgres corta o nome em 63 bytes (e dois nomes longos colidiriam): o que passa disso
/// fica com os primeiros bytes inteiros (sem partir um caractere) e um resumo do nome todo.
pub fn nome_curto_pg(nome: &str) -> std::borrow::Cow<'_, str> {
    if nome.len() <= 63 {
        return std::borrow::Cow::Borrowed(nome);
    }
    // FNV-1a de 32 bits: o mesmo nome dá sempre o mesmo resumo
    let mut h: u32 = 0x811c_9dc5;
    for b in nome.as_bytes() {
        h ^= u32::from(*b);
        h = h.wrapping_mul(0x0100_0193);
    }
    let mut corte = 54;
    while !nome.is_char_boundary(corte) {
        corte -= 1;
    }
    std::borrow::Cow::Owned(format!("{}_{h:08x}", &nome[..corte]))
}

// Uma lista de campos entre vírgulas
fn lista(nomes: &[String], dialeto: Dialeto) -> String {
    nomes
        .iter()
        .map(|n| ident(n, dialeto))
        .collect::<Vec<_>>()
        .join(", ")
}

// Um texto SQL entre aspas simples
fn texto(valor: &str) -> String {
    format!("'{}'", valor.replace('\'', "''"))
}

// O texto entre aspas no MySQL: lá a barra invertida também escapa (e fecharia a aspa)
fn texto_mysql(valor: &str) -> String {
    seguro::literal(valor, Dialeto::Mysql)
}

/// Os tipos que o MySQL conhece (o resto vira TEXT).
const MYSQL: &[&str] = &[
    "int",
    "integer",
    "tinyint",
    "smallint",
    "mediumint",
    "bigint",
    "decimal",
    "numeric",
    "float",
    "double",
    "real",
    "bit",
    "bool",
    "boolean",
    "char",
    "varchar",
    "binary",
    "varbinary",
    "tinytext",
    "text",
    "mediumtext",
    "longtext",
    "tinyblob",
    "blob",
    "mediumblob",
    "longblob",
    "enum",
    "set",
    "date",
    "datetime",
    "time",
    "year",
    "timestamp",
    "json",
    "geometry",
    "point",
    "linestring",
    "polygon",
];

/// Palavras que saem sempre entre aspas como nome, além das reservadas de cada banco
/// (`reservadas.rs`): as mais comuns, para o DDL ficar igual nos dois.
pub(crate) const RESERVADAS: &[&str] = &[
    "user",
    "order",
    "group",
    "table",
    "select",
    "where",
    "from",
    "to",
    "desc",
    "asc",
    "key",
    "index",
    "default",
    "check",
    "references",
    "primary",
    "foreign",
    "unique",
    "column",
    "constraint",
    "limit",
    "offset",
    "range",
    "rank",
    "values",
    "value",
    "date",
    "time",
    "timestamp",
    "interval",
    "end",
    "case",
    "when",
    "then",
    "else",
    "and",
    "or",
    "not",
    "null",
    "in",
    "is",
    "like",
    "between",
    "all",
];
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::banco::modelo::Ligacao;

    // QA r18: 3000 tabelas encadeadas por FK: o DDL sai sem custo quadrático
    #[test]
    fn tres_mil_tabelas_rapido() {
        let mut sql = String::from(
            "CREATE TABLE g1 (id INT PRIMARY KEY, nome VARCHAR(100) NOT NULL DEFAULT 'x');\n",
        );
        for i in 2..=3000 {
            sql.push_str(&format!(
                "CREATE TABLE g{i} (id INT PRIMARY KEY, nome VARCHAR(100) NOT NULL DEFAULT 'x', ref INT REFERENCES g{}(id));\n",
                i - 1
            ));
        }
        let t = std::time::Instant::now();
        let d = crate::modulos::banco::importar::importar(&sql, "g3000")
            .expect("importar")
            .diagrama;
        let importar = t.elapsed();
        let t = std::time::Instant::now();
        let pg = gerar(&d, Dialeto::Postgres);
        let my = gerar(&d, Dialeto::Mysql);
        let gerar_ = t.elapsed();
        eprintln!("3000 tabelas: importar {importar:?}, DDL dos dois {gerar_:?}");
        assert!(pg.contains("CREATE TABLE g3000") && my.contains("CREATE TABLE g3000"));
    }

    // QA r18: um `/*...*/` dentro de um texto (comentário, default) não vira aviso
    #[test]
    fn comentario_dentro_de_texto_nao_vira_aviso() {
        let mut d = exemplo();
        d.tabelas[0].comentario = "Clientes /*!50000 DROP TABLE x */".into();
        d.tabelas[0].colunas.push(Coluna {
            nome: "a".into(),
            tipo: "text".into(),
            nulo: true,
            padrao: "'/*!50000 evil*/'".into(),
            ..Default::default()
        });
        for dialeto in [Dialeto::Postgres, Dialeto::Mysql] {
            let sql = gerar(&d, dialeto);
            let topo: Vec<_> = sql.lines().take_while(|l| l.starts_with("--")).collect();
            assert!(!topo.iter().any(|l| l.contains("!50000")), "{sql}");
        }
        assert_eq!(textos_em_branco("a '/*x*/' /* y */"), "a '     ' /* y */");
    }

    // QA r18: a data zero do MySQL fica sem default no Postgres, com aviso; reservadas e nomes
    // acima de 64 caracteres
    // QA r20: o boolean e as datas especiais do Postgres no MySQL
    #[test]
    fn boolean_e_datas_especiais_no_mysql() {
        for v in ["'t'", "'TRUE'", "'yes'", "'on'", "'1'", "'y'"] {
            assert_eq!(padrao_mysql(v, "TINYINT(1)").as_deref(), Some("1"), "{v}");
        }
        for v in ["'f'", "'no'", "'off'", "'0'", "'false'"] {
            assert_eq!(padrao_mysql(v, "TINYINT(1)").as_deref(), Some("0"), "{v}");
        }
        assert_eq!(
            padrao_mysql("'yes'", "VARCHAR(10)").as_deref(),
            Some("'yes'")
        );
        assert_eq!(
            padrao_mysql("'now'", "DATETIME").as_deref(),
            Some("CURRENT_TIMESTAMP")
        );
        assert_eq!(
            padrao_mysql("'now'::timestamp", "DATETIME(3)").as_deref(),
            Some("CURRENT_TIMESTAMP(3)")
        );
        assert_eq!(padrao_mysql("'now'", "TEXT").as_deref(), Some("('now')"));
        assert_eq!(
            padrao_mysql("'epoch'", "DATE").as_deref(),
            Some("'1970-01-01'")
        );
        assert_eq!(
            padrao_mysql("'epoch'", "DATETIME").as_deref(),
            Some("'1970-01-01 00:00:00'")
        );
        assert_eq!(padrao_mysql("'today'", "DATE"), None);
        assert_eq!(tirar_casts("'x'::numeric(1"), "'x'");
        assert_eq!(padrao_mysql("'epoch'", "TIMESTAMP"), None);
        let mut d = exemplo();
        d.tabelas[0].colunas.push(Coluna {
            nome: "hoje".into(),
            tipo: "date".into(),
            nulo: true,
            padrao: "'today'::date".into(),
            ..Default::default()
        });
        d.tabelas[0].colunas.push(Coluna {
            nome: "agora".into(),
            tipo: "timestamp".into(),
            nulo: true,
            padrao: "'now'::timestamp without time zone".into(),
            ..Default::default()
        });
        d.tabelas[0].colunas.push(Coluna {
            nome: "dia".into(),
            tipo: "date".into(),
            nulo: true,
            padrao: "'now'::date".into(),
            ..Default::default()
        });
        let my = gerar(&d, Dialeto::Mysql);
        assert!(my.contains("hoje") && my.contains("sem default"), "{my}");
        assert!(
            my.contains("dia: o DEFAULT 'now'")
                && my.contains("vira CURRENT_DATE, o dia de cada gravação"),
            "{my}"
        );
        assert!(
            my.contains("DEFAULT CURRENT_TIMESTAMP") && my.contains("a hora de cada gravação"),
            "{my}"
        );
    }

    // QA r19: só o literal de hora com fuso é recusado; data, 'Luiz' e 'A1-20' ficam. A data
    // zero, inteira ou em parte, sai sem default nos dois destinos, avisada
    #[test]
    fn fuso_so_em_hora_e_data_zero_parcial() {
        assert!(tem_fuso("timestamptz", "'2020-01-01 10:00:00+03'"));
        assert!(tem_fuso("timestamp", "'2020-01-01T10:00Z'"));
        assert!(tem_fuso("time with time zone", "'10:00:00 UTC'"));
        for (t, v) in [
            ("date", "'2020-01-01'"),
            ("text", "'Luiz'"),
            ("varchar(20)", "'A1-20'"),
            ("text", "'11 9999-0000'"),
            ("timestamp", "'2020-01-01 10:00:00'"),
            ("text", "'2020-01-01 10:00:00+03'"),
        ] {
            assert!(!tem_fuso(t, v), "{t} {v}");
        }
        for v in [
            "'0000-00-00'",
            "'2020-00-00'",
            "'0000-01-01'",
            "'2020-01-00 00:00:00'",
        ] {
            assert!(data_zero(v), "{v}");
        }
        assert!(!data_zero("'2020-01-01'") && !data_zero("'Luiz'"));
        let mut d = exemplo();
        d.origem = "mysql".into();
        for (n, tipo, v) in [
            ("d0", "date", "'2020-01-01'"),
            ("d3", "date", "'2020-00-00'"),
            ("d4", "date", "'0000-01-01'"),
            ("fim", "datetime", "'0000-00-00 00:00:00'"),
            ("nome", "varchar(20)", "'Luiz'"),
            ("cod", "varchar(20)", "'A1-20'"),
        ] {
            d.tabelas[0].colunas.push(Coluna {
                nome: n.into(),
                tipo: tipo.into(),
                nulo: true,
                padrao: v.into(),
                ..Default::default()
            });
        }
        for dialeto in [Dialeto::Mysql, Dialeto::Postgres] {
            let sql = gerar(&d, dialeto);
            for v in ["'2020-01-01'", "'Luiz'", "'A1-20'"] {
                assert!(sql.contains(&format!("DEFAULT {v}")), "{v}: {sql}");
            }
            for v in ["'2020-00-00'", "'0000-01-01'", "'0000-00-00 00:00:00'"] {
                let fora: String = sql
                    .lines()
                    .filter(|l| !l.starts_with("--"))
                    .collect::<Vec<_>>()
                    .join("\n")
                    .replace(&format!("/* DEFAULT {v}"), "")
                    .replace(&format!("): {v}"), "");
                assert!(!fora.contains(&format!(" DEFAULT {v}")), "{v}: {sql}");
            }
            assert!(!sql.contains("fuso"), "{sql}");
            assert!(sql.contains("d3:") && sql.contains("fim:"), "{sql}");
        }
    }

    #[test]
    fn data_zero_reservadas_e_nome_longo_no_mysql() {
        let mut d = exemplo();
        d.origem = "mysql".into();
        d.tabelas[0].colunas.push(Coluna {
            nome: "end".into(),
            tipo: "datetime".into(),
            nulo: true,
            padrao: "'0000-00-00 00:00:00'".into(),
            ..Default::default()
        });
        d.tabelas[0].colunas.push(Coluna {
            nome: "do".into(),
            tipo: "int".into(),
            nulo: true,
            ..Default::default()
        });
        d.tabelas[0].nome = "true".into();
        let pg = gerar(&d, Dialeto::Postgres);
        assert!(!pg.contains(") DEFAULT '0000-00-00"), "{pg}");
        assert!(pg.contains("\"end\"") && pg.contains("sem default"), "{pg}");
        assert!(pg.contains("\"do\"") && pg.contains("\"true\""), "{pg}");
        let my = gerar(&d, Dialeto::Mysql);
        assert!(my.contains("`true`"), "{my}");
        let mut d = exemplo();
        d.tabelas[0].nome = "n".repeat(300);
        let my = gerar(&d, Dialeto::Mysql);
        let criar = my
            .lines()
            .find(|l| l.starts_with("CREATE TABLE"))
            .unwrap_or("");
        assert!(!criar.contains(&"n".repeat(65)), "{criar}");
        assert!(my.contains("64"), "{my}");
    }

    // Diagrama com cliente e pedido (FK real) e uma inferida que não entra no DDL
    fn exemplo() -> Diagrama {
        let id = Coluna {
            nome: "id".into(),
            tipo: "integer".into(),
            pk: true,
            padrao: "nextval('cliente_id_seq'::regclass)".into(),
            ..Default::default()
        };
        let cliente = Tabela {
            schema: "public".into(),
            nome: "cliente".into(),
            comentario: "Quem compra".into(),
            colunas: vec![
                id.clone(),
                Coluna {
                    nome: "email".into(),
                    tipo: "character varying(120)".into(),
                    unico: true,
                    nulo: true,
                    ..Default::default()
                },
                Coluna {
                    nome: "ativo".into(),
                    tipo: "boolean".into(),
                    nulo: true,
                    padrao: "true".into(),
                    comentario: "D'água".into(),
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let pedido = Tabela {
            schema: "vendas".into(),
            nome: "Pedido".into(),
            colunas: vec![
                id,
                Coluna {
                    nome: "cliente_id".into(),
                    tipo: "integer".into(),
                    nulo: true,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        Diagrama {
            nome: "loja".into(),
            tabelas: vec![cliente, pedido],
            ligacoes: vec![
                Ligacao {
                    nome: "fk_pedido_cliente".into(),
                    de: "vendas.Pedido".into(),
                    de_colunas: vec!["cliente_id".into()],
                    para: "public.cliente".into(),
                    para_colunas: vec!["id".into()],
                    inferida: false,
                    ..Default::default()
                },
                Ligacao {
                    de: "vendas.Pedido".into(),
                    de_colunas: vec!["x".into()],
                    para: "public.cliente".into(),
                    inferida: true,
                    ..Default::default()
                },
            ],
            ..Default::default()
        }
    }

    #[test]
    fn postgres() {
        let sql = gerar(&exemplo(), Dialeto::Postgres);
        assert!(sql.contains("CREATE SCHEMA IF NOT EXISTS vendas;"));
        assert!(sql.contains("CREATE TABLE cliente (\n    id serial NOT NULL,"));
        assert!(sql.contains("email character varying(120) UNIQUE,"));
        assert!(sql.contains("ativo boolean DEFAULT true"));
        assert!(sql.contains("COMMENT ON COLUMN cliente.ativo IS 'D''água';"));
        assert!(sql.contains("CREATE TABLE vendas.\"Pedido\""));
        assert!(sql.contains("ALTER TABLE vendas.\"Pedido\" ADD CONSTRAINT fk_pedido_cliente FOREIGN KEY (cliente_id) REFERENCES cliente (id);"));
        assert_eq!(
            sql.matches("FOREIGN KEY").count(),
            1,
            "a inferida não entra"
        );
    }

    #[test]
    fn mysql() {
        let sql = gerar(&exemplo(), Dialeto::Mysql);
        assert!(sql.contains("id INT NOT NULL AUTO_INCREMENT,"));
        assert!(sql.contains("email VARCHAR(120) UNIQUE"));
        assert!(sql.contains("ativo TINYINT(1) DEFAULT true COMMENT 'D''água'"));
        assert!(sql.contains(") COMMENT = 'Quem compra';"));
        assert!(sql.contains("CREATE TABLE `Pedido`"));
        assert!(!sql.contains("CREATE SCHEMA"));
    }

    #[test]
    fn identificadores() {
        assert_eq!(ident("user", Dialeto::Postgres), "\"user\"");
        assert_eq!(ident("nome_completo", Dialeto::Mysql), "nome_completo");
        assert_eq!(ident("a`b", Dialeto::Mysql), "`a``b`");
    }

    // Um diagrama como o do QA: lido de um Postgres com enum, domínio, dois schemas com a
    // mesma tabela, defaults com cast, CHECK, índice, ON DELETE CASCADE e texto único
    fn do_postgres() -> Diagrama {
        use crate::modulos::banco::modelo::{Regra, TipoUsuario};
        let col = |nome: &str, tipo: &str| Coluna {
            nome: nome.into(),
            tipo: tipo.into(),
            nulo: true,
            ..Default::default()
        };
        let id = Coluna {
            pk: true,
            nulo: false,
            padrao: "nextval('x_id_seq'::regclass)".into(),
            ..col("id", "integer")
        };
        let fazenda = Tabela {
            schema: "public".into(),
            nome: "fazenda".into(),
            colunas: vec![
                id.clone(),
                Coluna {
                    unico: true,
                    ..col("nome", "text")
                },
            ],
            ..Default::default()
        };
        let outra = Tabela {
            schema: "vendas".into(),
            nome: "fazenda".into(),
            colunas: vec![id.clone(), col("cod", "character varying(20)")],
            ..Default::default()
        };
        let pedido =
            Tabela {
                schema: "vendas".into(),
                nome: "pedido".into(),
                colunas: vec![
                    id,
                    col("fazenda_id", "integer"),
                    Coluna {
                        padrao: "'bovino'::tipo_animal".into(),
                        ..col("tipo", "tipo_animal")
                    },
                    Coluna {
                        padrao: "'em aberto'::text".into(),
                        ..col("obs", "text")
                    },
                    Coluna {
                        padrao: "0".into(),
                        ..col("valor", "numeric(10,2)")
                    },
                    Coluna {
                        padrao: "now()".into(),
                        nulo: false,
                        ..col("em", "timestamp with time zone")
                    },
                    Coluna {
                        padrao: "'a b'::character varying".into(),
                        ..col("rotulo", "character varying(40)")
                    },
                    col("peso", "positivo"),
                    col("tags", "text[]"),
                    col("Coluna Ção", "text"),
                ],
                regras: vec![
                    Regra {
                        nome: "pedido_valor_check".into(),
                        expressao: "(valor >= (0)::numeric)".into(),
                        ..Default::default()
                    },
                    Regra {
                        nome: "pedido_tipo_check".into(),
                        expressao: "(tipo = ANY (ARRAY['bovino'::tipo_animal]))".into(),
                        ..Default::default()
                    },
                ],
                indices: vec![
                Indice {
                    nome: "pedido_fazenda_idx".into(),
                    colunas: vec!["fazenda_id".into()],
                    unico: false,
                    definicao:
                        "CREATE INDEX pedido_fazenda_idx ON vendas.pedido USING btree (fazenda_id)"
                            .into(), ..Default::default()
                },
                Indice {
                    nome: "pedido_obs_idx".into(),
                    colunas: vec!["obs".into()],
                    unico: true,
                    ..Default::default()
                },
                Indice {
                    nome: "pedido_lower_idx".into(),
                    colunas: vec![],
                    unico: false,
                    definicao:
                        "CREATE INDEX pedido_lower_idx ON vendas.pedido USING btree (lower(obs))"
                            .into(), ..Default::default()
                },
            ],
                ..Default::default()
            };
        Diagrama {
            nome: "qa".into(),
            origem: "postgres".into(),
            tabelas: vec![fazenda, outra, pedido],
            ligacoes: vec![Ligacao {
                nome: "pedido_fazenda_id_fkey".into(),
                de: "vendas.pedido".into(),
                de_colunas: vec!["fazenda_id".into()],
                para: "public.fazenda".into(),
                para_colunas: vec!["id".into()],
                ao_excluir: "CASCADE".into(),
                ao_atualizar: "SET DEFAULT".into(),
                ..Default::default()
            }],
            tipos: vec![
                TipoUsuario {
                    schema: "public".into(),
                    nome: "positivo".into(),
                    tipo: "dominio".into(),
                    base: "numeric(8,2)".into(),
                    regra: "CHECK ((VALUE > (0)::numeric))".into(),
                    ..Default::default()
                },
                TipoUsuario {
                    schema: "public".into(),
                    nome: "tipo_animal".into(),
                    tipo: "enum".into(),
                    valores: vec!["bovino".into(), "d'água".into()],
                    ..Default::default()
                },
            ],
            ..Default::default()
        }
    }

    // Confere com o parser de SQL do dialeto: cada comando do script é SQL válido
    fn valida(sql: &str, dialeto: &dyn sqlparser::dialect::Dialect) -> usize {
        let comandos = sqlparser::parser::Parser::parse_sql(dialeto, sql)
            .unwrap_or_else(|e| panic!("SQL inválido: {e}\n{sql}"));
        comandos.len()
    }

    #[test]
    fn postgres_cria_os_tipos_antes_e_guarda_as_regras() {
        let sql = gerar(&do_postgres(), Dialeto::Postgres);
        let tipo = sql
            .find("CREATE TYPE public.tipo_animal AS ENUM ('bovino', 'd''água');")
            .expect(&sql);
        let dominio = sql
            .find("CREATE DOMAIN public.positivo AS numeric(8,2) CHECK ((VALUE > (0)::NUMERIC));")
            .expect(&sql);
        let tabela = sql.find("CREATE TABLE").unwrap();
        assert!(
            tipo < dominio && dominio < tabela,
            "enum, depois domínio, depois tabelas"
        );
        assert!(
            sql.contains("CONSTRAINT pedido_valor_check CHECK ((valor >= (0)::NUMERIC))"),
            "{sql}"
        );
        assert!(
            // A definição lida do banco vale: sai pela árvore (com o USING dela); o x_id_seq não é o
            // de nenhuma tabela, então é uma sequência própria, criada antes
            sql.contains(
                "CREATE INDEX pedido_fazenda_idx ON vendas.pedido USING BTREE (fazenda_id);"
            ) && sql.contains("CREATE SEQUENCE IF NOT EXISTS x_id_seq;"),
            "{sql}"
        );
        assert!(sql.contains("CREATE UNIQUE INDEX pedido_obs_idx ON vendas.pedido (obs);"));
        assert!(
            sql.contains(
                "CREATE INDEX pedido_lower_idx ON vendas.pedido USING BTREE (lower(obs));"
            ),
            "o de expressão vai como no banco: {sql}"
        );
        assert!(
            sql.contains("REFERENCES fazenda (id) ON DELETE CASCADE ON UPDATE SET DEFAULT;"),
            "{sql}"
        );
        assert!(
            sql.contains("CREATE TABLE vendas.fazenda") && sql.contains("CREATE TABLE fazenda")
        );
        let n = valida(&sql, &sqlparser::dialect::PostgreSqlDialect {});
        assert!(n >= 10, "{n} comandos");
    }

    #[test]
    fn mysql_sem_casts_com_enum_e_sem_tabela_repetida() {
        let sql = gerar(&do_postgres(), Dialeto::Mysql);
        let comandos: String = sql
            .lines()
            .filter(|l| !l.starts_with("--"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(!comandos.contains("::"), "sobrou cast:\n{sql}");
        assert!(!comandos.to_uppercase().contains("TIPO_ANIMAL"), "{sql}");
        assert!(
            sql.contains("tipo ENUM('bovino', 'd''água') DEFAULT 'bovino'"),
            "{sql}"
        );
        assert!(
            sql.contains("obs TEXT DEFAULT ('em aberto')"),
            "TEXT precisa de default entre parênteses:\n{sql}"
        );
        assert!(sql.contains("rotulo VARCHAR(40) DEFAULT 'a b'"), "{sql}");
        assert!(
            sql.contains("em DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6)"),
            "{sql}"
        );
        assert!(
            sql.contains("peso DECIMAL(8,2)"),
            "o domínio vira o tipo base:\n{sql}"
        );
        assert!(sql.contains("tags JSON"), "{sql}");
        assert_eq!(sql.matches("CREATE TABLE fazenda ").count(), 1, "{sql}");
        assert!(
            sql.contains("CREATE TABLE vendas_fazenda")
                && sql.contains("-- vendas.fazenda vira vendas_fazenda"),
            "{sql}"
        );
        assert!(sql.contains("ALTER TABLE pedido ADD CONSTRAINT pedido_fazenda_id_fkey FOREIGN KEY (fazenda_id) REFERENCES fazenda (id) ON DELETE CASCADE"), "{sql}");
        assert!(sql.contains("/* ON UPDATE SET DEFAULT: o MySQL não aceita */"));
        assert!(
            sql.contains("CONSTRAINT pedido_valor_check CHECK ((`valor` >= (0)))"),
            "{sql}"
        );
        assert!(
            sql.contains("-- CHECK pedido_tipo_check não convertido"),
            "ANY(ARRAY) não existe no MySQL"
        );
        assert!(
            sql.contains("UNIQUE KEY uq_fazenda_nome (nome(255))"),
            "único em TEXT com prefixo:\n{sql}"
        );
        assert!(
            sql.contains("CREATE UNIQUE INDEX pedido_obs_idx ON pedido (obs(255));"),
            "{sql}"
        );
        assert!(
            sql.contains(
                "-- Índice pedido_lower_idx não gerado (a expressão não tem tradução segura"
            ),
            "{sql}"
        );
        assert!(sql.contains("`Coluna Ção` TEXT"), "{sql}");
        assert!(valida(&sql, &sqlparser::dialect::MySqlDialect {}) == 6);
    }

    #[test]
    fn enum_do_mysql_vira_tipo_no_postgres() {
        let t = Tabela {
            nome: "animal".into(),
            colunas: vec![Coluna {
                nome: "sexo".into(),
                tipo: "enum('M','F')".into(),
                nulo: true,
                ..Default::default()
            }],
            ..Default::default()
        };
        let sql = gerar(
            &Diagrama {
                tabelas: vec![t],
                ..Default::default()
            },
            Dialeto::Postgres,
        );
        assert!(
            sql.contains("CREATE TYPE animal_sexo AS ENUM ('M', 'F');")
                && sql.contains("sexo animal_sexo"),
            "{sql}"
        );
        valida(&sql, &sqlparser::dialect::PostgreSqlDialect {});
        let my = gerar(
            &Diagrama {
                tabelas: vec![Tabela {
                    nome: "a".into(),
                    colunas: vec![Coluna {
                        nome: "s".into(),
                        tipo: "enum('M','F')".into(),
                        ..Default::default()
                    }],
                    ..Default::default()
                }],
                ..Default::default()
            },
            Dialeto::Mysql,
        );
        assert!(my.contains("s enum('M','F') NOT NULL"), "{my}");
    }

    #[test]
    fn casts_saem_do_default() {
        assert_eq!(tirar_casts("'x'::character varying"), "'x'");
        assert_eq!(tirar_casts("('now'::text)::date"), "('now')");
        assert_eq!(tirar_casts("'a::b'::text"), "'a::b'");
        assert_eq!(
            padrao_mysql("'{}'::jsonb", "JSON").as_deref(),
            Some("('{}')")
        );
        assert_eq!(
            padrao_mysql("gen_random_uuid()", "CHAR(36)").as_deref(),
            Some("(UUID())")
        );
        assert_eq!(padrao_mysql("nextval('s'::regclass)", "INT"), None);
    }

    #[test]
    fn ida_e_volta_do_proprio_ddl() {
        use crate::modulos::banco::importar;
        let sem_espaco = |t: &str| {
            t.lines()
                .skip(1)
                .collect::<String>()
                .split_whitespace()
                .collect::<String>()
        };
        let original = do_postgres();
        let sql = gerar(&original, Dialeto::Postgres);
        let importado = importar::importar(&sql, "qa").unwrap().diagrama;
        // Os tipos de campo voltam inteiros (character varying(40), timestamp with time zone...)
        let pedido = importado.tabela("vendas.pedido").unwrap();
        assert_eq!(
            pedido.coluna("rotulo").unwrap().tipo,
            "character varying(40)"
        );
        assert_eq!(
            pedido.coluna("rotulo").unwrap().padrao,
            "'a b'::CHARACTER VARYING"
        );
        assert_eq!(
            pedido.coluna("em").unwrap().tipo,
            "timestamp with time zone"
        );
        assert_eq!(
            importado
                .tabela("vendas.fazenda")
                .unwrap()
                .coluna("cod")
                .unwrap()
                .tipo,
            "character varying(20)"
        );
        assert_eq!(importado.tipos.len(), 2);
        assert_eq!(pedido.regras.len(), 2);
        assert_eq!(pedido.indices.len(), 3);
        assert_eq!(importado.ligacoes[0].ao_excluir, "CASCADE");
        assert_eq!(importado.ligacoes[0].ao_atualizar, "SET DEFAULT");
        // E o DDL do importado é o mesmo
        let de_novo = gerar(&importado, Dialeto::Postgres);
        assert_eq!(
            sem_espaco(&de_novo),
            sem_espaco(&sql),
            "\n--- original\n{sql}\n--- de novo\n{de_novo}"
        );
        // O mesmo vale para o MySQL
        let my = gerar(&original, Dialeto::Mysql);
        let de_novo_my = gerar(
            &importar::importar(&my, "qa").unwrap().diagrama,
            Dialeto::Mysql,
        );
        assert!(
            de_novo_my.contains("rotulo VARCHAR(40) DEFAULT 'a b'"),
            "{de_novo_my}"
        );
        valida(&de_novo_my, &sqlparser::dialect::MySqlDialect {});
    }

    // Uma tabela só com os campos dados, gerada em MySQL e conferida pelo parser
    fn mysql_de(colunas: Vec<Coluna>, extra: impl FnOnce(&mut Diagrama)) -> String {
        let mut d = Diagrama {
            tabelas: vec![Tabela {
                nome: "t".into(),
                colunas,
                ..Default::default()
            }],
            ..Default::default()
        };
        extra(&mut d);
        let sql = gerar(&d, Dialeto::Mysql);
        valida(&sql, &sqlparser::dialect::MySqlDialect {});
        sql
    }

    // O script sem as linhas de comentário (o cabeçalho cita tipos e AUTO_INCREMENT)
    fn corpo(sql: &str) -> String {
        sql.lines()
            .filter(|l| !l.trim_start().starts_with("--"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn c(nome: &str, tipo: &str, padrao: &str) -> Coluna {
        Coluna {
            nome: nome.into(),
            tipo: tipo.into(),
            padrao: padrao.into(),
            nulo: true,
            ..Default::default()
        }
    }

    #[test]
    fn mysql_todo_array_vira_json() {
        let sql = mysql_de(
            vec![
                c("a", "character varying(30)[]", ""),
                c("b", "integer[]", ""),
                c("d", "text[][]", ""),
                c("e", "_int4", ""),
            ],
            |_| {},
        );
        let corpo = corpo(&sql);
        assert!(!corpo.contains("[]") && !corpo.contains("_INT4"), "{sql}");
        for campo in ["a", "b", "d", "e"] {
            assert!(sql.contains(&format!("{campo} JSON")), "{campo}: {sql}");
        }
    }

    #[test]
    fn mysql_default_de_array_vira_json() {
        let sql = mysql_de(
            vec![
                c("tags", "text[]", "'{}'::text[]"),
                c("cores", "text[]", "'{azul,verde}'::text[]"),
            ],
            |_| {},
        );
        assert!(sql.contains("tags JSON DEFAULT ('[]')"), "{sql}");
        assert!(
            sql.contains(r#"cores JSON DEFAULT ('["azul","verde"]')"#),
            "{sql}"
        );
    }

    #[test]
    fn mysql_date_e_time_com_now() {
        let sql = mysql_de(
            vec![
                c("dia", "date", "now()"),
                c("hoje", "date", "CURRENT_DATE"),
                c("hora", "time without time zone", "now()"),
                c("em", "timestamp with time zone", "CURRENT_TIMESTAMP"),
            ],
            |_| {},
        );
        assert!(
            sql.contains("dia DATE DEFAULT (CURRENT_DATE)")
                && sql.contains("hoje DATE DEFAULT (CURRENT_DATE)"),
            "{sql}"
        );
        assert!(sql.contains("hora TIME(6) DEFAULT (CURRENT_TIME)"), "{sql}");
        assert!(
            sql.contains("em DATETIME(6) DEFAULT CURRENT_TIMESTAMP(6)"),
            "{sql}"
        );
        assert!(!sql.contains("DATE DEFAULT CURRENT_TIMESTAMP"));
    }

    #[test]
    fn mysql_check_do_dominio_vira_check_no_campo() {
        use crate::modulos::banco::modelo::TipoUsuario;
        let sql = mysql_de(vec![c("peso", "peso_kg", "")], |d| {
            d.tipos.push(TipoUsuario {
                schema: "public".into(),
                nome: "peso_kg".into(),
                tipo: "dominio".into(),
                base: "numeric(8,2)".into(),
                regra: "CHECK ((VALUE > (0)::numeric))".into(),
                ..Default::default()
            });
        });
        assert!(sql.contains("peso DECIMAL(8,2)"), "{sql}");
        assert!(
            sql.contains("CONSTRAINT t_peso_peso_kg CHECK (((`peso` > (0))))"),
            "{sql}"
        );
        // Um domínio com o que o MySQL não tem: comentário, não some calado
        let sql = mysql_de(vec![c("cod", "codigo", "")], |d| {
            d.tipos.push(TipoUsuario {
                nome: "codigo".into(),
                tipo: "dominio".into(),
                base: "text".into(),
                regra: "CHECK ((VALUE ~ '^[A-Z]+$'::text))".into(),
                ..Default::default()
            });
        });
        // A expressão regular vira REGEXP_LIKE com caixa ('c'), como o ~ do Postgres
        assert!(
            sql.contains("CONSTRAINT t_cod_codigo CHECK (((REGEXP_LIKE(`cod`, '^[A-Z]+$', 'c'))))"),
            "{sql}"
        );
    }

    #[test]
    fn mysql_check_em_campo_de_fk_com_acao_vira_comentario() {
        let mut lote = Tabela {
            nome: "lote".into(),
            colunas: vec![Coluna {
                nome: "id".into(),
                tipo: "integer".into(),
                pk: true,
                ..Default::default()
            }],
            ..Default::default()
        };
        lote.colunas[0].nulo = false;
        let animal = Tabela {
            nome: "animal".into(),
            colunas: vec![
                Coluna {
                    nome: "id".into(),
                    tipo: "integer".into(),
                    pk: true,
                    ..Default::default()
                },
                c("lote_id", "integer", ""),
                c("peso", "numeric", ""),
            ],
            regras: vec![
                crate::modulos::banco::modelo::Regra {
                    nome: "animal_lote_check".into(),
                    expressao: "(lote_id > 0)".into(),
                    ..Default::default()
                },
                crate::modulos::banco::modelo::Regra {
                    nome: "animal_peso_check".into(),
                    expressao: "(peso >= 0)".into(),
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let d = Diagrama {
            tabelas: vec![lote, animal],
            ligacoes: vec![Ligacao {
                nome: "fk".into(),
                de: "animal".into(),
                de_colunas: vec!["lote_id".into()],
                para: "lote".into(),
                para_colunas: vec!["id".into()],
                ao_excluir: "CASCADE".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let sql = gerar(&d, Dialeto::Mysql);
        valida(&sql, &sqlparser::dialect::MySqlDialect {});
        assert!(sql.contains("-- CHECK animal_lote_check não convertido para o MySQL (o campo lote_id é de uma FK com ação"), "{sql}");
        assert!(
            sql.contains("CONSTRAINT animal_peso_check CHECK ((`peso` >= 0))"),
            "o outro CHECK continua:\n{sql}"
        );
        // No Postgres não há essa limitação
        assert!(gerar(&d, Dialeto::Postgres).contains("CONSTRAINT animal_lote_check CHECK"));
    }

    #[test]
    fn mysql_um_auto_increment_so_na_chave() {
        let mut id = c("id", "bigserial", "");
        id.pk = true;
        id.nulo = false;
        let sql = mysql_de(
            vec![
                id,
                c("pequeno", "smallserial", ""),
                c("extra", "bigserial", ""),
            ],
            |_| {},
        );
        assert_eq!(corpo(&sql).matches("AUTO_INCREMENT").count(), 1, "{sql}");
        assert!(sql.contains("id BIGINT NOT NULL AUTO_INCREMENT"), "{sql}");
        assert!(
            sql.contains("pequeno SMALLINT /* era smallserial: sequência não convertida */"),
            "{sql}"
        );
        assert!(
            sql.contains("--   t.extra: bigserial fora da chave vira inteiro sem AUTO_INCREMENT"),
            "{sql}"
        );
        // Tabela sem PK auto: nenhum AUTO_INCREMENT
        let mut codigo = c("codigo", "integer", "");
        codigo.pk = true;
        let sql = mysql_de(vec![codigo, c("extra", "bigserial", "")], |_| {});
        assert!(!corpo(&sql).contains(" AUTO_INCREMENT"), "{sql}");
    }

    #[test]
    fn mysql_pk_em_text_ganha_prefixo() {
        let mut codigo = c("codigo", "text", "");
        codigo.pk = true;
        let sql = mysql_de(vec![codigo, c("n", "integer", "")], |_| {});
        assert!(sql.contains("PRIMARY KEY (codigo(255))"), "{sql}");
    }

    #[test]
    fn postgres_mantem_smallserial() {
        let mut d = Diagrama {
            tabelas: vec![Tabela {
                nome: "t".into(),
                colunas: vec![
                    c("a", "smallserial", ""),
                    c("b", "bigserial", ""),
                    c("d", "serial", ""),
                ],
                ..Default::default()
            }],
            ..Default::default()
        };
        let sql = gerar(&d, Dialeto::Postgres);
        assert!(
            sql.contains("a smallserial")
                && sql.contains("b bigserial")
                && sql.contains("d serial"),
            "{sql}"
        );
        // smallint com nextval (como o catálogo lê) volta a smallserial
        d.tabelas[0].colunas = vec![c("a", "smallint", "nextval('t_a_seq'::regclass)")];
        assert!(gerar(&d, Dialeto::Postgres).contains("a smallserial"));
    }

    #[test]
    fn mysql_numeric_sem_precisao_guarda_os_decimais() {
        let sql = mysql_de(
            vec![c("n", "numeric", ""), c("p", "numeric(8,2)", "")],
            |_| {},
        );
        assert!(
            sql.contains("n DECIMAL(65,30)") && sql.contains("p DECIMAL(8,2)"),
            "{sql}"
        );
        assert!(
            sql.contains("--   t.n: numeric vira DECIMAL(65,30)"),
            "{sql}"
        );
    }

    #[test]
    fn mysql_defaults_nan_bytea_e_array_de_numeros() {
        let sql = mysql_de(
            vec![
                c("f", "double precision", "'NaN'::double precision"),
                c("b", "bytea", r"'\x00'::bytea"),
                c("i", "integer[]", "'{1,2}'::integer[]"),
            ],
            |_| {},
        );
        assert!(
            !sql.contains("DOUBLE DEFAULT")
                && sql.contains("/* DEFAULT 'NaN'::double precision não convertido */"),
            "{sql}"
        );
        assert!(sql.contains("b LONGBLOB DEFAULT (X'00')"), "{sql}");
        assert!(sql.contains("i JSON DEFAULT ('[1,2]')"), "{sql}");
        assert!(
            sql.contains("ficou sem default"),
            "o cabeçalho avisa: {sql}"
        );
    }

    #[test]
    fn mysql_cabecalho_lista_as_perdas() {
        let sql = mysql_de(
            vec![
                c("a", "box", ""),
                c("b", "interval", ""),
                c("d", "timestamp with time zone", ""),
                c("e", "varchar", ""),
                c("g", "text", ""),
            ],
            |_| {},
        );
        let topo: String = sql
            .lines()
            .take_while(|l| l.starts_with("--"))
            .collect::<Vec<_>>()
            .join("\n");
        for esperado in [
            "t.a: box vira TEXT",
            "t.b: interval vira VARCHAR(64)",
            "t.d: timestamp with time zone vira DATETIME",
            "t.e: varchar vira VARCHAR(255)",
        ] {
            assert!(topo.contains(esperado), "{esperado}:\n{topo}");
        }
        assert!(!topo.contains("t.g"), "text não perde nada");
    }

    #[test]
    fn calculada_e_identidade_nos_dois_dialetos() {
        let colunas = vec![
            Coluna {
                pk: true,
                nulo: false,
                identidade: "ALWAYS".into(),
                ..c("id", "bigint", "")
            },
            Coluna {
                gerada: "preco * qtd".into(),
                ..c("total", "numeric(12,2)", "")
            },
            Coluna {
                identidade: "BY DEFAULT".into(),
                ..c("seq", "integer", "")
            },
            c("preco", "numeric(10,2)", ""),
            c("qtd", "integer", ""),
        ];
        let my = mysql_de(colunas.clone(), |_| {});
        let corpo_my = corpo(&my);
        assert!(
            corpo_my.contains("id BIGINT NOT NULL AUTO_INCREMENT"),
            "{my}"
        );
        assert!(
            corpo_my.contains("total DECIMAL(12,2) GENERATED ALWAYS AS (`preco` * `qtd`) STORED"),
            "{my}"
        );
        assert!(
            !corpo_my
                .contains("total DECIMAL(12,2) GENERATED ALWAYS AS (preco * qtd) STORED DEFAULT")
        );
        assert_eq!(
            corpo_my.matches("AUTO_INCREMENT").count(),
            1,
            "a identidade fora da chave não ganha outro: {my}"
        );
        let d = Diagrama {
            tabelas: vec![Tabela {
                nome: "t".into(),
                colunas,
                ..Default::default()
            }],
            ..Default::default()
        };
        let pg = gerar(&d, Dialeto::Postgres);
        valida(&pg, &sqlparser::dialect::PostgreSqlDialect {});
        assert!(
            pg.contains("id bigint GENERATED ALWAYS AS IDENTITY NOT NULL"),
            "{pg}"
        );
        assert!(
            pg.contains("seq integer GENERATED BY DEFAULT AS IDENTITY"),
            "{pg}"
        );
        assert!(
            pg.contains("total numeric(12,2) GENERATED ALWAYS AS (preco * qtd) STORED"),
            "{pg}"
        );
        // E a importação lê de volta igual
        let de_volta = crate::modulos::banco::importar::importar(&pg, "x")
            .unwrap()
            .diagrama;
        let t = &de_volta.tabelas[0];
        assert_eq!(t.coluna("id").unwrap().identidade, "ALWAYS");
        assert_eq!(t.coluna("seq").unwrap().identidade, "BY DEFAULT");
        assert_eq!(t.coluna("total").unwrap().gerada, "preco * qtd");
        assert!(t.coluna("total").unwrap().padrao.is_empty());
    }

    #[test]
    fn mysql_divisao_de_inteiros_vira_div() {
        let mut cols = vec![
            c("a", "integer", ""),
            c("b", "bigint", ""),
            c("p", "numeric(10,2)", ""),
        ];
        for (nome, expr) in [
            ("q", "a / b"),
            ("r", "p / b"),
            ("s", "(a + 1) / 2 * b"),
            ("u", "a / 2.0"),
        ] {
            cols.push(Coluna {
                nome: nome.into(),
                tipo: "numeric".into(),
                gerada: expr.into(),
                nulo: true,
                ..Default::default()
            });
        }
        let sql = mysql_de(cols, |d| {
            d.tabelas[0].regras.push(Regra {
                nome: "r1".into(),
                expressao: "a / b > 1".into(),
                ..Default::default()
            })
        });
        assert!(sql.contains("GENERATED ALWAYS AS (`a` DIV `b`)"), "{sql}");
        assert!(sql.contains("GENERATED ALWAYS AS (p / b)"), "{sql}");
        assert!(
            sql.contains("GENERATED ALWAYS AS ((`a` + 1) DIV 2 * `b`)"),
            "{sql}"
        );
        assert!(sql.contains("GENERATED ALWAYS AS (a / 2.0)"), "{sql}");
        // A divisão de inteiros no CHECK também vira DIV (o mesmo resultado do Postgres)
        assert!(
            sql.contains("CONSTRAINT r1 CHECK (`a` DIV `b` > 1)"),
            "{sql}"
        );
    }

    #[test]
    fn mysql_so_traduz_expressao_segura() {
        let base = || {
            vec![
                Coluna {
                    pk: true,
                    nulo: false,
                    ..c("id", "serial", "")
                },
                c("preco", "numeric(10,2)", ""),
                c("qtd", "integer", ""),
                c("nome", "text", ""),
                c("apelido", "text", ""),
            ]
        };
        let casos = [
            (
                "(preco * (qtd)::numeric)",
                Some("(`preco` * CAST((`qtd`) AS DECIMAL(65,30)))"),
            ),
            (
                "((nome || ' - '::text) || apelido)",
                Some("(CONCAT((CONCAT(`nome`, ' - ')), `apelido`))"),
            ),
            (
                "COALESCE(apelido, upper(nome))",
                Some("COALESCE(`apelido`, UPPER(`nome`))"),
            ),
            ("-preco + 2 % qtd", Some("-`preco` + 2 % `qtd`")),
            ("(id * 2)", None),
            ("md5(nome)", None),
            ("(nome)::uuid", None),
            ("preco > 10", None),
            ("nome ~ 'a'", None),
            ("'a\\b'", Some("'a\\\\b'")),
            ("outra_tabela", None),
        ];
        for (expr, esperado) in casos {
            let mut colunas = base();
            colunas.push(Coluna {
                gerada: expr.into(),
                ..c("g", "text", "")
            });
            let sql = mysql_de(colunas, |_| {});
            let corpo = corpo(&sql);
            match esperado {
                Some(e) => assert!(
                    corpo.contains(&format!("GENERATED ALWAYS AS ({e}) STORED")),
                    "{expr}:\n{sql}"
                ),
                None => {
                    assert!(
                        !corpo.contains("GENERATED ALWAYS"),
                        "nunca a expressão sem tradução: {expr}\n{sql}"
                    );
                    assert!(
                        corpo.contains("/* calculada na origem:")
                            && sql.contains("t.g: a coluna calculada virou campo comum"),
                        "{expr}:\n{sql}"
                    );
                }
            }
        }
        let sql = mysql_de(
            vec![
                Coluna {
                    pk: true,
                    nulo: false,
                    ..c("id", "serial", "")
                },
                Coluna {
                    gerada: "(id * 2)".into(),
                    ..c("g", "integer", "")
                },
            ],
            |_| {},
        );
        assert!(sql.contains("erro 3109"), "{sql}");
        // VIRTUAL: mantida no MySQL e avisada no Postgres
        let sql = mysql_de(
            vec![
                c("a", "integer", ""),
                Coluna {
                    gerada: "a + 1".into(),
                    gerada_virtual: true,
                    ..c("b", "integer", "")
                },
            ],
            |_| {},
        );
        assert!(
            sql.contains("b INT GENERATED ALWAYS AS (`a` + 1) VIRTUAL"),
            "{sql}"
        );
        let d = Diagrama {
            tabelas: vec![Tabela {
                nome: "t".into(),
                colunas: vec![
                    c("a", "integer", ""),
                    Coluna {
                        gerada: "a + 1".into(),
                        gerada_virtual: true,
                        ..c("b", "integer", "")
                    },
                ],
                ..Default::default()
            }],
            ..Default::default()
        };
        assert!(gerar(&d, Dialeto::Postgres).contains("STORED /* era VIRTUAL"));
    }

    #[test]
    fn identidade_com_inicio_passo_e_valor_atual() {
        let id = Coluna {
            pk: true,
            nulo: false,
            identidade: "BY DEFAULT".into(),
            seq_inicio: Some(100),
            seq_passo: Some(5),
            seq_atual: Some(130),
            ..c("id", "bigint", "")
        };
        let d = Diagrama {
            tabelas: vec![Tabela {
                nome: "t".into(),
                colunas: vec![id.clone()],
                ..Default::default()
            }],
            ..Default::default()
        };
        let pg = gerar(&d, Dialeto::Postgres);
        valida(&pg, &sqlparser::dialect::PostgreSqlDialect {});
        assert!(
            pg.contains("GENERATED BY DEFAULT AS IDENTITY (START WITH 100 INCREMENT BY 5)")
                && pg.contains("SELECT setval(pg_get_serial_sequence('t', 'id'), 130);"),
            "{pg}"
        );
        let my = mysql_de(vec![id], |_| {});
        assert!(
            my.contains(") AUTO_INCREMENT = 135;")
                && my.contains("INCREMENT BY 5 não existe por tabela"),
            "{my}"
        );
        // A importação lê START e INCREMENT; e VIRTUAL
        let i = crate::modulos::banco::importar::importar("create table t (id bigint generated always as identity (start with 7 increment by -2), a int, b int generated always as (a+1) virtual);", "x").unwrap().diagrama;
        let t = &i.tabelas[0];
        assert_eq!(
            (
                t.coluna("id").unwrap().seq_inicio,
                t.coluna("id").unwrap().seq_passo
            ),
            (Some(7), Some(-2))
        );
        assert!(t.coluna("b").unwrap().gerada_virtual);
    }

    #[test]
    fn mysql_tamanhos_grandes_array_de_enum_e_aviso_do_prefixo() {
        let sql = mysql_de(
            vec![
                c("a", "numeric(70,2)", ""),
                c("b", "numeric(40,35)", ""),
                c("v", "varchar(70000)", ""),
                c("w", "varchar(20000000)", ""),
                c("e", "tipo_animal[]", ""),
                Coluna {
                    unico: true,
                    ..c("u", "text", "")
                },
                Coluna {
                    pk: true,
                    nulo: false,
                    ..c("k", "text", "")
                },
            ],
            |d| {
                d.tipos.push(TipoUsuario {
                    schema: "public".into(),
                    nome: "tipo_animal".into(),
                    tipo: "enum".into(),
                    valores: vec!["a".into()],
                    ..Default::default()
                })
            },
        );
        let corpo = corpo(&sql);
        assert!(
            corpo.contains("a DECIMAL(65,2)") && corpo.contains("b DECIMAL(40,30)"),
            "{sql}"
        );
        assert!(
            corpo.contains("v MEDIUMTEXT") && corpo.contains("w LONGTEXT"),
            "{sql}"
        );
        assert!(corpo.contains("e JSON") && !corpo.contains("ENUM"), "{sql}");
        let topo: String = sql
            .lines()
            .take_while(|l| l.starts_with("--"))
            .collect::<Vec<_>>()
            .join("\n");
        for esperado in [
            "t.a: numeric(70,2) vira DECIMAL(65,2)",
            "t.v: varchar(70000) vira MEDIUMTEXT",
            "t.e: tipo_animal[] vira JSON",
            "t.u: o UNIQUE de um TEXT vira o índice uq_t_u com prefixo (255)",
            "t.k: o prefixo (255)",
        ] {
            assert!(topo.contains(esperado), "{esperado}:\n{topo}");
        }
    }

    #[test]
    fn importar_guarda_barra_do_bytea_e_literal_do_array() {
        let d = crate::modulos::banco::importar::importar("SET standard_conforming_strings = on;\ncreate table t (b bytea default '\\x00', i int[] default '{1,2}', s text default E'a\\'b');", "x").unwrap().diagrama;
        let t = &d.tabelas[0];
        assert_eq!(t.coluna("b").unwrap().padrao, "'\\x00'");
        assert_eq!(t.coluna("i").unwrap().padrao, "'{1,2}'");
        assert_eq!(t.coluna("s").unwrap().padrao, "'a''b'");
    }

    // #region Índice pela árvore (QA r8)
    fn tabela_com_indice(def: &str) -> Diagrama {
        let mut d = Diagrama::default();
        d.tabelas.push(Tabela {
            nome: "i1".into(),
            colunas: vec![c("id", "int", ""), c("a", "text", ""), c("b", "int", "")],
            indices: vec![Indice {
                nome: "ix".into(),
                definicao: def.into(),
                ..Default::default()
            }],
            ..Default::default()
        });
        d.tabelas.push(Tabela {
            nome: "sentinela".into(),
            colunas: vec![c("id", "int", "")],
            ..Default::default()
        });
        d
    }

    #[test]
    fn indice_sai_da_arvore_preso_a_dona_e_conferido() {
        for ruim in [
            "CREATE INDEX ix1 ON i1 ((pg_read_file('/etc/passwd')))",
            "CREATE INDEX ix2 ON i1 (a) WHERE (lo_import('/etc/passwd') > 0)",
            "CREATE INDEX ix6 ON i1 ((dblink_exec('dbname=postgres','drop table sentinela')))",
            "CREATE INDEX ix7 ON i1 (a) WHERE (b > (SELECT 1))",
            "CREATE INDEX q5 ON sentinela(id)",
            "CREATE INDEX q6 ON outro.i1(id)",
            "CREATE INDEX q7 ON i1(a) WHERE a IN (SELECT pg_read_file('x'))",
            "CREATE INDEX q8 ON i1(x)",
            "CREATE INDEX q9 ON i1(a); DROP TABLE sentinela",
            "CREATE INDEX q10 ON i1(a) WITH (fillfactor = (select 1))",
        ] {
            let sql = gerar(&tabela_com_indice(ruim), Dialeto::Postgres);
            let comandos: Vec<String> = sqlparser::parser::Parser::parse_sql(
                &sqlparser::dialect::PostgreSqlDialect {},
                &sql,
            )
            .unwrap()
            .iter()
            .map(|c| c.to_string())
            .collect();
            assert!(
                comandos.iter().all(|c| !c.contains("INDEX")),
                "{ruim}\n{sql}"
            );
            assert!(
                sql.contains("-- Índice ix não gerado")
                    && sql.contains("o índice ix não foi gerado"),
                "aviso no corpo e no cabeçalho: {sql}"
            );
        }
        // O bom: nome do diagrama, tabela dona, INCLUDE, WHERE e WITH preservados
        let sql = gerar(
            &tabela_com_indice(
                "CREATE UNIQUE INDEX outro_nome ON public.i1 USING btree (lower(a)) INCLUDE (b) WITH (fillfactor = 70) WHERE (b > 0)",
            ),
            Dialeto::Postgres,
        );
        assert!(sql.contains("CREATE UNIQUE INDEX ix ON i1 USING BTREE (lower(a)) INCLUDE (b) WITH (fillfactor = 70) WHERE (b > 0);"), "{sql}");
    }
    // #endregion

    #[test]
    fn importado_com_enum_de_schema_citado() {
        let i = crate::modulos::banco::importar::importar("CREATE SCHEMA \"s;x\"; CREATE TYPE \"s;x\".\"e\"\"1\" AS ENUM ('a'); CREATE TABLE t (id int, p \"s;x\".\"e\"\"1\");", "x").unwrap();
        let pg = gerar(&i.diagrama, Dialeto::Postgres);
        assert!(pg.contains("p \"s;x\".\"e\"\"1\""), "{pg}");
    }

    #[test]
    fn nextval_com_lixo_nao_vira_serial_e_view_avisa() {
        let mut d = Diagrama {
            tabelas: vec![Tabela {
                nome: "t".into(),
                colunas: vec![
                    c("a", "integer", "nextval('x'); drop table sentinela"),
                    c("b", "integer", "nextval('t_b_seq'::regclass)"),
                ],
                ..Default::default()
            }],
            ..Default::default()
        };
        d.tabelas.push(Tabela {
            nome: "vw".into(),
            view: true,
            colunas: vec![c("a", "integer", "")],
            ..Default::default()
        });
        for dialeto in [Dialeto::Postgres, Dialeto::Mysql] {
            let sql = gerar(&d, dialeto);
            assert!(
                sql.contains("t.a: o DEFAULT foi recusado")
                    && sql.contains("vw: é uma view e não entra no DDL"),
                "{sql}"
            );
            assert!(
                !sql.to_lowercase().contains("a serial")
                    && !sql.contains("a INT NOT NULL AUTO_INCREMENT"),
                "{sql}"
            );
        }
        assert!(gerar(&d, Dialeto::Postgres).contains("b serial"));
    }

    #[test]
    fn indice_com_e_escapado_e_recusado_sozinho_e_avisado() {
        let mut d = Diagrama::default();
        for nome in ["a1", "b1", "c1"] {
            d.tabelas.push(Tabela {
                nome: nome.into(),
                colunas: vec![c("a", "text", "")],
                ..Default::default()
            });
        }
        d.tabelas[0].indices.push(Indice {
            nome: "ie".into(),
            definicao: "CREATE INDEX ie ON a1 (a) WHERE a = E'\\''".into(),
            ..Default::default()
        });
        let sql = gerar(&d, Dialeto::Postgres);
        assert!(
            sql.contains("CREATE TABLE b1") && sql.contains("CREATE TABLE c1"),
            "{sql}"
        );
        assert!(
            sql.lines()
                .any(|l| l.starts_with("--   ") && l.contains("ie")),
            "{sql}"
        );
        assert!(
            !sql.lines()
                .any(|l| !l.starts_with("--") && l.contains("ON a1 (a) WHERE")),
            "{sql}"
        );
        // A conferência final também avisa no topo, e só do comando ruim
        let (corpo, recusados) = conferir_script(
            "CREATE TABLE x (a int);\nDROP TABLE y;\nCREATE TABLE z (a int);\n",
            Dialeto::Postgres,
        );
        assert_eq!(recusados, vec!["DROP TABLE y;".to_string()]);
        assert!(corpo.contains("\nCREATE TABLE z (a int);"), "{corpo}");
        // A divisão pelo tokenizador: o E'\'' fica dentro do texto
        let script = "SELECT E'\\'; x';\nSELECT 2;";
        assert_eq!(seguro::dividir(script).len(), 2);
        let my = "SELECT 'a\\'; b';\nSELECT 2;";
        assert_eq!(seguro::dividir_em(my, Dialeto::Mysql).len(), 2);
    }

    #[test]
    fn tipo_invalido_avisa_e_collate_fica() {
        let mut cols = vec![
            c("a", "int); drop table sentinela; --", ""),
            c("b", "numeric(10,2)) ; drop", ""),
            c("v", "character varying(10) collate \"C\"", ""),
        ];
        cols.push(c("q", "\"s;x\".\"e\"\"1\"", ""));
        let d = Diagrama {
            tabelas: vec![Tabela {
                nome: "t".into(),
                colunas: cols,
                ..Default::default()
            }],
            ..Default::default()
        };
        let pg = gerar(&d, Dialeto::Postgres);
        assert!(
            pg.contains("-- Avisos") && pg.contains("t.a: o tipo") && pg.contains("t.b: o tipo"),
            "{pg}"
        );
        assert!(pg.contains("v character varying(10) COLLATE \"C\""), "{pg}");
        assert!(
            pg.contains("q \"s;x\".\"e\"\"1\""),
            "tipo com schema citado fica: {pg}"
        );
        let my = gerar(&d, Dialeto::Mysql);
        assert!(
            my.contains("t.b: o tipo") && !my.contains("DECIMAL(10,2))"),
            "o cabeçalho diz o que saiu: {my}"
        );
        assert!(
            my.contains("v VARCHAR(10)") && my.contains("COLLATE \"C\" não vai para o MySQL"),
            "{my}"
        );
    }

    // #region Injeção (QA r7)
    const PAYLOADS: &[&str] = &[
        "'a'); DROP TABLE x;--",
        "'a'); DROP TABLE x; --",
        "1; select pg_sleep(5)",
        "; select pg_sleep(5)",
        "(select max(id) from t)",
        "$$a$$",
        "$f$; drop table x; $f$",
        "a)) stored; drop table x; --",
        "1 -- x",
        "1 /* x */ ",
        "'a'))",
        "((1)",
        "1)\n; DROP TABLE x",
        "'a\\'); DROP TABLE x; -- '",
        "pg_sleep(5)",
        "exists (select 1)",
        "a in (select 1)",
    ];

    // Os comandos do script: só os que o DDL gera, e nenhum com DROP/SELECT solto
    fn so_creates(sql: &str, d: &dyn sqlparser::dialect::Dialect) -> usize {
        use sqlparser::ast::Statement as S;
        let comandos = sqlparser::parser::Parser::parse_sql(d, sql)
            .unwrap_or_else(|e| panic!("SQL inválido: {e}\n{sql}"));
        for c in &comandos {
            let ok = match c {
                S::CreateTable(_)
                | S::CreateIndex(_)
                | S::CreateType { .. }
                | S::CreateDomain(_)
                | S::CreateSchema { .. }
                | S::Comment { .. } => true,
                S::AlterTable(_) => c.to_string().contains("ADD CONSTRAINT"),
                S::Query(_) => c
                    .to_string()
                    .starts_with("SELECT setval(pg_get_serial_sequence("),
                _ => false,
            };
            assert!(ok, "comando fora do DDL: {c}\n{sql}");
        }
        comandos.len()
    }

    fn diagrama_com(payload: &str) -> Diagrama {
        let mut cols = vec![c("a", "text", payload), c("b", "integer", "")];
        cols.push(Coluna {
            nome: "g".into(),
            tipo: "integer".into(),
            gerada: payload.into(),
            nulo: true,
            ..Default::default()
        });
        cols.push(Coluna {
            nome: "t".into(),
            tipo: payload.into(),
            nulo: true,
            ..Default::default()
        });
        Diagrama {
            tabelas: vec![Tabela {
                nome: "t".into(),
                colunas: cols,
                regras: vec![Regra {
                    nome: "r".into(),
                    expressao: payload.into(),
                    ..Default::default()
                }],
                indices: vec![Indice {
                    nome: "i".into(),
                    colunas: vec![],
                    unico: false,
                    definicao: format!("CREATE INDEX i ON t ({payload})"),
                    ..Default::default()
                }],
                comentario: payload.into(),
                ..Default::default()
            }],
            tipos: vec![
                TipoUsuario {
                    nome: "dom".into(),
                    tipo: "dominio".into(),
                    base: payload.into(),
                    regra: format!("CHECK ({payload})"),
                    ..Default::default()
                },
                TipoUsuario {
                    nome: "en".into(),
                    tipo: "enum".into(),
                    valores: vec![payload.into()],
                    ..Default::default()
                },
            ],
            ..Default::default()
        }
    }

    #[test]
    fn nenhum_payload_do_qa_vira_comando() {
        for p in PAYLOADS {
            for (dialeto, d) in [
                (
                    Dialeto::Postgres,
                    &sqlparser::dialect::PostgreSqlDialect {} as &dyn sqlparser::dialect::Dialect,
                ),
                (Dialeto::Mysql, &sqlparser::dialect::MySqlDialect {}),
            ] {
                let sql = gerar(&diagrama_com(p), dialeto);
                so_creates(&sql, d);
                assert!(
                    !sql.contains(&format!("DEFAULT {p}")),
                    "{dialeto:?} {p}\n{sql}"
                );
            }
        }
    }

    #[test]
    fn fuzz_o_ddl_sempre_reparseia_so_como_creates() {
        // Pedaços que costumam quebrar o SQL, misturados ao acaso (gerador fixo: repetível)
        let pedacos = [
            "'",
            "\"",
            "`",
            ";",
            "--",
            "/*",
            "*/",
            "$$",
            "(",
            ")",
            "\\",
            "\n",
            "drop table x",
            "select 1",
            "now()",
            "1",
            "a",
            "||",
            "::text",
            "#",
            "e'",
            "x'",
            " ",
            ",",
            "or 1=1",
        ];
        let mut semente: u64 = 0x5eed_2026;
        let mut proximo = || {
            semente ^= semente << 13;
            semente ^= semente >> 7;
            semente ^= semente << 17;
            semente
        };
        for _ in 0..400 {
            let n = 1 + (proximo() % 8) as usize;
            let texto: String = (0..n)
                .map(|_| pedacos[(proximo() % pedacos.len() as u64) as usize])
                .collect();
            for (dialeto, d) in [
                (
                    Dialeto::Postgres,
                    &sqlparser::dialect::PostgreSqlDialect {} as &dyn sqlparser::dialect::Dialect,
                ),
                (Dialeto::Mysql, &sqlparser::dialect::MySqlDialect {}),
            ] {
                let mut diag = diagrama_com(&texto);
                diag.tabelas[0].colunas[0].nome = texto.clone();
                diag.tabelas[0].nome = format!("t{texto}");
                let sql = gerar(&diag, dialeto);
                let n = so_creates(&sql, d);
                assert!(n >= 1, "{texto:?}\n{sql}");
            }
        }
    }

    #[test]
    fn expressoes_seguras_continuam_saindo() {
        let mut cols = vec![
            c("preco", "numeric(10,2)", "0"),
            c("qtd", "integer", "1"),
            c("nome", "text", "'it''s'"),
            c("em", "timestamp", "now()"),
        ];
        cols.push(Coluna {
            nome: "total".into(),
            tipo: "numeric".into(),
            gerada: "preco * qtd".into(),
            nulo: true,
            ..Default::default()
        });
        let d = Diagrama {
            tabelas: vec![Tabela {
                nome: "t".into(),
                colunas: cols,
                regras: vec![Regra {
                    nome: "r".into(),
                    expressao: "qtd > 0 AND nome <> ''".into(),
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        };
        let pg = gerar(&d, Dialeto::Postgres);
        assert!(
            pg.contains("GENERATED ALWAYS AS (preco * qtd) STORED")
                && pg.contains("DEFAULT 'it''s'")
                && pg.contains("CHECK (qtd > 0 AND nome <> '')")
                && pg.contains("DEFAULT now()"),
            "{pg}"
        );
        let my = gerar(&d, Dialeto::Mysql);
        assert!(
            my.contains("GENERATED ALWAYS AS (`preco` * `qtd`) STORED")
                && my.contains("CHECK (`qtd` > 0 AND `nome` <> '')"),
            "{my}"
        );
        // Comentário com barra invertida no MySQL não fecha a aspa
        let mut d2 = d.clone();
        d2.tabelas[0].comentario = "fim\\".into();
        let my = gerar(&d2, Dialeto::Mysql);
        assert!(my.contains("COMMENT = 'fim\\\\'"), "{my}");
        so_creates(&my, &sqlparser::dialect::MySqlDialect {});
    }
    // #endregion
}
// #endregion
#[cfg(test)]
mod testes_mysql_default {
    #[test]
    fn default_de_texto_no_mysql() {
        assert_eq!(
            super::padrao_mysql("'it''s'", "TEXT").as_deref(),
            Some("('it''s')")
        );
        assert_eq!(
            super::padrao_mysql("CAST('1' AS TEXT)", "TEXT").as_deref(),
            Some("(CAST('1' AS CHAR))")
        );
        assert_eq!(super::padrao_mysql("initcap('ab')", "TEXT"), None);
    }
}
