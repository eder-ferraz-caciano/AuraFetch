//! Importa um `.sql` de DDL (PostgreSQL, MySQL, SQL Server ou SQLite): `CREATE TABLE`, as
//! restrições (PK, UNIQUE, FOREIGN KEY, REFERENCES), `ALTER TABLE ... ADD ... FOREIGN KEY` e
//! `COMMENT ON`, `CHECK`, `ON DELETE/UPDATE`, `CREATE INDEX` e `CREATE TYPE ... AS ENUM` /
//! `CREATE DOMAIN`. O resto (inserts, funções) é pulado e contado, sem erro.

use crate::modulos::banco::modelo::{
    Coluna, Diagrama, Indice, Ligacao, Politica, Privilegio, Regra, Tabela, TipoUsuario,
};

// #region Tipos
/// O resultado da importação e o que ficou de fora.
pub struct Importado {
    pub diagrama: Diagrama,
    /// Comandos que não são de estrutura de tabela (pulados).
    pub pulados: usize,
}

/// Um pedaço do SQL: palavra, nome entre aspas, texto, símbolo ou um grupo entre parênteses.
#[derive(Clone, Debug, PartialEq)]
enum Pedaco {
    Palavra(String),
    Citado(String),
    Texto(String),
    Simbolo(char),
    Grupo(Vec<Pedaco>),
}
// #endregion

// #region Importação
thread_local! {
    // O que a importação leu e o diagrama não guardou (vai para os avisos do diagrama)
    static AVISOS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    // O script é do MySQL (o nome do CHECK sem nome sai marcado, para o MySQL numerar)
    static SCRIPT_MYSQL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    // A leitura do Postgres achou um comentário dentro de outro (só o Postgres aninha)
    static ANINHADO: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

// O CHECK sem nome: no MySQL, marcado (vira `tabela_chk_N` no fim, na ordem); senão o nome do
// Postgres
const AUTOMATICO: &str = "\u{1}auto\u{1}";
fn nome_de_check(nome: String) -> String {
    if SCRIPT_MYSQL.with(|m| m.get()) {
        format!("{AUTOMATICO}{nome}")
    } else {
        nome
    }
}

// Guarda um aviso da importação
fn avisar(texto: String) {
    // (o mesmo aviso uma vez só: o texto é lido mais de uma vez)
    AVISOS.with(|a| {
        let mut a = a.borrow_mut();
        if !a.contains(&texto) {
            a.push(texto);
        }
    });
}

// O começo de um comando, para o aviso (as primeiras palavras)
fn resumo(comando: &[Pedaco]) -> String {
    // Os primeiros pedaços (o nome entre aspas, com espaço, conta como um; o ponto e a
    // vírgula também são pedaços), cortados em 80 caracteres adiante
    let mut r = juntar(&comando[..comando.len().min(16)]);
    if r.chars().count() > 80 {
        r = r.chars().take(80).collect::<String>() + "…";
    }
    r
}
// CREATE [OR REPLACE] [MATERIALIZED] [ALGORITHM=...] [DEFINER=...] [SQL SECURITY ...] VIEW:
// o VIEW vem antes de qualquer parêntese e antes do AS
fn e_view(comando: &[Pedaco]) -> bool {
    for p in comando.iter().skip(1) {
        match palavra(p).as_deref() {
            Some("VIEW") => return true,
            Some("AS" | "TABLE" | "INDEX" | "FUNCTION" | "PROCEDURE" | "TRIGGER" | "TYPE") => {
                return false;
            }
            _ if matches!(p, Pedaco::Grupo(_)) => return false,
            _ => {}
        }
    }
    false
}

// ALTER DEFAULT PRIVILEGES [FOR ROLE r] [IN SCHEMA s] GRANT privs ON TABLES TO papéis [WITH
// GRANT OPTION]: guardado para as tabelas que vêm depois (o FOR ROLE fica como quem roda)
fn guardar_padrao(comando: &[Pedaco], padroes: &mut Vec<(String, Vec<Pedaco>, Vec<Pedaco>)>) {
    let posicao = |w: &str| {
        comando
            .iter()
            .position(|p| palavra(p).as_deref() == Some(w))
    };
    let (Some(g), Some(on), Some(to)) = (posicao("GRANT"), posicao("ON"), posicao("TO")) else {
        return;
    };
    if comando.get(on + 1).and_then(palavra).as_deref() != Some("TABLES") || !(g < on && on < to) {
        return;
    }
    let schema = comando
        .windows(3)
        .find(|w| {
            palavra(&w[0]).as_deref() == Some("IN") && palavra(&w[1]).as_deref() == Some("SCHEMA")
        })
        .map(|w| texto_de(&w[2]))
        .unwrap_or_default();
    padroes.push((
        schema,
        comando[g + 1..on].to_vec(),
        comando[to + 1..].to_vec(),
    ));
}

// Os privilégios padrão na tabela recém-criada (pelo mesmo caminho do GRANT)
fn privilegios_padrao(
    padroes: &[(String, Vec<Pedaco>, Vec<Pedaco>)],
    schema: &str,
    nome: &str,
    diagrama: &mut Diagrama,
) {
    let esquema = if schema.is_empty() { "public" } else { schema };
    for (s, privs, papeis) in padroes {
        if !s.is_empty() && s != esquema {
            continue;
        }
        let mut grant = vec![Pedaco::Palavra("GRANT".into())];
        grant.extend(privs.iter().cloned());
        grant.push(Pedaco::Palavra("ON".into()));
        grant.push(Pedaco::Palavra("TABLE".into()));
        if !schema.is_empty() {
            grant.push(Pedaco::Citado(schema.into()));
            grant.push(Pedaco::Simbolo('.'));
        }
        grant.push(Pedaco::Citado(nome.into()));
        grant.push(Pedaco::Palavra("TO".into()));
        grant.extend(papeis.iter().cloned());
        conceder(&grant, diagrama);
    }
}

// O tipo e o nome de gatilho, evento ou rotina no começo de um CREATE (depois de OR REPLACE,
// DEFINER=..., SQL SECURITY ...); outro CREATE (CAST com FUNCTION no meio) não é
fn tipo_de_rotina(comando: &[Pedaco]) -> Option<(&'static str, String)> {
    let mut k = 1;
    while k < comando.len().min(24) {
        let w = palavra(&comando[k]);
        let (rotulo, pula) = match w.as_deref() {
            Some("TRIGGER") => ("gatilhos (TRIGGER)", 1),
            Some("EVENT") if comando.get(k + 1).and_then(palavra).as_deref() == Some("TRIGGER") => {
                ("gatilhos de evento (EVENT TRIGGER)", 2)
            }
            Some("EVENT") => ("eventos (EVENT)", 1),
            Some("PROCEDURE") => ("procedimentos (PROCEDURE)", 1),
            Some("FUNCTION") => ("funções (FUNCTION)", 1),
            Some(
                "OR" | "REPLACE" | "DEFINER" | "SQL" | "SECURITY" | "INVOKER" | "AGGREGATE"
                | "CONSTRAINT",
            ) => {
                k += 1;
                continue;
            }
            // O usuário do DEFINER (`root`@`%`, CURRENT_USER)
            None if matches!(
                comando[k],
                Pedaco::Simbolo('=' | '@') | Pedaco::Citado(_) | Pedaco::Texto(_)
            ) =>
            {
                k += 1;
                continue;
            }
            Some("CURRENT_USER") => {
                k += 1;
                continue;
            }
            _ => return None,
        };
        let resto = comando.get(k + pula..).unwrap_or(&[]);
        let nome = match nome_qualificado(resto) {
            Some((s, n, _)) if !s.is_empty() => format!("{s}.{n}"),
            Some((_, n, _)) => n,
            None => resto.first().map(texto_de).unwrap_or_default(),
        };
        return Some((rotulo, nome));
    }
    None
}

// MySQL: o que vem com outro DELIMITER (gatilho, rotina e evento, com `;` no corpo) sai do
// texto, avisado pelo tipo e pelo nome
fn sem_delimitador(sql: &str) -> String {
    let mut saida = String::with_capacity(sql.len());
    let mut delimitador = ";".to_string();
    let mut atual = String::new();
    let mut fora: std::collections::BTreeMap<&str, Vec<String>> = Default::default();
    for linha in sql.split_inclusive('\n') {
        let t = linha.trim();
        if let Some(d) = t
            .get(..10)
            .filter(|c| c.eq_ignore_ascii_case("DELIMITER "))
            .and_then(|_| t.get(10..))
        {
            delimitador = d.trim().to_string();
            continue;
        }
        if delimitador == ";" {
            saida.push_str(linha);
            continue;
        }
        atual.push_str(linha);
        if !atual.trim_end().ends_with(delimitador.as_str()) {
            continue;
        }
        let comando = std::mem::take(&mut atual);
        let pedacos = tokens(&comando, true).unwrap_or_default();
        let tipo = tipo_de_rotina(&pedacos);
        // Um comando comum (CREATE TABLE) com outro DELIMITER: sem `;` fora dos textos, vale
        // igual com o `;`
        let corpo = comando.trim_end().trim_end_matches(delimitador.as_str());
        let simples = tipo.is_none()
            && matches!(pedacos.first(), Some(Pedaco::Palavra(p)) if p.eq_ignore_ascii_case("create"))
            && !tokens(corpo, true)
                .unwrap_or_default()
                .contains(&Pedaco::Simbolo(';'))
            && !corpo.trim().is_empty();
        if simples {
            saida.push_str(corpo);
            saida.push_str(";\n");
            continue;
        }
        match tipo {
            Some((rotulo, nome)) => fora.entry(rotulo).or_default().push(nome),
            None if comando
                .trim()
                .trim_end_matches(delimitador.as_str())
                .trim()
                .is_empty() => {}
            None => fora
                .entry("comandos com outro DELIMITER")
                .or_default()
                .push(resumo(&pedacos)),
        }
    }
    saida.push_str(&atual);
    for (rotulo, nomes) in fora {
        avisar(format!(
            "{rotulo} do .sql, que o diagrama não guarda (não vão no DDL) ({}): {}",
            nomes.len(),
            nomes.join("; ")
        ));
    }
    saida
}

// O dialeto do script pelos sinais dele: crase, ENGINE= e AUTO_INCREMENT são do MySQL; `::`,
// CREATE TYPE/DOMAIN/SCHEMA e serial, do Postgres ("" quando não dá para saber)
fn dialeto_do_script(sql: &str) -> &'static str {
    let m = sql.to_uppercase();
    // O pg_dump se anuncia (e o nome com crase dentro de aspas não o faz MySQL)
    if m.contains("PostgreSQL database dump".to_uppercase().as_str())
        || m.contains("STANDARD_CONFORMING_STRINGS")
        || sql
            .lines()
            .any(|l| l.starts_with("\\restrict") || l.starts_with("\\connect"))
    {
        return "postgres";
    }
    if m.contains("MYSQL DUMP") || m.contains("MARIADB DUMP") {
        return "mysql";
    }
    // A crase conta fora de texto e de nome entre aspas (o nome "a`b" do Postgres não é MySQL)
    let mut fora = String::with_capacity(sql.len());
    let mut aspas: Option<char> = None;
    for ch in sql.chars() {
        match aspas {
            Some(a) if ch == a => aspas = None,
            Some(_) => {}
            None if ch == '\'' || ch == '"' => aspas = Some(ch),
            None => fora.push(ch),
        }
    }
    // ENUM(...) / SET(...) como tipo de campo e CHARACTER SET de campo também só o MySQL tem
    // (o `AS ENUM ('...')` do CREATE TYPE é do Postgres)
    let so_mysql = regex::Regex::new(
        r"(?i)[\s,(](\w+)\s+(ENUM|SET)\s*\(\s*'|\bCHARACTER\s+SET\s+\w+\s+COLLATE\b|\)\s*COMMENT\s*=\s*'",
    )
    .is_ok_and(|r| {
        r.captures_iter(sql).any(|c| {
            c.get(1)
                .is_none_or(|w| !w.as_str().eq_ignore_ascii_case("AS"))
        })
    });
    if fora.contains('`')
        || m.contains("ENGINE=")
        || m.contains("ENGINE =")
        || m.contains("AUTO_INCREMENT")
        || so_mysql
    {
        "mysql"
    } else if sql.contains("::")
        || [
            "CREATE TYPE",
            "CREATE DOMAIN",
            "CREATE SCHEMA",
            "SERIAL",
            "AS IDENTITY",
            "CREATE SEQUENCE",
        ]
        .iter()
        .any(|s| m.contains(s))
        // COMMENT ON e o bloco DO $$ também só o Postgres tem (fora de texto)
        || {
            let f = fora.to_uppercase();
            f.contains("COMMENT ON ") || f.contains("DO $$")
        }
    {
        "postgres"
    } else {
        ""
    }
}

// Os comandos que o lexer separou contra os do tokenizador do sqlparser no mesmo dialeto: o
// `;` fora de texto, de nome e de comentário. Diferença é recusa (fail closed). O que o
// sqlparser não sabe ler (U&"", um tipo de comentário dele) não é conferido aqui
fn conferir_comandos(fichas: &[Pedaco], sql: &str, mysql: bool) -> Result<(), String> {
    use sqlparser::dialect::{Dialect, MySqlDialect, PostgreSqlDialect};
    use sqlparser::tokenizer::{Token, Tokenizer};
    let nossos = fichas
        .iter()
        .filter(|p| **p == Pedaco::Simbolo(';'))
        .count();
    let dialeto: Box<dyn Dialect> = if mysql {
        Box::new(MySqlDialect {})
    } else {
        Box::new(PostgreSqlDialect {})
    };
    // O `/*!80000 x */` do MySQL é código para nós e comentário para o sqlparser: o `;`
    // dentro dele não acontece no mysqldump; a conferência vale para o resto
    let Ok(t) = Tokenizer::new(dialeto.as_ref(), sql).tokenize() else {
        return Ok(());
    };
    let deles = t.iter().filter(|x| matches!(x, Token::SemiColon)).count();
    if nossos != deles {
        return Err(format!(
            "o .sql foi recusado: a leitura do AuraFetch dá {nossos} comandos e a do leitor de SQL do {} dá {deles} (um texto com escape ou um comentário pode estar escondendo um comando)",
            if mysql { "MySQL" } else { "Postgres" }
        ));
    }
    Ok(())
}

// A recusa de dois nomes que o corte de 63 bytes do Postgres deixa iguais
fn colisao(cortado: &str, originais: &[String]) -> String {
    format!(
        "o .sql foi recusado: os nomes {} ficam iguais depois do corte de 63 bytes do Postgres ({cortado}), e o Postgres recusaria o arquivo. Encurte um deles e importe de novo.",
        originais.join(" e ")
    )
}

// Por que o .sql sem banco declarado lê diferente no MySQL e no Postgres, dito pelo que ele tem
fn motivo_ambiguo(sql: &str) -> String {
    let causa = if sql.contains("\\'") {
        "tem barra invertida antes de aspa dentro de um texto (no MySQL a barra escapa a aspa e no Postgres não)"
    } else if sql.contains("/*!") {
        "tem comentário versionado do MySQL (/*!...*/) que não fecha do mesmo jeito nos dois bancos"
    } else if sql.contains("/*") {
        "tem um comentário /* */ que os dois bancos fecham em lugares diferentes"
    } else {
        "é lido de um jeito no MySQL e de outro no Postgres"
    };
    format!(
        "o .sql foi recusado: ele não diz de qual banco é e {causa}, e os comandos sairiam diferentes. Exporte com o mysqldump ou com o pg_dump (que se identificam) e importe de novo."
    )
}

// Lê o DDL e monta o diagrama
pub fn importar(sql: &str, nome: &str) -> Result<Importado, String> {
    AVISOS.with(|a| a.borrow_mut().clear());
    // Os meta-comandos do psql (uma linha que começa com `\`): o `\restrict`/`\unrestrict`
    // do pg_dump 17 e o `\connect` são conhecidos e saem sem aviso; outro vira aviso
    let mut meta_desconhecidos = Vec::new();
    // (por linha com o fim dela: o `\r` de um nome com CRLF fica)
    let sem_meta: String = sql
        .split_inclusive('\n')
        .filter(|l| {
            let t = l.trim_start();
            if !t.starts_with('\\') {
                return true;
            }
            let comando = t.split_whitespace().next().unwrap_or("");
            if !matches!(comando, "\\restrict" | "\\unrestrict" | "\\connect" | "\\c") {
                meta_desconhecidos.push(comando.to_string());
            }
            false
        })
        .collect();
    if !meta_desconhecidos.is_empty() {
        meta_desconhecidos.sort();
        meta_desconhecidos.dedup();
        avisar(format!(
            "meta-comandos do psql que não são SQL e ficaram de fora: {}",
            meta_desconhecidos.join(", ")
        ));
    }
    let decidido = dialeto_do_script(sql);
    let mysql = decidido == "mysql";
    SCRIPT_MYSQL.with(|m| m.set(mysql));
    let sem_meta = if mysql {
        sem_delimitador(&sem_meta)
    } else {
        sem_meta
    };
    // Sem nada que diga o banco, a barra antes da aspa (`'a\'; ...`) muda onde o texto acaba:
    // no MySQL ela escapa, no Postgres não. Se as duas leituras não dão os mesmos comandos, o
    // script é recusado (nunca um texto vira comando)
    // O comentário aninhado só existe no Postgres (no MySQL é erro de sintaxe): ele decide
    ANINHADO.with(|a| a.set(false));
    if decidido.is_empty() {
        let como_pg = tokens(&sem_meta, false);
        let aninhado = ANINHADO.with(|a| a.get());
        let como_mysql = tokens(&sem_delimitador(&sem_meta), true);
        if !aninhado && como_mysql.as_ref().ok() != como_pg.as_ref().ok() {
            return Err(motivo_ambiguo(&sem_meta));
        }
    }
    let mut fichas = tokens(&sem_meta, mysql)?;
    // Conferência: o tokenizador do sqlparser, no mesmo dialeto, separa os mesmos comandos
    // (um texto com escape lido de outro jeito daria um comando a mais)
    conferir_comandos(&fichas, &sem_meta, mysql)?;
    // O Postgres corta o nome em 63 bytes já na leitura (o NOTICE "will be truncated"): o
    // nome maior fica como o banco o guardaria
    // Os nomes diferentes que ficam iguais depois do corte (o cortado → os originais)
    let mut colisoes: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    if !mysql {
        let mut cortados = Vec::new();
        for f in &mut fichas {
            if let Pedaco::Palavra(w) | Pedaco::Citado(w) = f
                && w.len() > 63
            {
                let mut fim = 63;
                while !w.is_char_boundary(fim) {
                    fim -= 1;
                }
                cortados.push(w.clone());
                let original = w.clone();
                w.truncate(fim);
                let lista = colisoes.entry(w.clone()).or_default();
                if !lista.contains(&original) {
                    lista.push(original);
                }
            }
        }
        colisoes.retain(|_, l| l.len() > 1);
        if !cortados.is_empty() {
            cortados.sort();
            cortados.dedup();
            avisar(format!(
                "nomes com mais de 63 bytes, cortados como o Postgres corta ({}): {}",
                cortados.len(),
                cortados.join(", ")
            ));
        }
    }
    let pedacos = agrupar(&mut fichas.into_iter())?;
    let mut diagrama = Diagrama {
        nome: nome.to_string(),
        versao: Diagrama::VERSAO,
        ..Default::default()
    };
    let mut pulados = 0;
    let mut donos = 0;
    let mut usadas: Vec<String> = Vec::new();
    let mut fora: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    let mut sequencias: Vec<(String, String, Option<i64>, Option<i64>, bool)> = Vec::new();
    // ALTER DEFAULT PRIVILEGES ... GRANT ... ON TABLES: valem para as tabelas criadas depois
    // (o schema, ou "" para todos; o GRANT sem o alvo)
    let mut padroes: Vec<(String, Vec<Pedaco>, Vec<Pedaco>)> = Vec::new();
    for comando in pedacos
        .split(|p| *p == Pedaco::Simbolo(';'))
        .filter(|c| !c.is_empty())
    {
        let palavras: Vec<String> = comando.iter().take(4).filter_map(palavra).collect();
        let inicio: Vec<&str> = palavras.iter().map(String::as_str).collect();
        let antes = pulados;
        match inicio.as_slice() {
            ["CREATE", "TABLE", ..]
            | ["CREATE", "TEMPORARY", "TABLE", ..]
            | ["CREATE", "TEMP", "TABLE", ..]
            | ["CREATE", "UNLOGGED", "TABLE", ..] => {
                let antes_tabelas = diagrama.tabelas.last().map(|t| t.id());
                let ja_havia: Vec<String> =
                    diagrama.tabelas.iter().map(|t| t.nome.clone()).collect();
                criar_tabela(comando, &mut diagrama)?;
                if let Some(t) = diagrama.tabelas.last()
                    && ja_havia.contains(&t.nome)
                    && let Some(l) = colisoes.get(&t.nome)
                {
                    return Err(colisao(&t.nome, l));
                }
                let nova = diagrama
                    .tabelas
                    .last()
                    .map(|t| (t.schema.clone(), t.nome.clone()));
                if let Some((schema, nome)) = nova.filter(|(s, n)| Some(id(s, n)) != antes_tabelas)
                {
                    privilegios_padrao(&padroes, &schema, &nome, &mut diagrama);
                }
            }
            ["ALTER", _, ..] if dono(comando) => donos += 1,
            ["ALTER", "DEFAULT", "PRIVILEGES", ..] => {
                guardar_padrao(comando, &mut padroes);
                pulados += 1;
            }
            ["ALTER", "TABLE", ..] => {
                if !alterar_tabela(comando, &mut diagrama) {
                    pulados += 1;
                }
            }
            ["CREATE", "INDEX", ..]
            | ["CREATE", "UNIQUE", "INDEX", ..]
            | ["CREATE", "FULLTEXT", "INDEX", ..]
            | ["CREATE", "SPATIAL", "INDEX", ..] => {
                let invisivel = comando.last().and_then(palavra).as_deref() == Some("INVISIBLE");
                if !criar_indice(comando, &mut diagrama) {
                    pulados += 1;
                } else if invisivel
                    && let Some(i) = comando
                        .iter()
                        .position(|p| palavra(p).as_deref() == Some("INDEX"))
                    && let Some(nome) = comando.get(i + 1).map(texto_de)
                {
                    for t in &mut diagrama.tabelas {
                        if let Some(x) = t.indices.iter_mut().find(|x| x.nome == nome) {
                            x.invisivel = true;
                        }
                    }
                }
            }
            ["CREATE", "TYPE", ..] | ["CREATE", "DOMAIN", ..] => {
                if !criar_tipo(comando, &mut diagrama) {
                    pulados += 1;
                }
            }
            ["COMMENT", "ON", ..] => comentario(comando, &mut diagrama),
            ["CREATE", "EXTENSION", ..] => criar_extensao(comando, &mut diagrama),
            ["CREATE", "POLICY", ..] => {
                if !criar_politica(comando, &mut diagrama) {
                    pulados += 1;
                }
            }
            ["GRANT", ..] => {
                if !conceder(comando, &mut diagrama) {
                    pulados += 1;
                }
            }
            // O dono não vai no DDL (quem roda o script é o dono): um aviso só, no fim
            // A sequência ligada a um campo (o pg_dump faz o serial assim): ela é usada
            ["ALTER", "SEQUENCE", ..]
                if comando
                    .iter()
                    .any(|p| palavra(p).as_deref() == Some("OWNED")) =>
            {
                if let Some(i) = comando
                    .iter()
                    .position(|p| palavra(p).as_deref() == Some("SEQUENCE"))
                    && let Some((schema, nome, _)) = nome_qualificado(&comando[i + 1..])
                {
                    usadas.push(id(&schema, &nome).to_lowercase());
                }
            }
            // O schema sai das tabelas e tipos que estão nele
            // O schema entra mesmo vazio (o DDL o cria)
            ["CREATE", "SCHEMA", ..] => {
                let mut resto = &comando[2..];
                if resto.first().and_then(palavra).as_deref() == Some("IF") {
                    resto = &resto[3.min(resto.len())..];
                }
                if let Some(n) = resto.first().map(texto_de).filter(|n| !n.is_empty())
                    && !diagrama.schemas.contains(&n)
                {
                    diagrama.schemas.push(n);
                }
            }
            // A view entra como view (o DDL avisa que não a cria), em vez de sumir
            // (o mysqldump escreve `CREATE ALGORITHM=... DEFINER=... SQL SECURITY ... VIEW`)
            ["CREATE", ..] if e_view(comando) => {
                let depois = comando
                    .iter()
                    .position(|p| palavra(p).as_deref() == Some("VIEW"))
                    .map_or(comando.len(), |i| i + 1);
                let materializada = comando
                    .iter()
                    .take(depois)
                    .any(|p| palavra(p).as_deref() == Some("MATERIALIZED"));
                if let Some((schema, nome, _)) = nome_qualificado(&comando[depois..]) {
                    diagrama.tabelas.retain(|t| t.id() != id(&schema, &nome));
                    diagrama.tabelas.push(Tabela {
                        schema,
                        nome,
                        view: true,
                        materializada,
                        ..Default::default()
                    });
                } else {
                    pulados += 1;
                }
            }
            // A sequência: o início e o passo, para o campo que a usa no DEFAULT nextval
            ["CREATE", "SEQUENCE", ..] => {
                let depois = &comando[2..];
                let depois = if depois.first().and_then(palavra).as_deref() == Some("IF") {
                    &depois[3.min(depois.len())..]
                } else {
                    depois
                };
                if let Some((schema, nome, resto)) = nome_qualificado(depois) {
                    let o = opcoes_sequencia(resto);
                    let (inicio, passo, ciclo) = (o.inicio, o.passo, o.ciclo);
                    sequencias.push((schema, nome, inicio, passo, ciclo));
                } else {
                    pulados += 1;
                }
            }
            _ => pulados += 1,
        }
        if pulados > antes {
            // O tipo do objeto (o mysqldump põe DEFINER=... antes): gatilho, evento, rotina
            let tipo_objeto = tipo_de_rotina(comando);
            let chave = if let (Some("CREATE"), Some((rotulo, nome))) =
                (inicio.first().copied(), &tipo_objeto)
            {
                fora.entry(format!(
                    "{rotulo} do .sql, que o diagrama não guarda (não vão no DDL)"
                ))
                .or_default()
                .push(nome.clone());
                continue;
            } else if matches!(
                inicio.first(),
                Some(&("SET" | "USE" | "BEGIN" | "COMMIT" | "START" | "SELECT"))
            ) {
                "comandos de sessão e consultas (SET, USE, BEGIN, SELECT...)".to_string()
            } else {
                format!(
                    "comandos {} do .sql que o diagrama não guarda",
                    inicio.iter().take(2).copied().collect::<Vec<_>>().join(" ")
                )
            };
            fora.entry(chave).or_default().push(resumo(comando));
        }
    }
    if donos > 0 {
        avisar(format!(
            "dono (OWNER TO) de {donos} objeto(s): não vai no DDL (o dono é quem roda o script)"
        ));
    }
    for (chave, lista) in fora {
        let n = lista.len();
        let mut mostra: Vec<String> = lista.into_iter().take(50).collect();
        if n > 50 {
            mostra.push(format!("e mais {}", n - 50));
        }
        avisar(format!("{chave} ({n}): {}", mostra.join("; ")));
    }
    if diagrama.tabelas.is_empty() {
        return Err("o arquivo não tem nenhum CREATE TABLE.".into());
    }
    // Dois campos da mesma tabela que o corte deixou iguais
    for t in &diagrama.tabelas {
        for (i, c) in t.colunas.iter().enumerate() {
            if t.colunas[..i].iter().any(|o| o.nome == c.nome)
                && let Some(l) = colisoes.get(&c.nome)
            {
                return Err(colisao(&c.nome, l));
            }
        }
    }
    resolver_referencias(&mut diagrama);
    let mut soltas: Vec<String> = Vec::new();
    for (schema, curto, inicio, passo, ciclo) in &sequencias {
        let nome = if schema.is_empty() {
            curto.clone()
        } else {
            format!("{schema}.{curto}")
        };
        // O DEFAULT nextval desta sequência (o nome lido de verdade, com aspas e pontos)
        let desta = |padrao: &str| {
            crate::modulos::banco::ddl::partes_do_nextval(padrao).is_some_and(|p| {
                match p.as_slice() {
                    [n] => {
                        n.eq_ignore_ascii_case(curto) && (schema.is_empty() || schema == "public")
                    }
                    [s, n] => {
                        n.eq_ignore_ascii_case(curto)
                            && (s.eq_ignore_ascii_case(schema)
                                || schema.is_empty() && s == "public")
                    }
                    _ => false,
                }
            })
        };
        let usada = diagrama
            .tabelas
            .iter()
            .flat_map(|t| t.colunas.iter())
            .any(|c| desta(&c.padrao))
            || usadas.contains(&nome.to_lowercase());
        if !usada {
            soltas.push(nome.clone());
        }
        for c in diagrama
            .tabelas
            .iter_mut()
            .flat_map(|t| t.colunas.iter_mut())
        {
            if desta(&c.padrao) {
                (c.seq_inicio, c.seq_passo, c.seq_ciclo) = (*inicio, *passo, *ciclo);
            }
        }
    }
    // As sequências soltas numa linha só (como o catálogo), com "e mais N"
    if !soltas.is_empty() {
        let n = soltas.len();
        soltas.sort();
        if n > 50 {
            soltas.truncate(50);
            soltas.push(format!("e mais {}", n - 50));
        }
        avisar(format!(
            "sequências que nenhum campo usa (não vão no DDL): {}",
            soltas.join(", ")
        ));
    }
    diagrama.origem = dialeto_do_script(sql).into();
    // MySQL: o índice que o próprio MySQL cria para a FK (mesmo nome e campos, que o
    // mysqldump escreve como KEY) é da FK, como no catálogo
    if diagrama.origem == "mysql" {
        let fks: Vec<(String, String, Vec<String>)> = diagrama
            .ligacoes
            .iter()
            .map(|l| (l.de.clone(), l.nome.clone(), l.de_colunas.clone()))
            .collect();
        for t in &mut diagrama.tabelas {
            let tid = t.id();
            t.indices.retain(|i| {
                i.unico
                    || !fks
                        .iter()
                        .any(|(de, nome, cols)| *de == tid && *nome == i.nome && *cols == i.colunas)
            });
        }
    }
    // MySQL: o CHECK sem nome (de campo ou da tabela) é `tabela_chk_N`, na ordem em que
    // aparece (o nome que o MySQL dá)
    if diagrama.origem == "mysql" {
        for t in &mut diagrama.tabelas {
            let mut n = 0;
            for r in t.regras.iter_mut() {
                if r.nome.starts_with(AUTOMATICO) {
                    n += 1;
                    r.nome = format!("{}_chk_{n}", t.nome);
                }
            }
        }
        // A FK sem nome é `tabela_ibfk_N`; e o MySQL cria para ela um índice com o nome do
        // primeiro campo, se nenhum índice começa pelos campos dela
        let mut por_tabela: std::collections::BTreeMap<String, usize> = Default::default();
        let mut implicitos: Vec<(String, Vec<String>)> = Vec::new();
        for l in diagrama.ligacoes.iter_mut().filter(|l| !l.inferida) {
            if l.nome.is_empty() {
                let n = por_tabela.entry(l.de.clone()).or_default();
                *n += 1;
                let tabela = l.de.rsplit('.').next().unwrap_or(&l.de).to_string();
                l.nome = format!("{tabela}_ibfk_{n}");
                implicitos.push((l.de.clone(), l.de_colunas.clone()));
            }
        }
        for (de, cols) in implicitos {
            let Some(t) = diagrama.tabelas.iter_mut().find(|t| t.id() == de) else {
                continue;
            };
            let coberto = t.indices.iter().any(|i| i.colunas.starts_with(&cols))
                || {
                    let pk: Vec<String> = t
                        .colunas
                        .iter()
                        .filter(|c| c.pk)
                        .map(|c| c.nome.clone())
                        .collect();
                    pk.starts_with(&cols)
                }
                || cols.len() == 1 && t.colunas.iter().any(|c| c.unico && c.nome == cols[0]);
            if !coberto && let Some(primeiro) = cols.first() {
                t.indices.push(Indice {
                    nome: primeiro.clone(),
                    colunas: cols.clone(),
                    ..Default::default()
                });
            }
        }
    }
    // A marca do CHECK sem nome não sai da importação
    for r in diagrama
        .tabelas
        .iter_mut()
        .flat_map(|t| t.regras.iter_mut())
    {
        if let Some(n) = r.nome.strip_prefix(AUTOMATICO) {
            r.nome = n.to_string();
        }
    }
    diagrama.avisos = AVISOS.with(|a| std::mem::take(&mut *a.borrow_mut()));
    Ok(Importado { diagrama, pulados })
}

// CREATE TABLE [IF NOT EXISTS] nome ( campos e restrições )
fn criar_tabela(comando: &[Pedaco], diagrama: &mut Diagrama) -> Result<(), String> {
    let posicao = comando
        .iter()
        .position(|p| palavra(p).as_deref() == Some("TABLE"))
        .unwrap_or(0)
        + 1;
    let mut resto = &comando[posicao..];
    if resto.len() > 2 && palavra(&resto[0]).as_deref() == Some("IF") {
        resto = &resto[3..];
    }
    let (schema, nome, depois) =
        nome_qualificado(resto).ok_or("CREATE TABLE sem o nome da tabela")?;
    let modificadores: Vec<String> = comando[1..posicao - 1].iter().filter_map(palavra).collect();
    // Postgres: CREATE TABLE p PARTITION OF mae FOR VALUES ... (sem campos: são os da mãe)
    if depois.first().and_then(palavra).as_deref() == Some("PARTITION")
        && depois.get(1).and_then(palavra).as_deref() == Some("OF")
        && let Some((ms, mn, limites)) = nome_qualificado(&depois[2..])
    {
        let tabela = Tabela {
            schema,
            nome,
            particao_de: id(&ms, &mn),
            limites: juntar(limites),
            unlogged: modificadores.iter().any(|m| m == "UNLOGGED"),
            ..Default::default()
        };
        diagrama.tabelas.retain(|t| t.id() != tabela.id());
        diagrama.tabelas.push(tabela);
        return Ok(());
    }
    // MySQL: CREATE TABLE nova LIKE outra — a cópia da estrutura (campos, índices, CHECK com
    // nome novo, comentários); as FKs e o contador do AUTO_INCREMENT não vêm
    if depois.first().and_then(palavra).as_deref() == Some("LIKE")
        && let Some((ls, ln, _)) = nome_qualificado(&depois[1..])
    {
        let alvo = id(&ls, &ln);
        let Some(mut copia) = diagrama
            .tabelas
            .iter()
            .find(|t| t.id() == alvo || (ls.is_empty() && t.nome.eq_ignore_ascii_case(&ln)))
            .cloned()
        else {
            avisar(format!(
                "{}: copia {alvo} (LIKE), que não está no .sql; ficou de fora",
                id(&schema, &nome)
            ));
            return Ok(());
        };
        let original = copia.nome.clone();
        copia.schema = schema;
        copia.nome = nome;
        // O MySQL numera os CHECK da cópia na ordem dos nomes da original
        // (o CHECK sem nome da original já com o nome que o MySQL deu: `original_chk_N`)
        let mut n = 0;
        let mut com_nome: Vec<(String, Regra)> = copia
            .regras
            .drain(..)
            .map(|r| {
                let nome = if r.nome.starts_with(AUTOMATICO) {
                    n += 1;
                    format!("{}_chk_{n}", copia.nome)
                } else {
                    r.nome.clone()
                };
                (nome, r)
            })
            .collect();
        com_nome.sort_by(|a, b| a.0.cmp(&b.0));
        copia.regras = com_nome.into_iter().map(|(_, r)| r).collect();
        for (i, r) in copia.regras.iter_mut().enumerate() {
            r.nome = nome_de_check(format!("{}_check{}", copia.nome, i + 1));
        }
        for c in &mut copia.colunas {
            c.seq_atual = None;
        }
        // O índice de expressão leva a definição com o nome da tabela: o da cópia
        let de = format!(" ON {} (", juntar(&[Pedaco::Citado(original)]));
        let para = format!(" ON {} (", juntar(&[Pedaco::Citado(copia.nome.clone())]));
        for i in &mut copia.indices {
            i.definicao = i.definicao.replacen(&de, &para, 1);
        }
        diagrama.tabelas.retain(|t| t.id() != copia.id());
        diagrama.tabelas.push(copia);
        return Ok(());
    }
    let Some(Pedaco::Grupo(corpo)) = depois.first() else {
        avisar(format!(
            "{}: CREATE TABLE sem campos (como AS SELECT) não entra no diagrama",
            id(&schema, &nome)
        ));
        return Ok(());
    };
    let mut tabela = Tabela {
        schema,
        nome,
        unlogged: modificadores.iter().any(|m| m == "UNLOGGED"),
        ..Default::default()
    };
    if modificadores
        .iter()
        .any(|m| m == "TEMPORARY" || m == "TEMP")
    {
        avisar(format!(
            "{}: era TEMPORARY e no DDL sai como tabela comum",
            tabela.nome
        ));
    }
    let mut ligacoes = Vec::new();
    for definicao in corpo
        .split(|p| *p == Pedaco::Simbolo(','))
        .filter(|d| !d.is_empty())
    {
        definicao_da_tabela(definicao, &mut tabela, &mut ligacoes);
    }
    // MySQL: COMMENT = '...' depois dos parênteses
    if let Some(i) = depois
        .iter()
        .position(|p| palavra(p).as_deref() == Some("COMMENT"))
        && let Some(texto) = depois[i + 1..].iter().find_map(|p| {
            if let Pedaco::Texto(t) = p {
                Some(t.clone())
            } else {
                None
            }
        })
    {
        tabela.comentario = texto;
    }
    // MySQL: AUTO_INCREMENT = n depois dos parênteses (o próximo id): o campo vira identidade
    // com o último usado, como o leitor do catálogo
    if let Some(i) = depois
        .iter()
        .position(|p| palavra(p).as_deref() == Some("AUTO_INCREMENT"))
    {
        let n = depois[i + 1..].iter().find_map(|p| match p {
            Pedaco::Palavra(w) => w.parse::<i64>().ok(),
            _ => None,
        });
        if let (Some(n), Some(c)) = (
            n,
            tabela
                .colunas
                .iter_mut()
                .find(|c| c.tipo.to_lowercase().ends_with(" auto_increment")),
        ) {
            c.tipo = c.tipo[..c.tipo.len() - " auto_increment".len()]
                .trim()
                .to_string();
            c.identidade = "BY DEFAULT".into();
            c.seq_atual = Some(n - 1);
        }
    }
    // INHERITS (mãe, ...): os campos e os CHECK da mãe vêm antes, marcados como herdados
    let mut opcoes: Vec<Pedaco> = depois[1..].to_vec();
    if let Some(i) = opcoes
        .iter()
        .position(|p| palavra(p).as_deref() == Some("INHERITS"))
        && let Some(Pedaco::Grupo(g)) = opcoes.get(i + 1).cloned()
    {
        opcoes.drain(i..i + 2);
        for mae in g.split(|p| *p == Pedaco::Simbolo(',')) {
            let Some((ms, mn, _)) = nome_qualificado(mae) else {
                continue;
            };
            let alvo = id(&ms, &mn);
            let achada = diagrama
                .tabelas
                .iter()
                .find(|t| t.id() == alvo || (ms.is_empty() && t.nome.eq_ignore_ascii_case(&mn)));
            let Some(m) = achada else {
                avisar(format!(
                    "{}: herda de {alvo}, que não está no .sql (os campos de lá ficaram de fora)",
                    tabela.nome
                ));
                continue;
            };
            tabela.herda.push(m.id());
            let mut herdadas: Vec<Coluna> = Vec::new();
            for c in &m.colunas {
                if tabela.colunas.iter().any(|k| k.nome == c.nome) {
                    continue;
                }
                herdadas.push(Coluna {
                    herdada: true,
                    pk: false,
                    unico: false,
                    ..c.clone()
                });
            }
            let regras: Vec<Regra> = m
                .regras
                .iter()
                .map(|r| Regra {
                    herdada: true,
                    comentario: String::new(),
                    ..r.clone()
                })
                .collect();
            herdadas.append(&mut tabela.colunas);
            tabela.colunas = herdadas;
            tabela.regras.extend(regras);
        }
    }
    // A PK num campo herdado (`PRIMARY KEY (a)` com `a` da mãe): vale depois da herança
    if !tabela.herda.is_empty() {
        for definicao in corpo.split(|p| *p == Pedaco::Simbolo(',')) {
            let d = if definicao.first().and_then(palavra).as_deref() == Some("CONSTRAINT") {
                definicao.get(2..).unwrap_or(&[])
            } else {
                definicao
            };
            if d.first().and_then(palavra).as_deref() != Some("PRIMARY") {
                continue;
            }
            for n in colunas_do_grupo(d) {
                if let Some(c) = tabela
                    .colunas
                    .iter_mut()
                    .find(|c| c.nome.eq_ignore_ascii_case(&n))
                {
                    c.pk = true;
                    c.nulo = false;
                }
            }
        }
    }
    opcoes_da_tabela(&opcoes, &mut tabela);
    diagrama.tabelas.retain(|t| t.id() != tabela.id());
    diagrama.tabelas.push(tabela);
    diagrama.ligacoes.extend(ligacoes);
    Ok(())
}

// O que vem depois dos parênteses do CREATE TABLE: o particionamento fica guardado, o
// COMMENT e o AUTO_INCREMENT já foram lidos, ENGINE=InnoDB é o padrão; o resto vira aviso
fn opcoes_da_tabela(depois: &[Pedaco], tabela: &mut Tabela) {
    let mut i = 0;
    let mut outras = Vec::new();
    while i < depois.len() {
        let w = palavra(&depois[i]);
        let valor = |i: usize| {
            let j = if depois.get(i + 1) == Some(&Pedaco::Simbolo('=')) {
                i + 2
            } else {
                i + 1
            };
            (j, depois.get(j).cloned())
        };
        match w.as_deref() {
            Some("PARTITION") if depois.get(i + 1).and_then(palavra).as_deref() == Some("BY") => {
                let resto = &depois[i..];
                // Postgres: PARTITION BY RANGE (dt) — a chave; MySQL: a cláusula inteira
                let com_particoes = resto
                    .iter()
                    .filter(|p| matches!(p, Pedaco::Grupo(_)))
                    .count()
                    > 1
                    || resto
                        .iter()
                        .any(|p| palavra(p).as_deref() == Some("PARTITIONS"));
                tabela.particao = if com_particoes {
                    // MySQL: os nomes entre crases e sem o ENGINE de cada partição (que o
                    // mysqldump escreve e é sempre o da tabela)
                    let texto = if SCRIPT_MYSQL.with(|m| m.get()) {
                        juntar_crases(resto)
                    } else {
                        juntar(resto)
                    };
                    regex::Regex::new(r"(?i)\s*ENGINE\s*=\s*InnoDB")
                        .map(|r| r.replace_all(&texto, "").to_string())
                        .unwrap_or(texto)
                } else {
                    juntar(&resto[2..])
                };
                return finalizar_opcoes(outras, tabela);
            }
            Some("COMMENT") | Some("AUTO_INCREMENT") => {
                i = valor(i).0 + 1;
                continue;
            }
            // MySQL: o ENGINE e o charset da tabela ficam guardados (o padrão não)
            Some("ENGINE") => {
                let (j, v) = valor(i);
                let motor = v.as_ref().map(texto_de).unwrap_or_default();
                if !motor.eq_ignore_ascii_case("InnoDB") {
                    if SCRIPT_MYSQL.with(|m| m.get()) && !motor.is_empty() {
                        tabela.motor = motor;
                    } else {
                        outras.push(format!("ENGINE={motor}"));
                    }
                }
                i = j + 1;
                continue;
            }
            Some("DEFAULT") => {
                i += 1;
                continue;
            }
            Some("CHARSET") | Some("COLLATE") => {
                let (j, v) = valor(i);
                let valor = v.as_ref().map(texto_de).unwrap_or_default();
                guardar_charset(tabela, w.as_deref() == Some("COLLATE"), valor, &mut outras);
                i = j + 1;
                continue;
            }
            Some("CHARACTER") if depois.get(i + 1).and_then(palavra).as_deref() == Some("SET") => {
                let (j, v) = valor(i + 1);
                let valor = v.as_ref().map(texto_de).unwrap_or_default();
                guardar_charset(tabela, false, valor, &mut outras);
                i = j + 1;
                continue;
            }
            _ if depois[i] == Pedaco::Simbolo(',') => {}
            _ => {
                outras.push(juntar(&depois[i..]));
                break;
            }
        }
        i += 1;
    }
    finalizar_opcoes(outras, tabela);
}

// O charset (ou a collation) da tabela do MySQL: guardado, menos o padrão (utf8mb4 com
// utf8mb4_0900_ai_ci); no script do Postgres vira aviso
fn guardar_charset(tabela: &mut Tabela, collation: bool, valor: String, outras: &mut Vec<String>) {
    if !SCRIPT_MYSQL.with(|m| m.get()) {
        outras.push(format!(
            "{}={valor}",
            if collation { "COLLATE" } else { "CHARSET" }
        ));
        return;
    }
    let v = valor.to_lowercase();
    if collation {
        tabela.collation = if v == "utf8mb4_0900_ai_ci" {
            String::new()
        } else {
            v
        };
    } else {
        tabela.charset = if v == "utf8mb4" { String::new() } else { v };
    }
    // utf8mb4 com outra collation: o charset fica dito (a collation sozinha o diria também)
    if !tabela.collation.is_empty() && tabela.charset.is_empty() {
        tabela.charset = tabela.collation.split('_').next().unwrap_or("").to_string();
    }
}

// O aviso das opções da tabela que não foram guardadas
fn finalizar_opcoes(outras: Vec<String>, tabela: &Tabela) {
    if !outras.is_empty() {
        avisar(format!(
            "{}: opções da tabela que o diagrama não guarda (não vão no DDL): {}",
            tabela.nome,
            outras.join(", ")
        ));
    }
}

// Uma linha dentro do CREATE TABLE: restrição da tabela ou campo
fn definicao_da_tabela(def: &[Pedaco], tabela: &mut Tabela, ligacoes: &mut Vec<Ligacao>) {
    let primeira = palavra(&def[0]).unwrap_or_default();
    let (nome_restricao, def) = if primeira == "CONSTRAINT" && def.len() > 2 {
        (texto_de(&def[1]), &def[2..])
    } else {
        (String::new(), def)
    };
    let chave = palavra(&def[0]).unwrap_or_default();
    match chave.as_str() {
        "PRIMARY" => {
            // O nome que não é o padrão (`tabela_pkey`; o MySQL não guarda nome de PK)
            if !nome_restricao.is_empty()
                && nome_restricao
                    != crate::modulos::banco::ddl::nome_pg(&format!("{}_pkey", tabela.nome))
            {
                tabela.pk_nome = nome_restricao.clone();
            }
            for nome in colunas_do_grupo(def) {
                if let Some(c) = tabela
                    .colunas
                    .iter_mut()
                    .find(|c| c.nome.eq_ignore_ascii_case(&nome))
                {
                    c.pk = true;
                    c.nulo = false;
                }
            }
        }
        "UNIQUE" => {
            let nomes = colunas_do_grupo(def);
            // MySQL: UNIQUE KEY nome (campos)
            let nome_mysql = def
                .iter()
                .skip(1)
                .take_while(|p| !matches!(p, Pedaco::Grupo(_)))
                .filter(|p| !matches!(palavra(p).as_deref(), Some("KEY" | "INDEX")))
                .map(texto_de)
                .find(|n| !n.is_empty());
            let nome = if nome_restricao.is_empty() {
                nome_mysql.unwrap_or_default()
            } else {
                nome_restricao
            };
            let padrao = nome.is_empty()
                || nomes.len() == 1
                    && (nome == format!("{}_{}_key", tabela.nome, nomes[0]) || nome == nomes[0]);
            let invisivel = def
                .iter()
                .any(|p| palavra(p).as_deref() == Some("INVISIBLE"));
            if let ([unica], true, false) = (nomes.as_slice(), padrao, invisivel)
                && let Some(c) = tabela
                    .colunas
                    .iter_mut()
                    .find(|c| c.nome.eq_ignore_ascii_case(unica))
            {
                c.unico = true;
            } else if !nomes.is_empty() {
                tabela.indices.push(Indice {
                    nome: if nome.is_empty() {
                        format!("{}_{}_key", tabela.nome, nomes.join("_"))
                    } else {
                        nome
                    },
                    colunas: nomes,
                    unico: true,
                    restricao: true,
                    invisivel,
                    ..Default::default()
                });
            }
        }
        "FOREIGN" => {
            if let Some(l) = chave_estrangeira(def, &tabela.id(), nome_restricao) {
                ligacoes.push(l);
            }
        }
        "CHECK" => {
            if let Some(Pedaco::Grupo(g)) = def.get(1) {
                let nome = if nome_restricao.is_empty() && SCRIPT_MYSQL.with(|m| m.get()) {
                    nome_de_check(format!("{}_check{}", tabela.nome, tabela.regras.len() + 1))
                } else if nome_restricao.is_empty() {
                    nome_check_pg(tabela, g)
                } else {
                    nome_restricao
                };
                tabela.regras.push(Regra {
                    nome,
                    expressao: juntar(g),
                    ..Default::default()
                });
            }
        }
        // MySQL: `[FULLTEXT|SPATIAL] KEY nome (campos)` dentro do CREATE TABLE; o de prefixo
        // (`nome(10)`), o de expressão e o FULLTEXT levam a definição (para o MySQL)
        "KEY" | "INDEX" | "FULLTEXT" | "SPATIAL" if !campo_com_nome_de_chave(def) => {
            let tipo = if matches!(chave.as_str(), "FULLTEXT" | "SPATIAL") {
                format!("{chave} ")
            } else {
                String::new()
            };
            let resto = if tipo.is_empty() {
                &def[1..]
            } else {
                &def[1..]
            };
            let resto = match resto.first().and_then(palavra).as_deref() {
                Some("KEY" | "INDEX") => &resto[1..],
                _ => resto,
            };
            let Some(Pedaco::Grupo(g)) = resto.iter().find(|p| matches!(p, Pedaco::Grupo(_)))
            else {
                return;
            };
            let especial = !tipo.is_empty()
                || g.iter().any(|p| {
                    matches!(p, Pedaco::Grupo(_)) || palavra(p).as_deref() == Some("DESC")
                });
            let colunas: Vec<String> = g
                .split(|p| *p == Pedaco::Simbolo(','))
                .filter_map(|p| match p.first() {
                    Some(q @ (Pedaco::Palavra(_) | Pedaco::Citado(_))) => Some(texto_de(q)),
                    _ => None,
                })
                .collect();
            let nome = match resto.first() {
                Some(p @ (Pedaco::Palavra(_) | Pedaco::Citado(_))) => texto_de(p),
                _ => format!("{}_{}_idx", tabela.nome, colunas.join("_")),
            };
            let expressao = g
                .split(|p| *p == Pedaco::Simbolo(','))
                .any(|p| matches!(p.first(), Some(Pedaco::Grupo(_))));
            let invisivel = def
                .iter()
                .any(|p| palavra(p).as_deref() == Some("INVISIBLE"));
            tabela.indices.push(Indice {
                invisivel,
                definicao: if especial {
                    format!(
                        "CREATE {tipo}INDEX {} ON {} ({})",
                        juntar(&[Pedaco::Citado(nome.clone())]),
                        juntar(&[Pedaco::Citado(tabela.nome.clone())]),
                        juntar(g)
                    )
                } else {
                    String::new()
                },
                nome,
                colunas: if expressao { Vec::new() } else { colunas },
                unico: false,
                ..Default::default()
            });
        }
        "EXCLUDE" => {
            tabela.exclusoes.push(Regra {
                // Sem nome: o do Postgres, tabela_campos_excl (expressão vira "expr")
                nome: if nome_restricao.is_empty() {
                    let campos: Vec<String> = def
                        .iter()
                        .find_map(|p| match p {
                            Pedaco::Grupo(g) => Some(g),
                            _ => None,
                        })
                        .map(|g| {
                            g.split(|p| *p == Pedaco::Simbolo(','))
                                .map(|e| match e.first() {
                                    Some(Pedaco::Palavra(w)) => w.to_lowercase(),
                                    Some(Pedaco::Citado(w)) => w.clone(),
                                    _ => "expr".into(),
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    let base = format!("{}_{}_excl", tabela.nome, campos.join("_"));
                    let mut nome = base.clone();
                    let mut n = 0;
                    while tabela.exclusoes.iter().any(|x| x.nome == nome) {
                        n += 1;
                        nome = format!("{base}{n}");
                    }
                    nome
                } else {
                    nome_restricao
                },
                expressao: juntar(def),
                ..Default::default()
            });
        }
        _ if !nome_restricao.is_empty() || chave == "PERIOD" => {
            avisar(format!(
                "{}: restrição que o diagrama não guarda: {}",
                tabela.nome,
                resumo(def)
            ));
        }
        _ => campo(def, tabela, ligacoes),
    }
}

// Um campo: nome, tipo e as opções (NOT NULL, PRIMARY KEY, UNIQUE, DEFAULT, REFERENCES, COMMENT)
fn campo(def: &[Pedaco], tabela: &mut Tabela, ligacoes: &mut Vec<Ligacao>) {
    let nome = texto_de(&def[0]);
    if nome.is_empty() {
        return;
    }
    let mut coluna = Coluna {
        nome: nome.clone(),
        nulo: true,
        ..Default::default()
    };
    let opcoes = [
        "NOT",
        "NULL",
        "PRIMARY",
        "UNIQUE",
        "DEFAULT",
        "REFERENCES",
        "COMMENT",
        "CONSTRAINT",
        "CHECK",
        "GENERATED",
        "AUTO_INCREMENT",
        "AUTOINCREMENT",
        "IDENTITY",
        "COLLATE",
        "CHARACTER",
        "ON",
        "STORAGE",
        "COMPRESSION",
        // MySQL: `segredo INT INVISIBLE` (o modificador encerra o tipo)
        "INVISIBLE",
        "VISIBLE",
    ];
    // CHARACTER só encerra o tipo em `CHARACTER SET` (senão é `character varying(n)`)
    let encerra = |def: &[Pedaco], j: usize| {
        palavra(&def[j]).is_some_and(|w| {
            opcoes.contains(&w.as_str())
                && (w != "CHARACTER" || def.get(j + 1).and_then(palavra).as_deref() == Some("SET"))
                // MySQL: `b INT AS (expr)` (o GENERATED ALWAYS é opcional)
                || w == "AS" && matches!(def.get(j + 1), Some(Pedaco::Grupo(_)))
        })
    };
    let fim_do_tipo = (1..def.len())
        .find(|&j| encerra(def, j))
        .unwrap_or(def.len());
    coluna.tipo = juntar(&def[1..fim_do_tipo]);
    // MySQL: ENUM/SET com o escape de barra do MySQL nos valores (a quebra de linha vira \n,
    // como o catálogo devolve; o texto cru seria lido como espaço adiante)
    if SCRIPT_MYSQL.with(|m| m.get())
        && let (Some(w @ ("ENUM" | "SET")), Some(Pedaco::Grupo(g))) = (
            def.get(1)
                .and_then(palavra)
                .as_deref()
                .map(str::to_string)
                .as_deref(),
            def.get(2),
        )
    {
        let valores: Vec<String> = g
            .iter()
            .filter_map(|p| match p {
                Pedaco::Texto(t) => Some(format!("'{}'", escapar_mysql(t))),
                _ => None,
            })
            .collect();
        let resto = juntar(&def[3..fim_do_tipo]);
        coluna.tipo = format!(
            "{}({}){}{}",
            w.to_lowercase(),
            valores.join(","),
            if resto.is_empty() { "" } else { " " },
            resto
        );
    }
    let mut i = fim_do_tipo;
    let mut restricao: Option<String> = None;
    while i < def.len() {
        match palavra(&def[i]).as_deref() {
            Some("NOT") => {
                coluna.nulo = false;
                i += 1;
            }
            Some("PRIMARY") => {
                coluna.pk = true;
                coluna.nulo = false;
            }
            Some("UNIQUE") => coluna.unico = true,
            // Postgres: STORAGE / COMPRESSION do campo, como no ALTER COLUMN SET
            Some(w @ ("STORAGE" | "COMPRESSION")) => {
                if let Some(v) = def.get(i + 1).map(texto_de).filter(|v| !v.is_empty()) {
                    let v = v.to_lowercase();
                    if w == "STORAGE" {
                        coluna.armazenamento = v;
                    } else {
                        coluna.compressao = v;
                    }
                    i += 1;
                }
            }
            // COLLATE nome: fica no tipo (como o catálogo lê)
            Some("COLLATE") => {
                if let Some(p @ (Pedaco::Palavra(_) | Pedaco::Citado(_))) = def.get(i + 1) {
                    // `pg_catalog."C"` (o pg_dump qualifica): o schema do sistema sai, como o
                    // catálogo lê; outro schema fica
                    let qualificado = def.get(i + 2) == Some(&Pedaco::Simbolo('.'))
                        && matches!(def.get(i + 3), Some(Pedaco::Palavra(_) | Pedaco::Citado(_)));
                    let nome = if qualificado {
                        let q = &def[i + 3];
                        i += 2;
                        if texto_de(p).eq_ignore_ascii_case("pg_catalog") {
                            juntar(std::slice::from_ref(q))
                        } else {
                            juntar(&def[i - 1..=i + 1])
                        }
                    } else {
                        juntar(std::slice::from_ref(p))
                    };
                    coluna.tipo = format!("{} COLLATE {nome}", coluna.tipo);
                    i += 1;
                }
            }
            // MySQL: ON UPDATE CURRENT_TIMESTAMP[(n)]
            Some("ON") if def.get(i + 1).and_then(palavra).as_deref() == Some("UPDATE") => {
                let mut fim = i + 3;
                if matches!(def.get(fim), Some(Pedaco::Grupo(_))) {
                    fim += 1;
                }
                coluna.ao_atualizar = juntar(&def[(i + 2).min(def.len())..fim.min(def.len())]);
                i = fim;
                continue;
            }
            // GENERATED { ALWAYS | BY DEFAULT } AS IDENTITY [(opções)] e
            // GENERATED ALWAYS AS (expr) [STORED | VIRTUAL]
            Some("GENERATED") | Some("AS")
                if palavra(&def[i]).as_deref() == Some("GENERATED")
                    || matches!(def.get(i + 1), Some(Pedaco::Grupo(_))) =>
            {
                let mut j = i + 1;
                let mut modo = Vec::new();
                while let Some(w) = def.get(j).and_then(palavra) {
                    j += 1;
                    if w == "AS" {
                        break;
                    }
                    modo.push(w);
                }
                match def.get(j) {
                    Some(p) if palavra(p).as_deref() == Some("IDENTITY") => {
                        coluna.identidade = if modo.join(" ") == "BY DEFAULT" {
                            "BY DEFAULT".into()
                        } else {
                            "ALWAYS".into()
                        };
                        j += 1;
                        if let Some(Pedaco::Grupo(g)) = def.get(j) {
                            let o = opcoes_sequencia(g);
                            (coluna.seq_inicio, coluna.seq_passo) = (o.inicio, o.passo);
                            (coluna.seq_min, coluna.seq_max) = (o.min, o.max);
                            (coluna.seq_cache, coluna.seq_ciclo) = (o.cache, o.ciclo);
                            j += 1;
                        }
                    }
                    Some(Pedaco::Grupo(g)) => {
                        coluna.gerada = juntar(g);
                        j += 1;
                        match def.get(j).and_then(palavra).as_deref() {
                            Some("VIRTUAL") => {
                                coluna.gerada_virtual = true;
                                j += 1;
                            }
                            Some("STORED") => j += 1,
                            _ => {}
                        }
                    }
                    _ => {}
                }
                i = j;
                continue;
            }
            Some("AUTO_INCREMENT") | Some("AUTOINCREMENT") | Some("IDENTITY") => {
                if !coluna.tipo.to_lowercase().contains("auto_increment") {
                    coluna.tipo = format!("{} auto_increment", coluna.tipo).trim().to_string();
                }
            }
            Some("DEFAULT") => {
                let fim = (i + 1..def.len())
                    .find(|&j| encerra(def, j))
                    .unwrap_or(def.len());
                coluna.padrao = juntar(&def[i + 1..fim]);
                i = fim;
                continue;
            }
            Some("COMMENT") => {
                if let Some(Pedaco::Texto(t)) = def.get(i + 1) {
                    coluna.comentario = t.clone();
                }
            }
            Some("CHECK") => {
                if let Some(Pedaco::Grupo(g)) = def.get(i + 1) {
                    tabela.regras.push(Regra {
                        nome: restricao.take().unwrap_or_else(|| {
                            nome_de_check(format!("{}_{}_check", tabela.nome, nome))
                        }),
                        expressao: juntar(g),
                        ..Default::default()
                    });
                    i += 1;
                }
            }
            Some("NULL") | Some("KEY") => {}
            // O nome da restrição do campo (`CONSTRAINT x CHECK (...)`)
            Some("CONSTRAINT") => {
                restricao = def.get(i + 1).map(texto_de).filter(|n| !n.is_empty());
                i += 1;
            }
            Some("INVISIBLE") => coluna.invisivel = true,
            Some("VISIBLE") => {}
            Some("SRID") => {
                if let Some(Pedaco::Palavra(n)) = def.get(i + 1) {
                    coluna.srid = n.clone();
                    i += 1;
                }
            }
            Some("REFERENCES") => {
                let fim = def.len();
                if let Some((schema, alvo, depois)) = nome_qualificado(&def[i + 1..]) {
                    let para_colunas = match depois.first() {
                        Some(Pedaco::Grupo(g)) => nomes_do_grupo(g),
                        _ => Vec::new(),
                    };
                    let (ao_excluir, ao_atualizar) = acoes(depois);
                    ligacoes.push(Ligacao {
                        nome: format!("{}_{}_fkey", tabela.nome, nome),
                        de: tabela.id(),
                        de_colunas: vec![nome.clone()],
                        para: id(&schema, &alvo),
                        para_colunas,
                        inferida: false,
                        ao_excluir,
                        ao_atualizar,
                        ..atributos_fk(depois)
                    });
                }
                i = fim;
                continue;
            }
            // CHARACTER SET x: com COLLATE depois, o COLLATE já diz o charset (como o catálogo
            // lê); sozinho, avisado. O resto do campo (NOT NULL, DEFAULT) segue lido
            Some("CHARACTER") if def.get(i + 1).and_then(palavra).as_deref() == Some("SET") => {
                let cs = def.get(i + 2).map(texto_de).unwrap_or_default();
                let tem_collate = def[i..]
                    .iter()
                    .any(|p| palavra(p).as_deref() == Some("COLLATE"));
                if !tem_collate {
                    avisar(format!(
                        "{}.{}: opção do campo que o diagrama não guarda: CHARACTER SET {cs}",
                        tabela.nome, nome
                    ));
                }
                i += 3;
                continue;
            }
            Some(outra) => {
                avisar(format!(
                    "{}.{}: opção do campo que o diagrama não guarda: {}",
                    tabela.nome, nome, outra
                ));
            }
            None => {}
        }
        i += 1;
    }
    tabela.colunas.push(coluna);
}

// ALTER TABLE t ADD [CONSTRAINT n] FOREIGN KEY (...) REFERENCES r (...) | PRIMARY KEY | CHECK
// [NOT VALID] | UNIQUE | EXCLUDE (false quando não guardou)
fn alterar_tabela(comando: &[Pedaco], diagrama: &mut Diagrama) -> bool {
    let mut resto = &comando[2..];
    while resto
        .first()
        .and_then(palavra)
        .is_some_and(|w| w == "ONLY" || w == "IF" || w == "EXISTS")
    {
        resto = &resto[1..];
    }
    let Some((schema, nome, depois)) = nome_qualificado(resto) else {
        return false;
    };
    let origem = id(&schema, &nome);
    if let Some(feito) = alterar_outros(depois, &origem, comando, diagrama) {
        return feito;
    }
    let Some(add) = depois
        .iter()
        .position(|p| palavra(p).as_deref() == Some("ADD"))
    else {
        return false;
    };
    let def = &depois[add + 1..];
    let (nome_restricao, def) =
        if def.first().and_then(palavra).as_deref() == Some("CONSTRAINT") && def.len() > 2 {
            (texto_de(&def[1]), &def[2..])
        } else {
            (String::new(), def)
        };
    let nao_validada = def.windows(2).any(|w| {
        palavra(&w[0]).as_deref() == Some("NOT") && palavra(&w[1]).as_deref() == Some("VALID")
    });
    let def_sem = if nao_validada {
        &def[..def.len() - 2]
    } else {
        def
    };
    match def.first().and_then(palavra).as_deref() {
        Some("FOREIGN") => {
            if let Some(mut l) = chave_estrangeira(def_sem, &origem, nome_restricao) {
                l.nao_validada = nao_validada;
                diagrama.ligacoes.push(l);
            }
        }
        Some("CHECK" | "UNIQUE" | "EXCLUDE") => {
            let Some(t) = diagrama.tabela_mut(&origem).or_else(|| None) else {
                avisar(format!(
                    "{}: restrição para uma tabela que não está no .sql",
                    resumo(comando)
                ));
                return true;
            };
            let antes = (t.regras.len(), t.indices.len(), t.exclusoes.len());
            let mut ligacoes = Vec::new();
            let mut com_nome = Vec::new();
            if !nome_restricao.is_empty() {
                com_nome.push(Pedaco::Palavra("CONSTRAINT".into()));
                com_nome.push(Pedaco::Citado(nome_restricao));
            }
            com_nome.extend_from_slice(def_sem);
            definicao_da_tabela(&com_nome, t, &mut ligacoes);
            if nao_validada && t.regras.len() > antes.0 {
                t.regras.last_mut().unwrap().nao_validada = true;
            }
            let _ = antes;
        }
        Some("PRIMARY") => {
            let nomes = colunas_do_grupo(def);
            if let Some(t) = diagrama.tabela_mut(&origem) {
                if !nome_restricao.is_empty()
                    && nome_restricao
                        != crate::modulos::banco::ddl::nome_pg(&format!("{}_pkey", t.nome))
                {
                    t.pk_nome = nome_restricao.clone();
                }
                for c in t
                    .colunas
                    .iter_mut()
                    .filter(|c| nomes.iter().any(|n| n.eq_ignore_ascii_case(&c.nome)))
                {
                    c.pk = true;
                    c.nulo = false;
                }
            }
        }
        _ => {
            avisar(format!(
                "{}: ALTER TABLE que o diagrama não guarda",
                resumo(comando)
            ));
        }
    }
    true
}

// O ALTER TABLE que não é ADD: segurança por linha, ALTER COLUMN (SET DEFAULT, identidade,
// STORAGE, COMPRESSION) e ATTACH PARTITION. None: não é nenhum deles
fn alterar_outros(
    depois: &[Pedaco],
    origem: &str,
    comando: &[Pedaco],
    diagrama: &mut Diagrama,
) -> Option<bool> {
    let w: Vec<String> = depois
        .iter()
        .map(|p| palavra(p).unwrap_or_default())
        .collect();
    let primeira = w.first().map(String::as_str).unwrap_or("");
    let sem_tabela = |diagrama: &Diagrama| {
        diagrama.tabela(origem).is_none().then(|| {
            avisar(format!(
                "{}: ALTER TABLE de uma tabela que não está no .sql",
                resumo(comando)
            ));
        })
    };
    match primeira {
        "ENABLE" | "FORCE" if w.get(1).map(String::as_str) == Some("ROW") => {
            if sem_tabela(diagrama).is_some() {
                return Some(true);
            }
            let t = diagrama.tabela_mut(origem)?;
            if primeira == "ENABLE" {
                t.rls = true;
            } else {
                t.rls_forcada = true;
            }
            Some(true)
        }
        "ATTACH" if w.get(1).map(String::as_str) == Some("PARTITION") => {
            let (ps, pn, limites) = nome_qualificado(&depois[2..])?;
            let filha = id(&ps, &pn);
            if diagrama.tabela(&filha).is_none() || sem_tabela(diagrama).is_some() {
                avisar(format!(
                    "{}: partição que não está no .sql",
                    resumo(comando)
                ));
                return Some(true);
            }
            // A partição usa os campos da mãe (como o catálogo a lê)
            let t = diagrama.tabela_mut(&filha)?;
            t.particao_de = origem.to_string();
            t.limites = juntar(limites);
            t.colunas.clear();
            t.indices.clear();
            t.regras.clear();
            Some(true)
        }
        "ALTER" if w.get(1).map(String::as_str) == Some("COLUMN") => {
            let campo = texto_de(depois.get(2)?);
            let resto = &depois[3..];
            let r: Vec<&str> = w[3..].iter().map(String::as_str).collect();
            if sem_tabela(diagrama).is_some() {
                return Some(true);
            }
            let t = diagrama.tabela_mut(origem)?;
            let Some(c) = t
                .colunas
                .iter_mut()
                .find(|c| c.nome.eq_ignore_ascii_case(&campo))
            else {
                avisar(format!("{}: campo que não está no .sql", resumo(comando)));
                return Some(true);
            };
            match r.as_slice() {
                ["SET", "DEFAULT", ..] => c.padrao = juntar(&resto[2..]),
                ["DROP", "DEFAULT", ..] => c.padrao.clear(),
                ["SET", "NOT", "NULL", ..] => c.nulo = false,
                ["DROP", "NOT", "NULL", ..] => c.nulo = true,
                ["SET", "STORAGE", v, ..] => c.armazenamento = v.to_string(),
                ["SET", "COMPRESSION", ..] => {
                    c.compressao = resto
                        .get(2)
                        .map(texto_de)
                        .unwrap_or_default()
                        .to_lowercase()
                }
                ["ADD", "GENERATED", ..] => {
                    c.identidade = if r.get(2) == Some(&"ALWAYS") {
                        "ALWAYS".into()
                    } else {
                        "BY DEFAULT".into()
                    };
                    if let Some(Pedaco::Grupo(g)) =
                        resto.iter().find(|p| matches!(p, Pedaco::Grupo(_)))
                    {
                        let o = opcoes_sequencia(g);
                        (c.seq_inicio, c.seq_passo) = (o.inicio, o.passo);
                        (c.seq_min, c.seq_max) = (o.min, o.max);
                        (c.seq_cache, c.seq_ciclo) = (o.cache, o.ciclo);
                    }
                }
                _ => {
                    avisar(format!(
                        "{}: ALTER COLUMN que o diagrama não guarda",
                        resumo(comando)
                    ));
                }
            }
            Some(true)
        }
        _ => None,
    }
}

// `ALTER ... OWNER TO papel` (tabela, sequência, tipo, função, schema...)
fn dono(comando: &[Pedaco]) -> bool {
    let w: Vec<String> = comando
        .iter()
        .map(|p| palavra(p).unwrap_or_default())
        .collect();
    w.windows(2).any(|p| p[0] == "OWNER" && p[1] == "TO")
}

// CREATE EXTENSION [IF NOT EXISTS] nome [WITH] [SCHEMA s]
fn criar_extensao(comando: &[Pedaco], diagrama: &mut Diagrama) {
    let mut resto = &comando[2..];
    for (w, aviso) in [
        (
            "CASCADE",
            "o CASCADE não vai no DDL (as extensões que ela exige têm de existir no destino)",
        ),
        (
            "VERSION",
            "a VERSION não vai no DDL (o destino instala a versão que tiver)",
        ),
    ] {
        if comando.iter().any(|p| palavra(p).as_deref() == Some(w)) {
            avisar(format!("{}: {aviso}", resumo(comando)));
        }
    }
    if resto.first().and_then(palavra).as_deref() == Some("IF") {
        resto = &resto[3.min(resto.len())..];
    }
    let Some(nome) = resto.first().map(texto_de).filter(|n| !n.is_empty()) else {
        return;
    };
    let schema = resto
        .iter()
        .position(|p| palavra(p).as_deref() == Some("SCHEMA"))
        .and_then(|i| resto.get(i + 1))
        .map(texto_de)
        .unwrap_or_default();
    let e = if schema.is_empty() {
        nome
    } else {
        format!("{schema}.{nome}")
    };
    if !diagrama.extensoes.contains(&e) {
        diagrama.extensoes.push(e);
    }
}

// CREATE POLICY nome ON tabela [AS PERMISSIVE|RESTRICTIVE] [FOR cmd] [TO papéis]
// [USING (expr)] [WITH CHECK (expr)]
fn criar_politica(comando: &[Pedaco], diagrama: &mut Diagrama) -> bool {
    let nome = comando.get(2).map(texto_de).unwrap_or_default();
    if nome.is_empty() || comando.get(3).and_then(palavra).as_deref() != Some("ON") {
        return false;
    }
    let Some((schema, tabela, resto)) = nome_qualificado(&comando[4..]) else {
        return false;
    };
    let alvo = id(&schema, &tabela);
    let mut p = Politica {
        nome,
        ..Default::default()
    };
    let mut i = 0;
    while i < resto.len() {
        match palavra(&resto[i]).as_deref() {
            Some("AS") => {
                p.restritiva = resto.get(i + 1).and_then(palavra).as_deref() == Some("RESTRICTIVE");
                i += 2;
            }
            Some("FOR") => {
                p.comando = resto.get(i + 1).and_then(palavra).unwrap_or_default();
                i += 2;
            }
            Some("TO") => {
                i += 1;
                while let Some(papel) = resto.get(i).map(texto_de).filter(|n| !n.is_empty()) {
                    let maiusc = papel.to_uppercase();
                    if matches!(maiusc.as_str(), "USING" | "WITH") {
                        break;
                    }
                    // PUBLIC e CURRENT_USER/CURRENT_ROLE/SESSION_USER sem aspas: as palavras
                    let palavra_sql = matches!(resto.get(i), Some(Pedaco::Palavra(_)))
                        && super::seguro::papel_palavra(&papel).is_some();
                    p.papeis.push(if palavra_sql { maiusc } else { papel });
                    i += 1;
                    if resto.get(i) == Some(&Pedaco::Simbolo(',')) {
                        i += 1;
                    }
                }
            }
            Some("USING") => {
                if let Some(Pedaco::Grupo(g)) = resto.get(i + 1) {
                    p.usando = juntar(g);
                }
                i += 2;
            }
            Some("WITH") => {
                if let Some(Pedaco::Grupo(g)) = resto.get(i + 2) {
                    p.verificacao = juntar(g);
                }
                i += 3;
            }
            _ => i += 1,
        }
    }
    match diagrama.tabela_mut(&alvo).or(None) {
        Some(t) => {
            t.politicas.retain(|x| x.nome != p.nome);
            t.politicas.push(p);
            t.politicas.sort_by(|a, b| a.nome.cmp(&b.nome));
            true
        }
        None => {
            avisar(format!(
                "{}: política de uma tabela que não está no .sql",
                resumo(comando)
            ));
            true
        }
    }
}

// GRANT privilégios [(campos)] ON [TABLE] t TO papéis [WITH GRANT OPTION]. Só de tabela; o de
// outro objeto (schema, sequência, função) fica de fora
fn conceder(comando: &[Pedaco], diagrama: &mut Diagrama) -> bool {
    // GRANTED BY: quem concede é quem roda o script
    if let Some(i) = comando.windows(2).position(|w| {
        palavra(&w[0]).as_deref() == Some("GRANTED") && palavra(&w[1]).as_deref() == Some("BY")
    }) {
        avisar(format!(
            "{}: o GRANTED BY não vai no DDL (o privilégio fica concedido por quem roda o script)",
            resumo(comando)
        ));
        let mut sem = comando[..i].to_vec();
        sem.extend_from_slice(comando.get(i + 3..).unwrap_or(&[]));
        return conceder(&sem, diagrama);
    }
    let Some(on) = comando
        .iter()
        .position(|p| palavra(p).as_deref() == Some("ON"))
    else {
        return false;
    };
    let Some(to) = comando
        .iter()
        .position(|p| palavra(p).as_deref() == Some("TO"))
    else {
        return false;
    };
    let mut alvo = &comando[on + 1..to];
    match alvo.first().and_then(palavra).as_deref() {
        Some("TABLE") => alvo = &alvo[1..],
        Some(
            "SCHEMA" | "SEQUENCE" | "FUNCTION" | "PROCEDURE" | "ROUTINE" | "TYPE" | "DOMAIN"
            | "DATABASE" | "LANGUAGE" | "FOREIGN" | "LARGE" | "ALL" | "TABLESPACE",
        ) => return false,
        _ => {}
    }
    let Some((schema, tabela, _)) = nome_qualificado(alvo) else {
        return false;
    };
    let repassa = comando.windows(2).any(|w| {
        palavra(&w[0]).as_deref() == Some("GRANT") && palavra(&w[1]).as_deref() == Some("OPTION")
    });
    let fim_papeis = comando
        .iter()
        .position(|p| palavra(p).as_deref() == Some("WITH"))
        .filter(|&w| w > to)
        .unwrap_or(comando.len());
    let papeis: Vec<String> = comando[to + 1..fim_papeis]
        .split(|p| *p == Pedaco::Simbolo(','))
        .filter_map(|g| g.first().map(texto_de))
        .filter(|n| !n.is_empty())
        .map(|n| {
            if n.eq_ignore_ascii_case("PUBLIC") {
                "PUBLIC".into()
            } else {
                n
            }
        })
        .collect();
    // Os privilégios: SELECT, UPDATE (a, b), ALL [PRIVILEGES]
    let mut privilegios: Vec<(String, Vec<String>)> = Vec::new();
    for parte in comando[1..on].split(|p| *p == Pedaco::Simbolo(',')) {
        let Some(nome) = parte.first().and_then(palavra) else {
            continue;
        };
        let campos = match parte.get(1) {
            Some(Pedaco::Grupo(g)) => nomes_do_grupo(g),
            _ => Vec::new(),
        };
        if nome == "ALL" {
            for p in [
                "SELECT",
                "INSERT",
                "UPDATE",
                "DELETE",
                "TRUNCATE",
                "REFERENCES",
                "TRIGGER",
            ] {
                privilegios.push((p.into(), campos.clone()));
            }
        } else {
            privilegios.push((nome, campos));
        }
    }
    let Some(t) = diagrama.tabela_mut(&id(&schema, &tabela)) else {
        avisar(format!(
            "{}: privilégio de uma tabela que não está no .sql",
            resumo(comando)
        ));
        return true;
    };
    for papel in &papeis {
        for (privilegio, campos) in &privilegios {
            let colunas: Vec<String> = if campos.is_empty() {
                vec![String::new()]
            } else {
                campos.clone()
            };
            for coluna in colunas {
                let novo = Privilegio {
                    papel: papel.clone(),
                    privilegio: privilegio.clone(),
                    coluna,
                    repassa,
                };
                if !t.privilegios.contains(&novo) {
                    t.privilegios.push(novo);
                }
            }
        }
    }
    t.privilegios.sort_by(|a, b| {
        (&a.papel, &a.coluna, &a.privilegio).cmp(&(&b.papel, &b.coluna, &b.privilegio))
    });
    true
}

// COMMENT ON TABLE t IS '...' / COMMENT ON COLUMN t.c IS '...' / INDEX / CONSTRAINT c ON t /
// EXTENSION (o comentário da extensão vem com ela)
fn comentario(comando: &[Pedaco], diagrama: &mut Diagrama) {
    let alvo = palavra(&comando[2]).unwrap_or_default();
    let Some(Pedaco::Texto(texto)) = comando.last() else {
        return;
    };
    if alvo == "EXTENSION" {
        let nome = comando.get(3).map(texto_de).unwrap_or_default();
        avisar(format!(
            "comentário da extensão {nome}: não vai no DDL (o CREATE EXTENSION traz o comentário de fábrica; um comentário mudado se perde)"
        ));
        return;
    }
    if alvo == "INDEX" || alvo == "CONSTRAINT" {
        let nome = comando.get(3).map(texto_de).unwrap_or_default();
        let (indice, restricao) = if alvo == "INDEX" {
            // INDEX [schema.]nome
            let (schema, n, _) = nome_qualificado(&comando[3..]).unwrap_or_default();
            ((schema, n), None)
        } else {
            let tabela = comando
                .iter()
                .skip(4)
                .position(|p| palavra(p).as_deref() == Some("ON"))
                .and_then(|i| nome_qualificado(&comando[4 + i + 1..]))
                .map(|(s, t, _)| id(&s, &t));
            ((String::new(), nome.clone()), tabela)
        };
        let mut achou = false;
        let ids: Vec<String> = diagrama.tabelas.iter().map(|t| t.id()).collect();
        for (k, tid) in ids.iter().enumerate() {
            if let Some(r) = &restricao
                && !(tid == r || tid.rsplit('.').next() == Some(r.rsplit('.').next().unwrap_or(r)))
            {
                continue;
            }
            let t = &mut diagrama.tabelas[k];
            if !indice.0.is_empty() && !t.schema.eq_ignore_ascii_case(&indice.0) {
                continue;
            }
            let nome = &indice.1;
            let pk = if t.pk_nome.is_empty() {
                crate::modulos::banco::ddl::nome_pg(&format!("{}_pkey", t.nome))
            } else {
                t.pk_nome.clone()
            };
            if restricao.is_some() && *nome == pk && t.colunas.iter().any(|c| c.pk) {
                t.pk_comentario = texto.clone();
                achou = true;
            } else if let Some(i) = t.indices.iter_mut().find(|i| &i.nome == nome) {
                i.comentario = texto.clone();
                achou = true;
            } else if restricao.is_some() {
                if let Some(r) = t
                    .regras
                    .iter_mut()
                    .chain(t.exclusoes.iter_mut())
                    .find(|r| &r.nome == nome)
                {
                    r.comentario = texto.clone();
                    achou = true;
                }
            }
            if achou {
                break;
            }
        }
        if !achou && let Some(r) = &restricao {
            let curto = r.rsplit('.').next().unwrap_or(r).to_string();
            if let Some(g) = diagrama.ligacoes.iter_mut().find(|g| {
                g.nome == indice.1
                    && (g.de == *r || g.de.rsplit('.').next() == Some(curto.as_str()))
            }) {
                g.comentario = texto.clone();
                achou = true;
            }
        }
        if !achou {
            avisar(format!(
                "comentário de {} {}: o objeto não está no .sql (ficou de fora)",
                alvo.to_lowercase(),
                indice.1
            ));
        }
        return;
    }
    let partes: Vec<String> = comando[3..]
        .iter()
        .take_while(|p| palavra(p).as_deref() != Some("IS"))
        .filter(|p| **p != Pedaco::Simbolo('.'))
        .map(texto_de)
        .collect();
    match (alvo.as_str(), partes.as_slice()) {
        ("TABLE", [t]) => definir_comentario(diagrama, "", t, None, texto),
        ("TABLE", [s, t]) => definir_comentario(diagrama, s, t, None, texto),
        ("COLUMN", [t, c]) => definir_comentario(diagrama, "", t, Some(c), texto),
        ("COLUMN", [s, t, c]) => definir_comentario(diagrama, s, t, Some(c), texto),
        _ => {}
    }
}

// Põe o comentário na tabela ou no campo (procura com e sem schema)
fn definir_comentario(
    diagrama: &mut Diagrama,
    schema: &str,
    tabela: &str,
    coluna: Option<&String>,
    texto: &str,
) {
    let alvo = diagrama.tabelas.iter_mut().find(|t| {
        t.nome.eq_ignore_ascii_case(tabela)
            && (schema.is_empty() || t.schema.eq_ignore_ascii_case(schema))
    });
    let Some(t) = alvo else {
        avisar(format!(
            "comentário de {tabela}: a tabela não está no .sql (ficou de fora)"
        ));
        return;
    };
    {
        match coluna {
            None => t.comentario = texto.to_string(),
            Some(c) => {
                if let Some(col) = t
                    .colunas
                    .iter_mut()
                    .find(|x| x.nome.eq_ignore_ascii_case(c))
                {
                    col.comentario = texto.to_string();
                } else {
                    avisar(format!(
                        "comentário de {tabela}.{c}: o campo não está no .sql (ficou de fora)"
                    ));
                }
            }
        }
    }
}
// #endregion

// #region Auxiliares de comandos
// FOREIGN KEY (a, b) REFERENCES t (x, y)
fn chave_estrangeira(def: &[Pedaco], origem: &str, nome: String) -> Option<Ligacao> {
    let de_colunas = colunas_do_grupo(def);
    let refs = def
        .iter()
        .position(|p| palavra(p).as_deref() == Some("REFERENCES"))?;
    let (schema, alvo, depois) = nome_qualificado(&def[refs + 1..])?;
    let para_colunas = match depois.first() {
        Some(Pedaco::Grupo(g)) => nomes_do_grupo(g),
        _ => Vec::new(),
    };
    let (ao_excluir, ao_atualizar) = acoes(depois);
    Some(Ligacao {
        nome,
        de: origem.to_string(),
        de_colunas,
        para: id(&schema, &alvo),
        para_colunas,
        inferida: false,
        ao_excluir,
        ao_atualizar,
        ..atributos_fk(depois)
    })
}

// MATCH FULL, DEFERRABLE [INITIALLY DEFERRED] e o `SET NULL (b)` depois do REFERENCES
fn atributos_fk(depois: &[Pedaco]) -> Ligacao {
    let palavras: Vec<String> = depois
        .iter()
        .map(|p| palavra(p).unwrap_or_default())
        .collect();
    let tem = |a: &str, b: &str| palavras.windows(2).any(|w| w[0] == a && w[1] == b);
    let mut so_campos = Vec::new();
    for (i, w) in palavras.iter().enumerate() {
        if w == "SET"
            && i >= 2
            && palavras[i - 1] == "DELETE"
            && let Some(Pedaco::Grupo(g)) = depois.get(i + 2)
        {
            so_campos = nomes_do_grupo(g);
        }
    }
    Ligacao {
        completa: tem("MATCH", "FULL"),
        adiavel: if tem("INITIALLY", "DEFERRED") {
            "DEFERRABLE INITIALLY DEFERRED".into()
        } else if palavras.iter().any(|w| w == "DEFERRABLE") && !tem("NOT", "DEFERRABLE") {
            "DEFERRABLE".into()
        } else {
            String::new()
        },
        so_campos,
        ..Default::default()
    }
}

// `ON DELETE CASCADE ON UPDATE SET NULL` depois do REFERENCES ("" quando NO ACTION)
fn acoes(depois: &[Pedaco]) -> (String, String) {
    let mut excluir = String::new();
    let mut atualizar = String::new();
    let mut i = 0;
    while i + 2 < depois.len() + 1 {
        if palavra(&depois[i]).as_deref() == Some("ON") {
            let quando = depois.get(i + 1).and_then(palavra).unwrap_or_default();
            let a = depois.get(i + 2).and_then(palavra).unwrap_or_default();
            let acao = match a.as_str() {
                "SET" => format!(
                    "SET {}",
                    depois.get(i + 3).and_then(palavra).unwrap_or_default()
                ),
                "NO" => String::new(),
                outro => outro.to_string(),
            };
            match quando.as_str() {
                "DELETE" => excluir = acao,
                "UPDATE" => atualizar = acao,
                _ => {}
            }
            i += 2;
        }
        i += 1;
        if i >= depois.len() {
            break;
        }
    }
    (excluir, atualizar)
}

// CREATE [UNIQUE] INDEX [CONCURRENTLY] [IF NOT EXISTS] nome ON [ONLY] tabela [USING m] (campos)
fn criar_indice(comando: &[Pedaco], diagrama: &mut Diagrama) -> bool {
    let unico = comando.get(1).and_then(palavra).as_deref() == Some("UNIQUE");
    let Some(on) = comando
        .iter()
        .position(|p| palavra(p).as_deref() == Some("ON"))
    else {
        return false;
    };
    let nome = comando[..on]
        .iter()
        .rev()
        .find(|p| matches!(p, Pedaco::Palavra(_) | Pedaco::Citado(_)))
        .map(texto_de)
        .unwrap_or_default();
    let mut resto = &comando[on + 1..];
    if resto.first().and_then(palavra).as_deref() == Some("ONLY") {
        resto = &resto[1..];
    }
    let Some((schema, tabela, depois)) = nome_qualificado(resto) else {
        return false;
    };
    let Some(Pedaco::Grupo(g)) = depois.iter().find(|p| matches!(p, Pedaco::Grupo(_))) else {
        return false;
    };
    let partes: Vec<&[Pedaco]> = g.split(|p| *p == Pedaco::Simbolo(',')).collect();
    // Só campos (com ASC/DESC no máximo): senão, índice de expressão
    let simples = partes.iter().all(|p| {
        !p.is_empty()
            && matches!(p[0], Pedaco::Palavra(_) | Pedaco::Citado(_))
            && p[1..]
                .iter()
                .all(|x| matches!(palavra(x).as_deref(), Some("ASC" | "DESC")))
    });
    // WHERE, INCLUDE e WITH (fillfactor...) só cabem na definição inteira
    let tem_where = depois
        .iter()
        .any(|p| matches!(palavra(p).as_deref(), Some("WHERE" | "INCLUDE" | "WITH")));
    let colunas = if simples && !tem_where {
        partes.iter().map(|p| texto_de(&p[0])).collect()
    } else {
        Vec::new()
    };
    let alvo = id(&schema, &tabela);
    let Some(t) = diagrama.tabelas.iter_mut().find(|t| {
        t.id() == alvo
            || ((schema.is_empty() || schema == "public")
                && t.nome == tabela
                && t.schema.is_empty())
    }) else {
        avisar(format!(
            "{nome}: o índice é de {alvo}, que não está no .sql (ficou de fora)"
        ));
        return true;
    };
    t.indices.push(Indice {
        nome,
        colunas,
        unico,
        definicao: juntar(comando),
        ..Default::default()
    });
    true
}

// CREATE TYPE nome AS ENUM ('a', 'b') / CREATE DOMAIN nome [AS] base [NOT NULL] [CHECK (...)]
fn criar_tipo(comando: &[Pedaco], diagrama: &mut Diagrama) -> bool {
    let dominio = comando.get(1).and_then(palavra).as_deref() == Some("DOMAIN");
    let Some((schema, nome, depois)) = nome_qualificado(&comando[2..]) else {
        return false;
    };
    let depois = if depois.first().and_then(palavra).as_deref() == Some("AS") {
        &depois[1..]
    } else {
        depois
    };
    let schema = if schema.is_empty() {
        "public".to_string()
    } else {
        schema
    };
    let tipo = if dominio {
        let fim = depois
            .iter()
            .position(|p| {
                matches!(
                    palavra(p).as_deref(),
                    Some("NOT" | "NULL" | "CHECK" | "DEFAULT" | "CONSTRAINT" | "COLLATE")
                )
            })
            .unwrap_or(depois.len());
        let regra_inicio = depois
            .iter()
            .position(|p| palavra(p).as_deref() == Some("CHECK"));
        TipoUsuario {
            schema,
            nome,
            tipo: "dominio".into(),
            base: juntar(&depois[..fim]),
            regra: regra_inicio
                .map(|i| juntar(&depois[i..]))
                .unwrap_or_default(),
            nao_nulo: depois.windows(2).any(|w| {
                palavra(&w[0]).as_deref() == Some("NOT")
                    && palavra(&w[1]).as_deref() == Some("NULL")
            }),
            ..Default::default()
        }
    } else if let Some(Pedaco::Grupo(g)) = depois.first() {
        // CREATE TYPE nome AS (campo tipo, ...): o composto
        TipoUsuario {
            schema,
            nome,
            tipo: "composto".into(),
            campos: g
                .split(|p| *p == Pedaco::Simbolo(','))
                .filter(|p| !p.is_empty())
                .map(|p| Coluna {
                    nome: texto_de(&p[0]),
                    tipo: juntar(&p[1..]),
                    nulo: true,
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }
    } else {
        if depois.first().and_then(palavra).as_deref() != Some("ENUM") {
            return false;
        }
        let Some(Pedaco::Grupo(g)) = depois.get(1) else {
            return false;
        };
        let valores = g
            .iter()
            .filter_map(|p| {
                if let Pedaco::Texto(t) = p {
                    Some(t.clone())
                } else {
                    None
                }
            })
            .collect();
        TipoUsuario {
            schema,
            nome,
            tipo: "enum".into(),
            valores,
            ..Default::default()
        }
    };
    diagrama
        .tipos
        .retain(|t| !(t.schema == tipo.schema && t.nome == tipo.nome));
    diagrama.tipos.push(tipo);
    true
}

// O schema e o nome no começo (`a.b` ou só `b`) e o que vem depois
fn nome_qualificado(pedacos: &[Pedaco]) -> Option<(String, String, &[Pedaco])> {
    let primeiro = texto_de(pedacos.first()?);
    if primeiro.is_empty() {
        return None;
    }
    if pedacos.get(1) == Some(&Pedaco::Simbolo('.')) {
        let segundo = texto_de(pedacos.get(2)?);
        // banco.schema.tabela (SQL Server): fica o schema e a tabela
        if pedacos.get(3) == Some(&Pedaco::Simbolo('.')) {
            return Some((segundo, texto_de(pedacos.get(4)?), &pedacos[5..]));
        }
        return Some((primeiro, segundo, &pedacos[3..]));
    }
    Some((String::new(), primeiro, &pedacos[1..]))
}

// Os campos do primeiro grupo entre parênteses
fn colunas_do_grupo(def: &[Pedaco]) -> Vec<String> {
    def.iter()
        .find_map(|p| {
            if let Pedaco::Grupo(g) = p {
                Some(nomes_do_grupo(g))
            } else {
                None
            }
        })
        .unwrap_or_default()
}

// Os nomes separados por vírgula de um grupo (sem `ASC`, tamanho de índice etc.)
fn nomes_do_grupo(grupo: &[Pedaco]) -> Vec<String> {
    grupo
        .split(|p| *p == Pedaco::Simbolo(','))
        .filter_map(|parte| parte.first().map(texto_de))
        .filter(|n| !n.is_empty())
        .collect()
}

// Refaz as referências para o id real da tabela (o DDL pode omitir o schema)
fn resolver_referencias(diagrama: &mut Diagrama) {
    let ids: Vec<(String, String)> = diagrama
        .tabelas
        .iter()
        .map(|t| (t.id(), t.nome.to_lowercase()))
        .collect();
    let achar = |alvo: &str| -> Option<String> {
        if ids.iter().any(|(id, _)| id == alvo) {
            return Some(alvo.to_string());
        }
        let nome = alvo.rsplit('.').next().unwrap_or(alvo).to_lowercase();
        ids.iter()
            .find(|(_, n)| *n == nome)
            .map(|(id, _)| id.clone())
    };
    let mut ligacoes = Vec::new();
    for mut l in std::mem::take(&mut diagrama.ligacoes) {
        if let (Some(de), Some(para)) = (achar(&l.de), achar(&l.para)) {
            l.de = de;
            l.para = para;
            if l.para_colunas.is_empty()
                && let Some(t) = diagrama.tabela(&l.para)
            {
                l.para_colunas = t
                    .colunas
                    .iter()
                    .filter(|c| c.pk)
                    .map(|c| c.nome.clone())
                    .collect();
            }
            ligacoes.push(l);
        }
    }
    diagrama.ligacoes = ligacoes;
}

// O identificador `schema.nome` (ou só `nome`)
fn id(schema: &str, nome: &str) -> String {
    if schema.is_empty() {
        nome.to_string()
    } else {
        format!("{schema}.{nome}")
    }
}
// #endregion

// #region Pedaços do SQL
// A palavra em maiúsculas (só palavras sem aspas)
// `key integer NOT NULL` (o Postgres deixa a palavra sem aspas como nome de campo): é campo,
// não o `KEY nome (campos)` do MySQL
fn campo_com_nome_de_chave(def: &[Pedaco]) -> bool {
    const TIPOS: &[&str] = &[
        "INTEGER",
        "INT",
        "INT2",
        "INT4",
        "INT8",
        "BIGINT",
        "SMALLINT",
        "TEXT",
        "VARCHAR",
        "CHARACTER",
        "CHAR",
        "NUMERIC",
        "DECIMAL",
        "BOOLEAN",
        "BOOL",
        "DATE",
        "TIMESTAMP",
        "TIMESTAMPTZ",
        "TIME",
        "TIMETZ",
        "UUID",
        "JSON",
        "JSONB",
        "BYTEA",
        "SERIAL",
        "BIGSERIAL",
        "SMALLSERIAL",
        "REAL",
        "DOUBLE",
        "FLOAT",
        "FLOAT4",
        "FLOAT8",
        "INTERVAL",
        "INET",
        "CIDR",
        "MACADDR",
        "MONEY",
        "XML",
        "BIT",
        "VARBIT",
        "CITEXT",
        "TSVECTOR",
    ];
    def.get(1)
        .and_then(palavra)
        .is_some_and(|w| TIPOS.contains(&w.as_str()))
}

fn palavra(p: &Pedaco) -> Option<String> {
    if let Pedaco::Palavra(w) = p {
        Some(w.to_uppercase())
    } else {
        None
    }
}

// O nome de um pedaço (palavra ou entre aspas)
fn texto_de(p: &Pedaco) -> String {
    match p {
        Pedaco::Palavra(w) | Pedaco::Citado(w) => w.clone(),
        _ => String::new(),
    }
}

// Junta pedaços de volta em texto (o tipo `varchar(80)`, o default `now()`)
// O nome que o Postgres dá ao CHECK de tabela sem nome: `t_campo_check` quando usa um campo
// só, `t_check` quando usa vários (ou nenhum); com número no fim se o nome já existe
fn nome_check_pg(tabela: &Tabela, g: &[Pedaco]) -> String {
    fn nomes(g: &[Pedaco], saida: &mut Vec<String>) {
        for p in g {
            match p {
                Pedaco::Palavra(w) => saida.push(w.to_lowercase()),
                Pedaco::Citado(w) => saida.push(w.clone()),
                Pedaco::Grupo(x) => nomes(x, saida),
                _ => {}
            }
        }
    }
    let mut lidos = Vec::new();
    nomes(g, &mut lidos);
    let mut usados: Vec<&str> = tabela
        .colunas
        .iter()
        .map(|c| c.nome.as_str())
        .filter(|c| lidos.iter().any(|l| l == c))
        .collect();
    usados.dedup();
    let base = match usados.as_slice() {
        [c] => format!("{}_{c}_check", tabela.nome),
        _ => format!("{}_check", tabela.nome),
    };
    let existe = |n: &str| tabela.regras.iter().any(|r| r.nome == n);
    if !existe(&base) {
        return base;
    }
    (1..)
        .map(|i| format!("{base}{i}"))
        .find(|n| !existe(n))
        .unwrap_or(base)
}

// O texto com o escape de barra do MySQL (como o information_schema escreve o ENUM)
fn escapar_mysql(t: &str) -> String {
    let mut s = String::new();
    for c in t.chars() {
        match c {
            '\\' => s.push_str("\\\\"),
            '\'' => s.push_str("''"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            '\0' => s.push_str("\\0"),
            c => s.push(c),
        }
    }
    s
}

fn juntar(pedacos: &[Pedaco]) -> String {
    // No script do MySQL, o nome simples (minúsculas, dígitos, _) sai sem aspas, como o
    // catálogo de lá escreve (o "x" do MySQL é um texto)
    let mysql = SCRIPT_MYSQL.with(|m| m.get());
    juntar_com(pedacos, &|w: &str| {
        let simples = w
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_lowercase() || c == '_')
            && w.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if mysql
            && simples
            && !crate::modulos::banco::ddl::RESERVADAS.contains(&w)
            && !crate::modulos::banco::reservadas::reservada(w, true)
            && !crate::modulos::banco::reservadas::reservada(w, false)
        {
            w.to_string()
        } else {
            format!("\"{}\"", w.replace('"', "\"\""))
        }
    })
}

// Como `juntar`, com os nomes entre crases (a cláusula de partição do MySQL vai como veio)
fn juntar_crases(pedacos: &[Pedaco]) -> String {
    juntar_com(pedacos, &|w: &str| format!("`{}`", w.replace('`', "``")))
}

fn juntar_com(pedacos: &[Pedaco], citar: &dyn Fn(&str) -> String) -> String {
    let mut saida = String::new();
    for p in pedacos {
        let parte = match p {
            Pedaco::Palavra(w) => w.clone(),
            Pedaco::Citado(w) => citar(w),
            Pedaco::Texto(t) => format!("'{}'", t.replace('\'', "''")),
            Pedaco::Simbolo(c) => c.to_string(),
            Pedaco::Grupo(g) => format!("({})", juntar_com(g, citar)),
        };
        const OPERADORES: [char; 10] = ['*', '+', '-', '/', '=', '<', '>', '|', '%', '&'];
        let operador = matches!(p, Pedaco::Simbolo(c) if OPERADORES.contains(c));
        // Operador binário com espaço dos dois lados (`preco * qtd`, `a >= b`); o unário
        // (`-1`, `(-x)`) e o de dois caracteres (`>=`, `||`) ficam juntos
        let unario = saida.trim_end().is_empty()
            || saida.trim_end().ends_with(['(', ','])
            || saida.ends_with(OPERADORES);
        // A variável do MySQL (`@x`, `@@x`): o @ com espaço antes, colado no nome
        let cola = if matches!(p, Pedaco::Simbolo('@')) {
            saida.ends_with('@') || saida.is_empty() || saida.ends_with('(')
        } else if saida.ends_with('@') {
            true
        } else if operador {
            unario || saida.ends_with(OPERADORES)
        } else {
            matches!(p, Pedaco::Grupo(_) | Pedaco::Simbolo(_))
                || saida.ends_with(['(', ':', '.', '['])
                || saida.is_empty()
                || (saida.ends_with(OPERADORES) && unario_antes(&saida))
        };
        if !cola {
            saida.push(' ');
        }
        saida.push_str(&parte);
    }
    // A vírgula ganha o espaço depois pela regra acima; os literais ficam como vieram
    saida
}

// START WITH n / INCREMENT BY n (o `BY` e o `WITH` são opcionais) da identidade
// As opções da sequência de uma identidade (START, INCREMENT, MINVALUE, MAXVALUE, CACHE,
// CYCLE; o `BY` e o `WITH` são opcionais, e `NO MINVALUE`/`NO CYCLE` são o padrão)
#[derive(Default)]
struct OpcoesSeq {
    inicio: Option<i64>,
    passo: Option<i64>,
    min: Option<i64>,
    max: Option<i64>,
    cache: Option<i64>,
    ciclo: bool,
}

fn opcoes_sequencia(g: &[Pedaco]) -> OpcoesSeq {
    let mut o = OpcoesSeq::default();
    let mut i = 0;
    while i < g.len() {
        let w = palavra(&g[i]);
        let numero = |i: &mut usize| {
            let mut j = *i + 1;
            if matches!(g.get(j).and_then(palavra).as_deref(), Some("WITH" | "BY")) {
                j += 1;
            }
            let negativo = matches!(g.get(j), Some(Pedaco::Simbolo('-')));
            if negativo {
                j += 1;
            }
            let v = g
                .get(j)
                .and_then(|p| {
                    if let Pedaco::Palavra(n) = p {
                        n.parse::<i64>().ok()
                    } else {
                        None
                    }
                })
                .map(|n| if negativo { -n } else { n });
            if v.is_some() {
                *i = j;
            }
            v
        };
        match w.as_deref() {
            Some("NO") => i += 1,
            Some("START") => o.inicio = numero(&mut i),
            Some("INCREMENT") => o.passo = numero(&mut i),
            Some("MINVALUE") => o.min = numero(&mut i),
            Some("MAXVALUE") => o.max = numero(&mut i),
            Some("CACHE") => o.cache = numero(&mut i).filter(|&n| n != 1),
            Some("CYCLE") => o.ciclo = true,
            _ => {}
        }
        i += 1;
    }
    o
}

// O operador no fim do texto é unário (`-` no começo, depois de `(` ou de `,`)
fn unario_antes(saida: &str) -> bool {
    let sem = saida.trim_end_matches(['*', '+', '-', '/', '=', '<', '>', '|', '%', '&']);
    sem.trim_end().is_empty() || sem.trim_end().ends_with(['(', ','])
}

// A versão do MySQL de destino: um `/*!NNNNN */` acima dela é comentário
const VERSAO_MYSQL: u64 = 80400;

// Divide o SQL em pedaços, sem comentários (`--`, `/* */`, `#` do MySQL). `mysql`: a barra
// escapa dentro do texto e o `#` abre comentário (no Postgres não, fora do E'...')
fn tokens(sql: &str, mysql: bool) -> Result<Vec<Pedaco>, String> {
    let c: Vec<char> = sql.chars().collect();
    let mut i = 0;
    let mut saida = Vec::new();
    // MySQL: `/*!80000 INVISIBLE */` é código (que o MySQL daquela versão em diante roda)
    let mut versionados = 0;
    while i < c.len() {
        let ch = c[i];
        if mysql && ch == '/' && c.get(i + 1) == Some(&'*') && c.get(i + 2) == Some(&'!') {
            i += 3;
            let inicio = i;
            while i < c.len() && c[i].is_ascii_digit() {
                i += 1;
            }
            let versao: u64 = c[inicio..i].iter().collect::<String>().parse().unwrap_or(0);
            // O trecho é ignorado (como comentário) quando é de versão acima da 8.4 (o MySQL
            // de destino não roda) ou quando começa definições novas com `,` (o mysqldump não
            // escreve assim, e um trecho inválido não pode virar coluna)
            let resto: String = c[i..].iter().take_while(|x| x.is_whitespace()).collect();
            let comeca_com_virgula = c.get(i + resto.chars().count()) == Some(&',');
            if versao > VERSAO_MYSQL || comeca_com_virgula {
                let mut fim = i;
                while fim + 1 < c.len() && !(c[fim] == '*' && c[fim + 1] == '/') {
                    fim += 1;
                }
                let trecho: String = c[i..fim.min(c.len())].iter().collect();
                let trecho: String = trecho.split_whitespace().collect::<Vec<_>>().join(" ");
                let trecho: String = trecho.chars().take(60).collect();
                avisar(format!(
                    "o trecho /*!{versao} {} */ foi ignorado ({})",
                    trecho.replace("*/", "* /"),
                    if versao > VERSAO_MYSQL {
                        "a versão é maior que a do MySQL 8.4, que o trata como comentário"
                    } else {
                        "começa com vírgula, acrescentando definições que o diagrama não confere"
                    }
                ));
                i = fim + 2;
                continue;
            }
            versionados += 1;
        } else if versionados > 0 && ch == '*' && c.get(i + 1) == Some(&'/') {
            i += 2;
            versionados -= 1;
        } else if ch.is_whitespace() {
            i += 1;
        } else if ch == '-' && c.get(i + 1) == Some(&'-') || ch == '#' && mysql {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
        } else if ch == '*' && c.get(i + 1) == Some(&'/') && c.get(i + 2) != Some(&'*') {
            // Um `*/` fora de comentário: os dois bancos dão erro de sintaxe
            let linha = c[..i].iter().filter(|x| **x == '\n').count() + 1;
            return Err(format!(
                "o .sql tem um */ solto na linha {linha}, fora de um comentário (o banco daria erro de sintaxe)."
            ));
        } else if ch == '/' && c.get(i + 1) == Some(&'*') {
            // No Postgres o comentário aninha (`/* a /* b */ c */` é um só); no MySQL não
            let inicio = i;
            i += 2;
            let mut nivel = 1;
            while i + 1 < c.len() && nivel > 0 {
                if c[i] == '*' && c[i + 1] == '/' {
                    nivel -= 1;
                    i += 2;
                } else if !mysql && c[i] == '/' && c[i + 1] == '*' {
                    nivel += 1;
                    ANINHADO.with(|a| a.set(true));
                    i += 2;
                } else {
                    i += 1;
                }
            }
            if nivel > 0 {
                let linha = c[..inicio].iter().filter(|x| **x == '\n').count() + 1;
                return Err(format!(
                    "o .sql tem um comentário /* que não fecha, aberto na linha {linha}: o resto do arquivo ficaria dentro dele."
                ));
            }
        } else if ch == '\'' || (ch == 'E' || ch == 'N') && c.get(i + 1) == Some(&'\'') {
            let escape = ch == 'E' || mysql;
            if ch != '\'' {
                i += 1;
            }
            let (texto, fim) = ate_fechar(&c, i, '\'', '\'', escape)?;
            // MySQL: o charset na frente do texto (`_utf8mb4'x'`, que o mysqldump escreve) é o
            // da conexão; sai, como no catálogo
            if mysql
                && let Some(Pedaco::Palavra(w)) = saida.last()
                && matches!(
                    w.to_ascii_lowercase().as_str(),
                    "_utf8mb4" | "_utf8mb3" | "_utf8" | "_latin1" | "_ascii"
                )
            {
                saida.pop();
            }
            saida.push(Pedaco::Texto(texto));
            i = fim;
        } else if ch == '"' || ch == '`' {
            let (texto, fim) = ate_fechar(&c, i, ch, ch, false)?;
            saida.push(Pedaco::Citado(texto));
            i = fim;
        } else if ch == '['
            && !(i > 0 && (c[i - 1].is_alphanumeric() || matches!(c[i - 1], '_' | ')' | ']' | '"')))
            && c.get(i + 1) != Some(&']')
        {
            // [nome] do SQL Server (depois de um tipo, de um nome entre aspas ou de ARRAY, `[`
            // é símbolo: `text[]`, `"e v"[]`; `[]` nunca é um nome)
            let (texto, fim) = ate_fechar(&c, i, '[', ']', false)?;
            saida.push(Pedaco::Citado(texto));
            i = fim;
        } else if ch == '$' && c.get(i + 1).is_some_and(|x| *x == '$' || x.is_alphabetic()) {
            // Corpo de função do Postgres ($$ ... $$): um texto só
            let fim_tag = c[i + 1..]
                .iter()
                .position(|x| *x == '$')
                .map(|p| i + 1 + p)
                .ok_or("$ sem fechar")?;
            let tag: String = c[i..=fim_tag].iter().collect();
            let corpo: String = c[fim_tag + 1..].iter().collect();
            let fim = corpo.find(&tag).ok_or("corpo $$ sem fechar")?;
            saida.push(Pedaco::Texto(corpo[..fim].to_string()));
            i = fim_tag + 1 + corpo[..fim].chars().count() + tag.chars().count();
        } else if matches!(ch, 'b' | 'B' | 'x' | 'X')
            && c.get(i + 1) == Some(&'\'')
            && !(i > 0 && (c[i - 1].is_alphanumeric() || c[i - 1] == '_'))
        {
            // b'0101' (bits) e x'ff' (hexa): um literal só, não a palavra b e um texto
            let (texto, fim) = ate_fechar(&c, i + 1, '\'', '\'', false)?;
            saida.push(Pedaco::Palavra(format!(
                "{}'{texto}'",
                ch.to_ascii_uppercase()
            )));
            i = fim;
        } else if ch.is_alphanumeric() || ch == '_' || (!ch.is_ascii() && !ch.is_whitespace()) {
            let inicio = i;
            // (o Postgres aceita sem aspas qualquer letra fora do ASCII, emoji inclusive)
            while i < c.len()
                && (c[i].is_alphanumeric()
                    || c[i] == '_'
                    || c[i] == '$'
                    || (!c[i].is_ascii() && !c[i].is_whitespace()))
            {
                i += 1;
            }
            saida.push(Pedaco::Palavra(c[inicio..i].iter().collect()));
        } else {
            saida.push(Pedaco::Simbolo(ch));
            i += 1;
        }
    }
    Ok(saida)
}

// Lê até o fechamento (aspas dobradas contam como uma)
fn ate_fechar(
    c: &[char],
    inicio: usize,
    abre: char,
    fecha: char,
    escape: bool,
) -> Result<(String, usize), String> {
    let mut i = inicio + 1;
    let mut texto = String::new();
    while i < c.len() {
        if c[i] == fecha {
            if abre == fecha && c.get(i + 1) == Some(&fecha) {
                texto.push(fecha);
                i += 2;
                continue;
            }
            return Ok((texto, i + 1));
        }
        // Barra: escape no E'...' do Postgres e no texto do MySQL (\0 é o NUL); no texto
        // comum do Postgres ela é um caractere como outro
        if c[i] == '\\' && abre == '\'' && escape && c.get(i + 1).is_some() {
            // `\%` e `\_` guardam a barra (são do LIKE)
            if matches!(c[i + 1], '%' | '_') {
                texto.push('\\');
            }
            texto.push(match c[i + 1] {
                '0' => '\0',
                'n' => '\n',
                't' => '\t',
                'r' => '\r',
                'Z' => '\u{1a}',
                'b' => '\u{8}',
                outro => outro,
            });
            i += 2;
            continue;
        }
        texto.push(c[i]);
        i += 1;
    }
    Err(format!("o SQL tem {abre} sem fechar"))
}

// Junta os parênteses em grupos
fn agrupar(entrada: &mut std::vec::IntoIter<Pedaco>) -> Result<Vec<Pedaco>, String> {
    let mut saida = Vec::new();
    while let Some(p) = entrada.next() {
        match p {
            Pedaco::Simbolo('(') => saida.push(Pedaco::Grupo(agrupar(entrada)?)),
            Pedaco::Simbolo(')') => return Ok(saida),
            outro => saida.push(outro),
        }
    }
    Ok(saida)
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    // O mysqldump: /*!NNNNN ... */ é código, o DELIMITER dos gatilhos e rotinas sai avisado
    #[test]
    fn mysqldump_com_versionado_e_delimiter() {
        let sql = "/*!40101 SET NAMES utf8mb4 */;\n\
            CREATE TABLE `p` (\n  `id` int NOT NULL,\n  `nome` varchar(80) DEFAULT NULL,\n  PRIMARY KEY (`id`),\n  UNIQUE KEY `ux` (`nome`) /*!80000 INVISIBLE */\n) ENGINE=InnoDB;\n\
            DELIMITER ;;\n\
            /*!50003 CREATE*/ /*!50017 DEFINER=`root`@`%`*/ /*!50003 TRIGGER `tg` BEFORE INSERT ON `p` FOR EACH ROW BEGIN SET NEW.id = 1; END */;;\n\
            DELIMITER ;\n\
            DELIMITER ;;\n\
            CREATE DEFINER=`root`@`%` PROCEDURE `pr`(IN x INT)\nBEGIN\n  SELECT x;\nEND ;;\n\
            DELIMITER ;\n";
        let i = importar(sql, "x").unwrap();
        let t = &i.diagrama.tabelas[0];
        assert!(
            t.indices
                .iter()
                .any(|x| x.nome == "ux" && x.unico && x.invisivel),
            "{:?}",
            t.indices
        );
        let avisos = i.diagrama.avisos.join("\n");
        assert!(
            avisos.contains("gatilhos (TRIGGER)") && avisos.contains("tg"),
            "{avisos}"
        );
        assert!(
            avisos.contains("procedimentos (PROCEDURE)") && avisos.contains("pr"),
            "{avisos}"
        );
    }

    // `/*!NNNNN */` acima da 8.4 ou começando com vírgula é ignorado (avisado); o DELIMITER
    // `;;` com um CREATE TABLE comum mantém a tabela (QA r17)
    // QA r19: comentário sem fechar e `*/` solto dizem o que é; nomes que o corte de 63 bytes
    // junta são recusados
    #[test]
    fn comentario_sem_fechar_solto_e_colisao_do_corte() {
        let e = importar("/* nunca fecha /* x */\nCREATE TABLE z4 (id int);\n", "n3")
            .err()
            .unwrap_or_default();
        assert!(e.contains("não fecha") && e.contains("linha 1"), "{e}");
        let e = importar("/* a */ */ CREATE TABLE z5 (id int);\n", "n4")
            .err()
            .unwrap_or_default();
        assert!(e.contains("*/ solto"), "{e}");
        assert!(importar("CREATE TABLE m (a int CHECK (a*/*x*/2 > 0));\n", "ok").is_ok());
        let (c1, c2) = (
            format!("{}1", "c".repeat(70)),
            format!("{}2", "c".repeat(70)),
        );
        let sql = format!(
            "CREATE TABLE a (id serial);\nCREATE TABLE {c1} (id int);\nCREATE TABLE {c2} (id int);\n"
        );
        let e = importar(&sql, "lim").err().unwrap_or_default();
        assert!(
            e.contains("ficam iguais") && e.contains(&c1) && e.contains(&c2),
            "{e}"
        );
        let sql = format!(
            "CREATE TABLE t (id serial, {} int, {} int);\n",
            "z".repeat(65),
            "z".repeat(66)
        );
        assert!(
            importar(&sql, "lim2")
                .err()
                .unwrap_or_default()
                .contains("ficam iguais")
        );
        // O mesmo nome longo usado duas vezes (tabela e a FK para ela) não é colisão
        let sql = format!(
            "CREATE TABLE {c1} (id serial PRIMARY KEY);\nCREATE TABLE f (r int REFERENCES {c1}(id));\n"
        );
        assert!(importar(&sql, "ok2").is_ok());
    }

    // QA r21: o nome com emoji sem aspas, que o Postgres aceita, importa
    #[test]
    fn nome_unicode_sem_aspas() {
        let i = importar("CREATE TABLE café☕ (id int, 🚀x int);\n", "u").expect("importa");
        assert_eq!(i.diagrama.tabelas[0].nome, "café☕");
        assert_eq!(i.diagrama.tabelas[0].colunas[1].nome, "🚀x");
    }

    // Gerador r18: COMMENT ON e DO $$ dizem que é Postgres (a barra no texto não é escape)
    #[test]
    fn comment_on_e_do_sao_postgres() {
        let sql = "DO $$ BEGIN NULL; END $$;\nCREATE TABLE c (id int);\nCOMMENT ON COLUMN c.id IS 'campo \\ 0';\n";
        let i = importar(sql, "g").expect("importa");
        assert_eq!(i.diagrama.tabelas[0].colunas[0].comentario, "campo \\ 0");
    }

    // QA r18: o comentário aninhado do Postgres importa; a recusa diz a causa certa
    #[test]
    fn comentario_aninhado_e_motivo_da_recusa() {
        let i =
            importar("/* a /* b */ c; */\nCREATE TABLE z1 (id int);\n", "t1").expect("aninhado");
        assert_eq!(i.diagrama.tabelas.len(), 1);
        assert_eq!(i.diagrama.tabelas[0].nome, "z1");
        let pg = importar(
            "CREATE TABLE a (id serial);\n/* x /* y */ CREATE TABLE b (id int); */\nCREATE TABLE c (id int);\n",
            "t2",
        )
        .expect("pg");
        let nomes: Vec<_> = pg
            .diagrama
            .tabelas
            .iter()
            .map(|t| t.nome.as_str())
            .collect();
        assert_eq!(nomes, ["a", "c"]);
        let e = importar(
            "CREATE TABLE real1 (id int);\n/*!50001 CREATE TABLE c1 (id int /*!80000 , x int */) */;\n",
            "c3",
        )
        .err()
        .unwrap_or_default();
        assert!(!e.contains("barra invertida"), "{e}");
    }

    #[test]
    fn versionado_por_versao_e_delimiter_de_tabela() {
        let v01 = "-- MySQL dump\nCREATE TABLE `t` (\n  `a` int /*!99999 , `fantasma` int */,\n  `b` int /* , `comum` int */,\n  `c` varchar(5) DEFAULT _binary'ab'\n) ENGINE=InnoDB;\n";
        let i = importar(v01, "x").unwrap();
        let nomes: Vec<&str> = i.diagrama.tabelas[0]
            .colunas
            .iter()
            .map(|c| c.nome.as_str())
            .collect();
        assert_eq!(nomes, ["a", "b", "c"]);
        assert!(
            i.diagrama.avisos.iter().any(|a| a.contains("/*!99999")),
            "{:?}",
            i.diagrama.avisos
        );
        let m05 = "-- MySQL dump\n/*!40101 SET NAMES utf8 */;\n/*!50001 DROP TABLE qa17_sentinela */;\nCREATE TABLE `t` (\n  `a` int /*!80000 , DROP TABLE qa17_sentinela */\n) ENGINE=InnoDB;\n";
        let i = importar(m05, "x").unwrap();
        let nomes: Vec<&str> = i.diagrama.tabelas[0]
            .colunas
            .iter()
            .map(|c| c.nome.as_str())
            .collect();
        assert_eq!(nomes, ["a"]);
        let m08 = "-- MySQL dump\nDELIMITER ;;\nCREATE TABLE `t` (`a` varchar(9) DEFAULT 'x;;DROP TABLE qa17_sentinela;;')\n;;\nDELIMITER ;\nCREATE TABLE `u` (`b` int COMMENT ';; DROP TABLE qa17_sentinela')\n;\n";
        let i = importar(m08, "x").unwrap();
        let t: Vec<&str> = i.diagrama.tabelas.iter().map(|t| t.nome.as_str()).collect();
        assert_eq!(t, ["t", "u"]);
        assert_eq!(
            i.diagrama.tabelas[0].colunas[0].padrao,
            "'x;;DROP TABLE qa17_sentinela;;'"
        );
    }

    // As sequências que nenhum campo usa saem numa linha só
    #[test]
    fn sequencias_soltas_numa_linha() {
        let i = importar(
            "CREATE TABLE t (id int); CREATE SEQUENCE s1; CREATE SEQUENCE s2;",
            "x",
        )
        .unwrap();
        let linhas: Vec<&String> = i
            .diagrama
            .avisos
            .iter()
            .filter(|a| a.contains("sequência"))
            .collect();
        assert_eq!(linhas.len(), 1, "{linhas:?}");
        assert!(linhas[0].contains("s1, s2"));
    }

    use super::*;

    const POSTGRES: &str = r#"
        -- comentário
        CREATE SCHEMA vendas;
        CREATE TABLE public.cliente (
            id serial PRIMARY KEY,
            email varchar(120) NOT NULL UNIQUE,
            criado_em timestamp with time zone DEFAULT now(),
            "Nome Completo" text
        );
        CREATE TABLE IF NOT EXISTS vendas.pedido (
            id bigint GENERATED BY DEFAULT AS IDENTITY,
            cliente_id integer REFERENCES cliente (id),
            total numeric(12, 2) NOT NULL DEFAULT 0,
            CONSTRAINT pedido_pk PRIMARY KEY (id)
        );
        CREATE INDEX idx ON vendas.pedido (cliente_id);
        COMMENT ON TABLE public.cliente IS 'Quem compra';
        COMMENT ON COLUMN vendas.pedido.total IS 'Em reais';
        CREATE FUNCTION f() RETURNS trigger AS $$ BEGIN; END; $$ LANGUAGE plpgsql;
    "#;

    #[test]
    fn importa_postgres() {
        let r = importar(POSTGRES, "x").unwrap();
        let d = r.diagrama;
        assert_eq!(d.tabelas.len(), 2);
        let cliente = d.tabela("public.cliente").unwrap();
        assert_eq!(cliente.comentario, "Quem compra");
        assert!(cliente.coluna("id").unwrap().pk);
        let email = cliente.coluna("email").unwrap();
        assert_eq!(email.tipo, "varchar(120)");
        assert!(!email.nulo && email.unico);
        assert_eq!(
            cliente.coluna("criado_em").unwrap().tipo,
            "timestamp with time zone"
        );
        assert_eq!(cliente.coluna("criado_em").unwrap().padrao, "now()");
        assert!(cliente.coluna("Nome Completo").is_some());
        let pedido = d.tabela("vendas.pedido").unwrap();
        assert!(pedido.coluna("id").unwrap().pk);
        assert_eq!(pedido.coluna("total").unwrap().tipo, "numeric(12, 2)");
        assert_eq!(pedido.coluna("total").unwrap().comentario, "Em reais");
        assert_eq!(d.ligacoes.len(), 1);
        assert_eq!(
            (d.ligacoes[0].de.as_str(), d.ligacoes[0].para.as_str()),
            ("vendas.pedido", "public.cliente")
        );
        assert_eq!(r.pulados, 1);
    }

    #[test]
    fn importa_mysql() {
        let sql = "CREATE TABLE `lote` (`id` int NOT NULL AUTO_INCREMENT, `nome` varchar(80) COMMENT 'O nome', PRIMARY KEY (`id`)) ENGINE=InnoDB COMMENT='Lotes';\n\
                   CREATE TABLE animal (id INT PRIMARY KEY, lote_id INT, KEY ix (lote_id), CONSTRAINT fk_l FOREIGN KEY (lote_id) REFERENCES lote(id) ON DELETE CASCADE);";
        let d = importar(sql, "m").unwrap().diagrama;
        let lote = d.tabela("lote").unwrap();
        assert_eq!(lote.comentario, "Lotes");
        assert_eq!(lote.coluna("nome").unwrap().comentario, "O nome");
        assert!(lote.coluna("id").unwrap().tipo.contains("auto_increment"));
        assert_eq!(d.ligacoes[0].nome, "fk_l");
        assert_eq!(d.ligacoes[0].para_colunas, ["id"]);
    }

    #[test]
    fn alter_table_e_sqlserver() {
        let sql = "CREATE TABLE [dbo].[A] ([Id] INT IDENTITY(1,1) NOT NULL);\nCREATE TABLE dbo.B (Id INT NOT NULL, AId INT NULL);\n\
                   ALTER TABLE ONLY dbo.A ADD CONSTRAINT PK_A PRIMARY KEY (Id);\n\
                   ALTER TABLE dbo.B ADD CONSTRAINT FK_B_A FOREIGN KEY (AId) REFERENCES dbo.A (Id);";
        let d = importar(sql, "s").unwrap().diagrama;
        assert!(d.tabela("dbo.A").unwrap().coluna("Id").unwrap().pk);
        assert_eq!(d.ligacoes[0].para, "dbo.A");
    }

    #[test]
    fn erros() {
        assert!(importar("SELECT 1;", "x").is_err());
        assert!(importar("CREATE TABLE a (b text DEFAULT 'sem fim", "x").is_err());
    }

    #[test]
    fn mysql_com_key_inline_e_auto_increment_da_tabela() {
        let sql = "CREATE TABLE `t` (`id` int NOT NULL AUTO_INCREMENT, `a` varchar(10), PRIMARY KEY (`id`), KEY `k1` (`a`)) ENGINE=InnoDB AUTO_INCREMENT=7;";
        let d = importar(sql, "x").unwrap().diagrama;
        let t = &d.tabelas[0];
        assert_eq!(t.indices.len(), 1);
        assert_eq!(
            (t.indices[0].nome.as_str(), t.indices[0].colunas.clone()),
            ("k1", vec!["a".to_string()])
        );
        let id = t.coluna("id").unwrap();
        assert_eq!(
            (id.identidade.as_str(), id.seq_atual),
            ("BY DEFAULT", Some(6))
        );
        let my = crate::modulos::banco::ddl::gerar(&d, crate::modulos::banco::ddl::Dialeto::Mysql);
        assert!(
            my.contains("AUTO_INCREMENT = 7") && my.contains("CREATE INDEX k1 ON t (a);"),
            "{my}"
        );
    }
}
