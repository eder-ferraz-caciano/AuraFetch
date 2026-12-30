//! A edição de uma tabela em texto, uma linha por campo:
//! `nome tipo [pk] [null] [unique] [default <valor>] [-> tabela.campo] [# comentário]`.
//! Serve para desenhar do zero e para ajustar o que veio do banco.

use crate::modulos::banco::modelo::{Coluna, Diagrama, Ligacao, Tabela};

// #region Texto da tabela
// Os campos da tabela no formato do editor (com as FKs reais da tabela). Tipos e defaults
// saem como estão no banco: o `aplicar` lê de volta exatamente o mesmo.
pub fn para_texto(diagrama: &Diagrama, id: &str) -> String {
    let Some(t) = diagrama.tabela(id) else {
        return String::new();
    };
    let mut linhas = Vec::new();
    for c in &t.colunas {
        let mut partes = vec![identificador(&c.nome)];
        if !c.tipo.is_empty() {
            partes.push(c.tipo.clone());
        }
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
            partes.push(format!("default {}", c.padrao));
        }
        if !c.gerada.is_empty() {
            // Sempre com um par de fora: a leitura tira só ele, e a expressão volta igual
            partes.push(format!("generated ({})", c.gerada.trim()));
            if c.gerada_virtual {
                partes.push("virtual".into());
            }
        }
        if !c.identidade.is_empty() {
            partes.push(if c.identidade == "BY DEFAULT" {
                "identity".into()
            } else {
                "identity always".into()
            });
            if let Some(n) = c.seq_inicio.filter(|&n| n != 1) {
                partes.push(format!("start {n}"));
            }
            if let Some(n) = c.seq_passo.filter(|&n| n != 1) {
                partes.push(format!("increment {n}"));
            }
            if let Some(n) = c.seq_min {
                partes.push(format!("minvalue {n}"));
            }
            if let Some(n) = c.seq_max {
                partes.push(format!("maxvalue {n}"));
            }
            if let Some(n) = c.seq_cache {
                partes.push(format!("cache {n}"));
            }
            if c.seq_ciclo {
                partes.push("cycle".into());
            }
        }
        if let Some(l) = diagrama
            .ligacoes
            .iter()
            .find(|l| l.de == id && l.de_colunas.len() == 1 && l.de_colunas[0] == c.nome)
        {
            let alvo = diagrama
                .tabela(&l.para)
                .map(|t| nome_qualificado(&t.schema, &t.nome))
                .unwrap_or_else(|| l.para.clone());
            let campo = l
                .para_colunas
                .first()
                .cloned()
                .unwrap_or_else(|| "id".into());
            partes.push(format!("-> {alvo}.{}", identificador(&campo)));
        }
        if !c.comentario.is_empty() {
            // O espaço no começo e no fim do comentário (a linha é aparada na leitura): ␠
            let meio = c.comentario.trim_matches(' ');
            let antes = c.comentario.len() - c.comentario.trim_start_matches(' ').len();
            let depois = c.comentario.len() - c.comentario.trim_end_matches(' ').len();
            partes.push(if meio.is_empty() {
                format!("# {}", "\u{2420}".repeat(c.comentario.len()))
            } else {
                format!(
                    "# {}{meio}{}",
                    "\u{2420}".repeat(antes),
                    "\u{2420}".repeat(depois)
                )
            });
        }
        // A quebra de linha dentro do default ou do comentário (o editor é uma linha por
        // campo): ␤ e ␍ no lugar, que a leitura desfaz
        linhas.push(
            partes
                .join(" ")
                .replace('\n', "\u{2424}")
                .replace('\r', "\u{240D}"),
        );
    }
    linhas.join("\n")
}

// O nome da tabela para o campo do editor (entre aspas o que não for identificador simples)
pub fn nome_para_texto(diagrama: &Diagrama, id: &str) -> String {
    diagrama
        .tabela(id)
        .map(|t| nome_qualificado(&t.schema, &t.nome))
        .unwrap_or_else(|| id.to_string())
}

// `schema.nome`, cada parte com aspas quando precisa
fn nome_qualificado(schema: &str, nome: &str) -> String {
    if schema.is_empty() {
        identificador(nome)
    } else {
        format!("{}.{}", identificador(schema), identificador(nome))
    }
}

// O identificador como se escreve no editor: simples ou entre aspas duplas
pub fn identificador(nome: &str) -> String {
    if valido(nome) && !PALAVRAS.contains(&nome.to_lowercase().as_str()) {
        nome.to_string()
    } else if nome.chars().any(char::is_control) {
        // O nome com quebra de linha ou tab (o editor é uma linha por campo): U&"..." com o
        // caractere de controle como \XXXX e a barra dobrada
        let mut dentro = String::new();
        for c in nome.chars() {
            match c {
                '"' => dentro.push_str("\"\""),
                '\\' => dentro.push_str("\\\\"),
                c if c.is_control() => dentro.push_str(&format!("\\{:04X}", c as u32)),
                c => dentro.push(c),
            }
        }
        format!("U&\"{dentro}\"")
    } else {
        format!("\"{}\"", nome.replace('"', "\"\""))
    }
}
// #endregion

// #region Aplicar
// Grava a tabela editada (nova, renomeada ou alterada) e devolve o id dela; com erro, o
// diagrama fica como estava
pub fn aplicar(
    diagrama: &mut Diagrama,
    id_antigo: Option<&str>,
    nome: &str,
    texto: &str,
) -> Result<String, String> {
    // A partição (PARTITION OF) tem os campos da mãe: sem campos e sem mudança, fica como está
    if let Some(t) = id_antigo.and_then(|id| diagrama.tabela(id))
        && !t.particao_de.is_empty()
        && texto.trim().is_empty()
        && nome_para_texto(diagrama, &t.id()) == nome
    {
        return Ok(t.id());
    }
    let mut copia = diagrama.clone();
    let id = aplicar_em(&mut copia, id_antigo, nome, texto)?;
    *diagrama = copia;
    Ok(id)
}

// A edição sobre o diagrama (a cópia do `aplicar`)
fn aplicar_em(
    diagrama: &mut Diagrama,
    id_antigo: Option<&str>,
    nome: &str,
    texto: &str,
) -> Result<String, String> {
    let nome = nome.trim();
    if nome.is_empty() {
        return Err("Dê um nome à tabela.".into());
    }
    let invalido = || {
        format!(
            "\"{nome}\" não é um nome de tabela válido (letras, números e _, ou entre aspas duplas)."
        )
    };
    let partes = separar_qualificado(nome).ok_or_else(invalido)?;
    let antiga = id_antigo.and_then(|i| diagrama.tabela(i)).cloned();
    let (schema, tabela_nome) = match partes.as_slice() {
        [s, t] => (s.clone(), t.clone()),
        [t] => (
            antiga
                .as_ref()
                .map(|t| t.schema.clone())
                .unwrap_or_default(),
            t.clone(),
        ),
        _ => return Err(invalido()),
    };
    if tabela_nome.is_empty() {
        return Err(invalido());
    }
    // O mesmo limite dos campos (o MySQL recusa acima de 64 caracteres)
    for (oque, n) in [("da tabela", &tabela_nome), ("do schema", &schema)] {
        if n.chars().count() > 64 {
            return Err(format!(
                "o nome {oque} tem {} caracteres; o limite do banco é 64.",
                n.chars().count()
            ));
        }
    }
    let mut colunas = Vec::new();
    let mut refs = Vec::new();
    let mut linhas_dos_campos = Vec::new();
    for (n, linha) in texto.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with("--") {
            continue;
        }
        let linha = &linha.replace('\u{2424}', "\n").replace('\u{240D}', "\r");
        let (mut coluna, alvo) = ler_linha(linha).map_err(|e| format!("Linha {}: {e}", n + 1))?;
        // O tipo tem que existir: conhecido, do diagrama (enum/domínio), com schema, ou o
        // mesmo que o campo já tinha (lido do banco)
        let era = antiga
            .as_ref()
            .and_then(|t| t.coluna(&coluna.nome))
            .map(|c| c.tipo.clone());
        conferir_tipo(&coluna.tipo, diagrama, era.as_deref())
            .map_err(|e| format!("Linha {} ({}): {e}", n + 1, coluna.nome))?;
        linhas_dos_campos.push(n + 1);
        if colunas.iter().any(|c: &Coluna| c.nome == coluna.nome) {
            return Err(format!(
                "Linha {}: o campo \"{}\" está repetido.",
                n + 1,
                coluna.nome
            ));
        }
        // Sem tipo: o campo que já era sem tipo (SQLite) continua assim; o novo vira text
        if coluna.tipo.is_empty()
            && !antiga
                .as_ref()
                .and_then(|t| t.colunas.iter().find(|c| c.nome == coluna.nome))
                .is_some_and(|c| c.tipo.is_empty())
        {
            coluna.tipo = "text".into();
        }
        if let Some(alvo) = alvo {
            refs.push((coluna.nome.clone(), alvo));
        }
        // A identidade que continua: guarda o último valor lido do banco (e o 1 implícito)
        if let Some(velha) = antiga
            .as_ref()
            .and_then(|t| t.coluna(&coluna.nome))
            .filter(|v| !v.identidade.is_empty() && !coluna.identidade.is_empty())
        {
            coluna.seq_atual = velha.seq_atual;
            if coluna.seq_inicio.is_none() && velha.seq_inicio == Some(1) {
                coluna.seq_inicio = velha.seq_inicio;
            }
            if coluna.seq_passo.is_none() && velha.seq_passo == Some(1) {
                coluna.seq_passo = velha.seq_passo;
            }
        }
        if let Some(velha) = antiga.as_ref().and_then(|t| t.coluna(&coluna.nome)) {
            // A sequência própria (DEFAULT nextval igual ao de antes): o início, o passo e o
            // último valor ficam, como na identidade
            if velha.identidade.is_empty()
                && !coluna.padrao.is_empty()
                && velha.padrao.trim() == coluna.padrao.trim()
            {
                (coluna.seq_inicio, coluna.seq_passo, coluna.seq_atual) =
                    (velha.seq_inicio, velha.seq_passo, velha.seq_atual);
            }
            // O ON UPDATE do MySQL não tem como ser escrito no editor: fica com o mesmo tipo
            if velha.tipo.trim().eq_ignore_ascii_case(coluna.tipo.trim()) {
                coluna.ao_atualizar = velha.ao_atualizar.clone();
                coluna.invisivel = velha.invisivel;
                coluna.srid = velha.srid.clone();
                coluna.armazenamento = velha.armazenamento.clone();
                coluna.compressao = velha.compressao.clone();
            }
            // Veio da tabela-mãe (INHERITS): continua herdado
            coluna.herdada = velha.herdada;
        }
        colunas.push(coluna);
    }
    if colunas.is_empty() {
        return Err("A tabela precisa de pelo menos um campo.".into());
    }
    // Primeiro o que nunca vale (`;`, comentário, `$$`): a mensagem é essa, e não outra regra
    for (c, n) in colunas.iter().zip(&linhas_dos_campos) {
        for (oque, texto) in [
            ("o default foi recusado", &c.padrao),
            ("a expressão calculada foi recusada", &c.gerada),
        ] {
            if !texto.trim().is_empty() {
                super::seguro::pedacos_validos(texto)
                    .map_err(|e| format!("Linha {n} ({}): {oque}: {e}.", c.nome))?;
            }
        }
    }
    conferir_combinacoes(&colunas)?;
    // Depois das combinações: um default que lê outro campo tem a mensagem dele, não "não é número"
    let nomes: Vec<String> = colunas.iter().map(|c| c.nome.clone()).collect();
    let sequencias = sequencias_conhecidas(diagrama);
    for (c, n) in colunas.iter().zip(&linhas_dos_campos) {
        conferir_padrao(&c.tipo, &c.padrao).map_err(|e| format!("Linha {n} ({}): {e}", c.nome))?;
        // O mesmo leitor do DDL: um tipo, uma expressão, nada de ; comentário ou subconsulta
        let velha = antiga.as_ref().and_then(|t| t.coluna(&c.nome));
        conferir_seguro(c, velha, &nomes, &sequencias)
            .map_err(|e| format!("Linha {n} ({}): {e}", c.nome))?;
    }
    let nova = Tabela {
        schema,
        nome: tabela_nome,
        colunas,
        ..Default::default()
    };
    let id_novo = nova.id();
    // A mesma tabela no banco: sem schema é a do public (no Postgres), e o nome sem aspas não
    // diferencia maiúsculas; senão o DDL sai com dois CREATE TABLE
    let schema_de = |s: &str| {
        if s.is_empty() {
            "public".to_string()
        } else {
            s.to_lowercase()
        }
    };
    let repetida = diagrama.tabelas.iter().find(|t| {
        Some(t.id().as_str()) != id_antigo
            && schema_de(&t.schema) == schema_de(&nova.schema)
            && t.nome.eq_ignore_ascii_case(&nova.nome)
    });
    if let Some(t) = repetida {
        return Err(format!("Já existe a tabela {}.", t.id()));
    }

    // Mantém posição, visão e o lugar na lista; renomeia as ligações que apontavam para ela
    let nova = match &antiga {
        Some(t) => {
            // CHECK e índices continuam (o índice some se perdeu algum campo dele)
            let existe = |c: &String| nova.colunas.iter().any(|k| &k.nome == c);
            let indices = t
                .indices
                .iter()
                .filter(|i| i.colunas.iter().all(existe))
                .cloned()
                .collect();
            Tabela {
                x: t.x,
                y: t.y,
                oculta: t.oculta,
                compacta: t.compacta,
                comentario: t.comentario.clone(),
                view: t.view,
                regras: t.regras.clone(),
                indices,
                unlogged: t.unlogged,
                particao: t.particao.clone(),
                particao_de: t.particao_de.clone(),
                limites: t.limites.clone(),
                exclusoes: t.exclusoes.clone(),
                // ENGINE e charset do MySQL não são escritos no editor: ficam
                motor: t.motor.clone(),
                charset: t.charset.clone(),
                collation: t.collation.clone(),
                // Segurança por linha, herança e privilégios não são escritos no editor: ficam
                // (o privilégio de um campo que saiu vai junto)
                rls: t.rls,
                rls_forcada: t.rls_forcada,
                // O nome e o comentário da PK ficam enquanto houver PK
                pk_nome: if nova.colunas.iter().any(|c| c.pk) {
                    t.pk_nome.clone()
                } else {
                    String::new()
                },
                pk_comentario: if nova.colunas.iter().any(|c| c.pk) {
                    t.pk_comentario.clone()
                } else {
                    String::new()
                },
                politicas: t.politicas.clone(),
                herda: t.herda.clone(),
                privilegios: t
                    .privilegios
                    .iter()
                    .filter(|p| p.coluna.is_empty() || existe(&p.coluna))
                    .cloned()
                    .collect(),
                ..nova
            }
        }
        None => {
            let l = crate::modulos::banco::layout::limites(diagrama);
            let x = if diagrama.tabelas.is_empty() {
                40.0
            } else {
                l.x + l.largura + 80.0
            };
            Tabela { x, y: 40.0, ..nova }
        }
    };
    let saidas_antigas: Vec<Ligacao> = id_antigo
        .map(|a| {
            diagrama
                .ligacoes
                .iter()
                .filter(|l| l.de == a)
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    match id_antigo.and_then(|a| diagrama.tabelas.iter().position(|t| t.id() == a)) {
        Some(i) => diagrama.tabelas[i] = nova,
        None => diagrama.tabelas.push(nova),
    }
    if let Some(antigo) = id_antigo {
        for l in diagrama.ligacoes.iter_mut().filter(|l| l.para == antigo) {
            l.para = id_novo.clone();
        }
    }

    // As FKs que saem dela: as do texto (com o nome que já tinham) e as compostas que continuam valendo
    let tabela = diagrama.tabela(&id_novo).cloned().unwrap_or_default();
    let mut saidas = Vec::new();
    let mut texto_usado = vec![false; refs.len()];
    let alvos: Vec<(String, String)> = refs
        .iter()
        .map(|(_, alvo)| resolver_alvo(diagrama, alvo, &id_novo))
        .collect::<Result<_, _>>()?;
    // A FK só vale para um campo que é PK (sozinho) ou único, e com tipo compatível
    for ((campo, _), (alvo_t, alvo_c)) in refs.iter().zip(&alvos) {
        let Some(t) = diagrama.tabela(alvo_t) else {
            continue;
        };
        let Some(destino) = t.coluna(alvo_c) else {
            continue;
        };
        let pks: Vec<&str> = t
            .colunas
            .iter()
            .filter(|c| c.pk)
            .map(|c| c.nome.as_str())
            .collect();
        let unico = destino.unico
            || pks == [alvo_c.as_str()]
            || t.indices.iter().any(|i| {
                i.unico
                    && i.colunas == [alvo_c.clone()]
                    && (i.restricao
                        || i.definicao.is_empty()
                        || super::seguro::indice_simples(&i.definicao))
            });
        if !unico {
            return Err(format!(
                "{campo} -> {}.{alvo_c}: o campo de destino não é chave primária nem único, e o banco recusa a FK.",
                t.nome
            ));
        }
        if let Some(origem) = tabela.coluna(campo)
            && !tipos_compativeis(&origem.tipo, &destino.tipo, diagrama)
        {
            return Err(format!(
                "{campo} ({}) -> {}.{alvo_c} ({}): os tipos não combinam, e o banco recusa a FK.",
                origem.tipo, t.nome, destino.tipo
            ));
        }
    }
    for antiga in &saidas_antigas {
        let para = if Some(antiga.para.as_str()) == id_antigo {
            id_novo.clone()
        } else {
            antiga.para.clone()
        };
        if antiga.de_colunas.len() > 1 {
            if antiga
                .de_colunas
                .iter()
                .all(|c| tabela.colunas.iter().any(|k| &k.nome == c))
            {
                saidas.push(Ligacao {
                    de: id_novo.clone(),
                    para,
                    ..antiga.clone()
                });
            }
            continue;
        }
        let achada = refs.iter().zip(&alvos).position(|((campo, _), (t, c))| {
            antiga.de_colunas.first() == Some(campo)
                && *t == para
                && antiga.para_colunas.first() == Some(c)
        });
        if let Some(i) = achada.filter(|i| !texto_usado[*i]) {
            texto_usado[i] = true;
            saidas.push(Ligacao {
                de: id_novo.clone(),
                para,
                ..antiga.clone()
            });
        }
    }
    for (i, ((campo, _), (tabela_alvo, campo_alvo))) in refs.into_iter().zip(alvos).enumerate() {
        if texto_usado[i] {
            continue;
        }
        saidas.push(Ligacao {
            nome: format!("fk_{}_{}", tabela.nome, campo),
            de: id_novo.clone(),
            de_colunas: vec![campo],
            para: tabela_alvo,
            para_colunas: vec![campo_alvo],
            inferida: false,
            ..Default::default()
        });
    }
    let primeira = id_antigo
        .and_then(|a| diagrama.ligacoes.iter().position(|l| l.de == a))
        .unwrap_or(diagrama.ligacoes.len());
    if let Some(antigo) = id_antigo {
        diagrama.ligacoes.retain(|l| l.de != antigo);
    }
    let primeira = primeira.min(diagrama.ligacoes.len());
    diagrama.ligacoes.splice(primeira..primeira, saidas);
    Ok(id_novo)
}

// As palavras do editor (um campo com um desses nomes vai entre aspas)
const PALAVRAS: [&str; 7] = [
    "pk",
    "null",
    "unique",
    "default",
    "->",
    "generated",
    "identity",
];

// Uma linha: o campo e, se houver, o alvo da FK (`tabela.campo`)
fn ler_linha(linha: &str) -> Result<(Coluna, Option<String>), String> {
    let (partes, comentario) = pedacos(linha)?;
    let mut partes = partes.into_iter().peekable();
    let bruto = partes.next().ok_or("falta o nome do campo")?;
    let nome = ler_identificador(&bruto).ok_or_else(|| format!("\"{bruto}\" não é um nome de campo válido: use letras (com acento), números e _, sem começar com número; para espaço ou símbolos, ponha entre aspas duplas."))?;
    // O MySQL recusa acima de 64 caracteres (no PostgreSQL, o que passa de 63 bytes é
    // encurtado no DDL, com aviso)
    if nome.chars().count() > 64 {
        return Err(format!(
            "o nome do campo tem {} caracteres; o limite do banco é 64.",
            nome.chars().count()
        ));
    }
    let eh_palavra = |p: &String| {
        PALAVRAS.contains(&p.to_lowercase().as_str())
            || p.starts_with("->")
            || p.to_lowercase().starts_with("generated(")
    };
    // O tipo vai até a primeira palavra do editor (aceita `timestamp with time zone`)
    let mut tipo = Vec::new();
    while let Some(p) = partes.next_if(|p| !eh_palavra(p)) {
        tipo.push(p);
    }
    validar_tipo(&nome, &tipo)?;
    let mut coluna = Coluna {
        nome,
        tipo: tipo.join(" "),
        nulo: false,
        comentario,
        ..Default::default()
    };
    let mut alvo = None;
    while let Some(p) = partes.next() {
        match p.to_lowercase().as_str() {
            "pk" => coluna.pk = true,
            "null" => coluna.nulo = true,
            "unique" => coluna.unico = true,
            "default" => {
                let mut valor = vec![partes.next().ok_or("default sem valor")?];
                while let Some(p) = partes.next_if(|p| !eh_palavra(p)) {
                    valor.push(p);
                }
                coluna.padrao = valor.join(" ");
            }
            "generated" => {
                let expr = partes
                    .next()
                    .filter(|e| e.starts_with('(') && e.ends_with(')'))
                    .ok_or(
                        "generated pede a expressão entre parênteses: generated (preco * qtd)",
                    )?;
                coluna.gerada = expr[1..expr.len() - 1].trim().to_string();
                if coluna.gerada.is_empty() {
                    return Err("generated () está vazio: escreva a expressão, como generated (preco * qtd).".into());
                }
                coluna.gerada_virtual = partes
                    .next_if(|w| w.eq_ignore_ascii_case("virtual"))
                    .is_some();
                let _ = partes.next_if(|w| w.eq_ignore_ascii_case("stored"));
            }
            _ if p.to_lowercase().starts_with("generated(") && p.ends_with(')') => {
                coluna.gerada = p[10..p.len() - 1].trim().to_string()
            }
            "identity" => {
                coluna.identidade = if partes
                    .next_if(|w| w.eq_ignore_ascii_case("always"))
                    .is_some()
                {
                    "ALWAYS".into()
                } else {
                    "BY DEFAULT".into()
                };
                // start N / increment N / minvalue N / maxvalue N / cache N / cycle, em
                // qualquer ordem
                while let Some(opcao) = partes.next_if(|w| {
                    [
                        "start",
                        "increment",
                        "minvalue",
                        "maxvalue",
                        "cache",
                        "cycle",
                    ]
                    .iter()
                    .any(|o| w.eq_ignore_ascii_case(o))
                }) {
                    if opcao.eq_ignore_ascii_case("cycle") {
                        coluna.seq_ciclo = true;
                        continue;
                    }
                    let valor = partes
                        .next()
                        .and_then(|v| v.parse::<i64>().ok())
                        .ok_or_else(|| {
                            format!(
                                "{opcao} pede um número inteiro: identity start 100 increment 1"
                            )
                        })?;
                    if opcao.eq_ignore_ascii_case("start") {
                        coluna.seq_inicio = Some(valor);
                    } else if opcao.eq_ignore_ascii_case("minvalue") {
                        coluna.seq_min = Some(valor);
                    } else if opcao.eq_ignore_ascii_case("maxvalue") {
                        coluna.seq_max = Some(valor);
                    } else if opcao.eq_ignore_ascii_case("cache") {
                        if valor < 1 {
                            return Err("cache pede um número de 1 para cima.".into());
                        }
                        coluna.seq_cache = (valor != 1).then_some(valor);
                    } else if valor == 0 {
                        return Err("increment 0 não anda: use 1 (ou -1 para descer).".into());
                    } else {
                        coluna.seq_passo = Some(valor);
                    }
                }
            }
            "->" => alvo = Some(partes.next().ok_or("-> sem a tabela de destino")?),
            _ if p.starts_with("->") => alvo = Some(p[2..].to_string()),
            _ => {
                return Err(format!(
                    "não entendi \"{p}\" (use pk, null, unique, default, generated (expr), identity ou ->)"
                ));
            }
        }
    }
    if coluna.pk {
        coluna.nulo = false;
    }
    Ok((coluna, alvo))
}

/// As palavras que continuam um tipo (`character varying`, `timestamp with time zone`,
/// `int unsigned`, `interval day to second`).
const CONTINUA_TIPO: [&str; 17] = [
    "varying",
    "precision",
    "with",
    "without",
    "time",
    "zone",
    "unsigned",
    "signed",
    "zerofill",
    "auto_increment",
    "to",
    "year",
    "month",
    "day",
    "hour",
    "minute",
    "second",
];

// O tipo: uma palavra (com parênteses, colchetes e schema) e, depois, só as palavras que
// continuam um tipo. `nome com espaço int` cai aqui: o nome com espaço precisa de aspas
fn validar_tipo(nome: &str, tipo: &[String]) -> Result<(), String> {
    let Some(primeiro) = tipo.first() else {
        return Ok(());
    };
    let base = |t: &str| t.split(['(', '[']).next().unwrap_or("").to_string();
    let palavra_ok = |t: &str| {
        let b = base(t);
        !b.is_empty()
            && (b.starts_with('"')
                || b.split('.')
                    .all(|p| !p.is_empty() && (valido(p) || p.starts_with('"'))))
    };
    // `COLLATE nome` no fim do tipo também vale (como o catálogo lê)
    let mut resto: Vec<&String> = tipo[1..].iter().collect();
    if let Some(i) = resto.iter().position(|t| t.eq_ignore_ascii_case("collate"))
        && i + 2 == resto.len()
        && (valido(resto[i + 1])
            || (resto[i + 1].starts_with('"')
                && resto[i + 1].ends_with('"')
                && resto[i + 1].len() > 2))
    {
        resto.truncate(i);
    }
    let sobra = resto
        .into_iter()
        .find(|t| !CONTINUA_TIPO.contains(&base(t).to_lowercase().as_str()));
    if !palavra_ok(primeiro) || sobra.is_some() {
        let tudo = tipo.join(" ");
        if tudo.contains(';') {
            return Err(
                "o ; não vale numa linha de campo (um campo por linha: nome tipo ...).".into(),
            );
        }
        // A sugestão de aspas só quando faz sentido: palavras simples e um tipo conhecido no fim
        let ultimo = &tipo[tipo.len() - 1];
        let faz_sentido = tipo.len() > 1
            && tipo[..tipo.len() - 1].iter().all(|p| valido(p))
            && tipo_conhecido(&base(ultimo).to_lowercase());
        let sugestao = if faz_sentido {
            format!(
                " Se o nome tem espaço, use aspas: \"{nome} {}\" {ultimo}.",
                tipo[..tipo.len() - 1].join(" ")
            )
        } else {
            String::new()
        };
        return Err(format!("\"{tudo}\" não é um tipo válido.{sugestao}"));
    }
    Ok(())
}

// As combinações que nenhum banco aceita: identity só em inteiro, default junto de generated
// ou identity, default que usa outro campo
fn conferir_combinacoes(colunas: &[Coluna]) -> Result<(), String> {
    let nomes: Vec<String> = colunas.iter().map(|c| c.nome.to_lowercase()).collect();
    for c in colunas {
        // O `unsigned` do MySQL e os inteiros de lá (tinyint, mediumint) também valem
        let base = c.tipo.trim().to_lowercase().replace(" unsigned", "");
        if !c.identidade.is_empty()
            && ![
                "smallint",
                "int",
                "integer",
                "bigint",
                "int2",
                "int4",
                "int8",
                "tinyint",
                "mediumint",
            ]
            .contains(&base.as_str())
        {
            return Err(format!(
                "{}: identity só vale em smallint, integer ou bigint (o tipo é {}).",
                c.nome, c.tipo
            ));
        }
        if !c.identidade.is_empty() && !c.gerada.is_empty() {
            return Err(format!(
                "{}: um campo não pode ser identity e generated ao mesmo tempo.",
                c.nome
            ));
        }
        if !c.padrao.trim().is_empty() && !c.gerada.is_empty() {
            return Err(format!(
                "{}: campo generated não tem default (o valor vem da expressão).",
                c.nome
            ));
        }
        if !c.padrao.trim().is_empty() && !c.identidade.is_empty() {
            return Err(format!(
                "{}: campo identity não tem default (o valor vem da sequência).",
                c.nome
            ));
        }
        if let Some(outro) = palavras_fora_de_aspas(&c.padrao)
            .into_iter()
            .find(|p| nomes.contains(&p.to_lowercase()))
        {
            return Err(format!(
                "{}: o default usa o campo {outro}, e o default não pode ler outros campos (para isso, use generated (expr)).",
                c.nome
            ));
        }
    }
    Ok(())
}

// As palavras soltas (fora de aspas simples, sem as que chamam função) de uma expressão
fn palavras_fora_de_aspas(expr: &str) -> Vec<String> {
    let mut saida = Vec::new();
    let mut atual = String::new();
    let mut aspas = false;
    // Dentro de aspas duplas: um nome (o do tipo no cast, `::"esp aço"."humor"`); o campo
    // citado assim o leitor do default recusa adiante
    let mut duplas = false;
    let chars: Vec<char> = expr.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if c == '\'' && !duplas {
            aspas = !aspas;
            atual.clear();
            continue;
        }
        if c == '"' && !aspas {
            duplas = !duplas;
            atual.clear();
            continue;
        }
        if aspas || duplas {
            continue;
        }
        if c.is_alphanumeric() || c == '_' {
            atual.push(c);
            let fim = chars
                .get(i + 1)
                .is_none_or(|n| !(n.is_alphanumeric() || *n == '_'));
            if fim {
                let funcao = chars[i + 1..].iter().find(|x| !x.is_whitespace()) == Some(&'(');
                let n = atual.chars().count();
                let depois_de_ponto = i + 1 > n && chars[i - n] == '.';
                let depois_de_cast = depois_de_ponto
                    || i + 1 >= n + 2
                        && chars[i + 1 - n - 2..i + 1 - n].iter().collect::<String>() == "::";
                if !funcao
                    && !depois_de_cast
                    && !atual.chars().next().is_some_and(|x| x.is_ascii_digit())
                {
                    saida.push(std::mem::take(&mut atual));
                }
                atual.clear();
            }
        } else {
            atual.clear();
        }
    }
    saida
}

// O default combina com o tipo: número para os numéricos, verdadeiro/falso para o boolean
// (expressões, funções e casts passam: quem confere é o banco)
// O tipo, o default e a calculada lidos como o DDL vai ler (vale o que passa num dos dois
// bancos); o nextval só de uma sequência que o diagrama conhece
fn conferir_seguro(
    c: &Coluna,
    velha: Option<&Coluna>,
    nomes: &[String],
    sequencias: &std::collections::BTreeSet<String>,
) -> Result<(), String> {
    use super::ddl::Dialeto::{Mysql, Postgres};
    use super::seguro::{self, Uso};
    let tipo = c.tipo.trim();
    if !tipo.is_empty() && velha.is_none_or(|v| v.tipo.trim() != tipo) {
        seguro::tipo(tipo, Postgres).or_else(|e| seguro::tipo(tipo, Mysql).map_err(|_| e))?;
    }
    let padrao = c.padrao.trim();
    if !padrao.is_empty() && velha.is_none_or(|v| v.padrao.trim() != padrao) {
        seguro::expressao(padrao, Postgres, Uso::Padrao)
            .or_else(|e| seguro::expressao(padrao, Mysql, Uso::Padrao).map_err(|_| e))
            .map_err(|e| format!("o default foi recusado: {e}."))?;
        if let Some(seq) = nextval_de(padrao) {
            if !sequencias.contains(&seq) {
                return Err(format!(
                    "a sequência {seq} não existe no diagrama: use serial ou identity para numerar sozinho."
                ));
            }
        }
    }
    let gerada = c.gerada.trim();
    if !gerada.is_empty() && velha.is_none_or(|v| v.gerada.trim() != gerada) {
        seguro::expressao(gerada, Postgres, Uso::Campos(nomes))
            .or_else(|e| seguro::expressao(gerada, Mysql, Uso::Campos(nomes)).map_err(|_| e))
            .map_err(|e| format!("a expressão calculada foi recusada: {e}."))?;
        // Sem campo nenhum, o Postgres nem sabe a collation de lower(chr(39)): é um DEFAULT
        let fora_de_aspas: String = gerada.split('\'').step_by(2).collect::<Vec<_>>().join(" ");
        let palavras: Vec<String> = fora_de_aspas
            .split(|ch: char| !(ch.is_alphanumeric() || ch == '_' || ch == '"'))
            .map(|p| p.trim_matches('"').to_lowercase())
            .collect();
        if !nomes.iter().any(|n| palavras.contains(&n.to_lowercase())) {
            return Err("a expressão calculada não usa nenhum campo da tabela (para um valor fixo, use default).".into());
        }
    }
    Ok(())
}

// O nome da sequência de um `nextval('x'::regclass)` (sem o schema public), em minúsculas
fn nextval_de(padrao: &str) -> Option<String> {
    let minusculo = padrao.to_lowercase();
    let resto = &minusculo[minusculo.find("nextval(")? + 8..];
    let resto = resto.trim_start().strip_prefix('\'')?;
    let nome = &resto[..resto.find('\'')?];
    Some(
        nome.trim_matches('"')
            .trim_start_matches("public.")
            .to_string(),
    )
}

/// As sequências que o diagrama conhece: as dos `nextval` já lidos e as dos serial/identity
/// (`tabela_campo_seq`), com e sem schema.
pub fn sequencias_conhecidas(diagrama: &Diagrama) -> std::collections::BTreeSet<String> {
    let mut s = std::collections::BTreeSet::new();
    for t in &diagrama.tabelas {
        for c in &t.colunas {
            if let Some(seq) = nextval_de(&c.padrao) {
                s.insert(seq);
            }
            if c.tipo.to_lowercase().contains("serial") || !c.identidade.is_empty() {
                let nome = format!("{}_{}_seq", t.nome, c.nome).to_lowercase();
                if !t.schema.is_empty() && t.schema != "public" {
                    s.insert(format!("{}.{nome}", t.schema.to_lowercase()));
                }
                s.insert(nome);
            }
        }
    }
    s
}

fn conferir_padrao(tipo: &str, padrao: &str) -> Result<(), String> {
    let padrao = padrao.trim();
    if padrao.is_empty() || padrao.eq_ignore_ascii_case("null") || padrao.contains(['(', ':']) {
        return Ok(());
    }
    let t = tipo.trim().to_lowercase();
    if t.ends_with(']') {
        return Ok(());
    }
    let base = t.split('(').next().unwrap_or("").trim();
    let literal = padrao
        .strip_prefix('\'')
        .and_then(|p| p.strip_suffix('\''))
        .unwrap_or(padrao);
    let numerico = [
        "smallint",
        "integer",
        "int",
        "bigint",
        "int2",
        "int4",
        "int8",
        "tinyint",
        "mediumint",
        "numeric",
        "decimal",
        "real",
        "float",
        "float4",
        "float8",
        "double",
        "double precision",
        "money",
    ]
    .contains(&base)
        || base.contains("serial");
    if numerico
        && literal.trim().parse::<f64>().is_err()
        && !["nan", "infinity", "-infinity"].contains(&literal.trim().to_lowercase().as_str())
    {
        return Err(format!(
            "o default {padrao} não é um número, e o campo é {tipo}."
        ));
    }
    // Inteiro fora da faixa do tipo: o banco recusaria o DEFAULT
    let faixa: Option<(i128, i128)> = match base {
        "smallint" | "int2" | "smallserial" | "serial2" => {
            Some((i16::MIN as i128, i16::MAX as i128))
        }
        "integer" | "int" | "int4" | "serial" | "serial4" | "mediumint" => {
            Some((i32::MIN as i128, i32::MAX as i128))
        }
        "bigint" | "int8" | "bigserial" | "serial8" => Some((i64::MIN as i128, i64::MAX as i128)),
        _ => None,
    };
    if let Some((min, max)) = faixa {
        let n = literal.trim();
        if n.trim_start_matches('-')
            .chars()
            .all(|c| c.is_ascii_digit())
            && !n.is_empty()
            && n.parse::<i128>().map_or(true, |v| v < min || v > max)
        {
            return Err(format!(
                "o default {padrao} não cabe num {tipo} (vai de {min} a {max})."
            ));
        }
    }
    // Número sem aspas num boolean: o Postgres recusa (`'1'` entre aspas vale)
    if matches!(base, "boolean" | "bool")
        && !padrao.starts_with('\'')
        && padrao.parse::<f64>().is_ok()
    {
        return Err(format!(
            "o default {padrao} é um número sem aspas, que um boolean não aceita (use true ou false)."
        ));
    }
    if matches!(base, "boolean" | "bool")
        && ![
            "true", "false", "t", "f", "yes", "no", "on", "off", "1", "0", "y", "n",
        ]
        .contains(&literal.trim().to_lowercase().as_str())
    {
        return Err(format!(
            "o default {padrao} não é verdadeiro/falso (use true ou false), e o campo é boolean."
        ));
    }
    let args: Vec<u64> = t
        .find('(')
        .and_then(|i| t[i + 1..].split(')').next())
        .map(|a| a.split(',').filter_map(|n| n.trim().parse().ok()).collect())
        .unwrap_or_default();
    // Texto maior que o varchar(n)/char(n): o banco recusaria (value too long)
    if matches!(
        base,
        "varchar" | "character varying" | "char" | "character" | "nvarchar" | "nchar"
    ) && padrao.starts_with('\'')
        && let Some(&n) = args.first()
        && literal.replace("''", "'").chars().count() as u64 > n
    {
        return Err(format!(
            "o default {padrao} não cabe num {tipo} (mais de {n} caracteres)."
        ));
    }
    // numeric(p,s): a parte inteira tem no máximo p - s dígitos
    if matches!(base, "numeric" | "decimal")
        && let Some(&p) = args.first()
        && let Ok(v) = literal.trim().parse::<f64>()
    {
        let s = args.get(1).copied().unwrap_or(0);
        let inteiros = format!("{:.0}", v.abs().trunc())
            .trim_start_matches('0')
            .len() as u64;
        if inteiros > p.saturating_sub(s) {
            return Err(format!(
                "o default {padrao} não cabe num {tipo} (no máximo {} dígito(s) antes da vírgula).",
                p.saturating_sub(s)
            ));
        }
    }
    // Data, hora e data-hora: o texto tem de ser uma data (AAAA-MM-DD...) ou uma das palavras
    // que o Postgres aceita
    let de_tempo = matches!(base, "date" | "datetime" | "time" | "year")
        || base.starts_with("timestamp")
        || base.starts_with("time ");
    if de_tempo && padrao.starts_with('\'') {
        let l = literal.trim().to_lowercase();
        let palavra = [
            "now",
            "today",
            "tomorrow",
            "yesterday",
            "epoch",
            "infinity",
            "-infinity",
            "allballs",
        ]
        .contains(&l.as_str());
        let comeca_com_numero = l.chars().next().is_some_and(|c| c.is_ascii_digit());
        let so_permitidos = l
            .chars()
            .all(|c| c.is_ascii_digit() || " -:./+tz".contains(c));
        if !palavra && !(comeca_com_numero && so_permitidos) {
            return Err(format!(
                "o default {padrao} não é uma data/hora válida (use AAAA-MM-DD, HH:MM:SS ou now)."
            ));
        }
    }
    Ok(())
}

/// Os tipos que o editor reconhece (PostgreSQL, MySQL, SQL Server e SQLite), em minúsculas.
const TIPOS: &[&str] = &[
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
    "serial2",
    "serial4",
    "serial8",
    "smallserial",
    "bigserial",
    "numeric",
    "decimal",
    "real",
    "float",
    "float4",
    "float8",
    "double",
    "double precision",
    "money",
    "smallmoney",
    "bit",
    "bit varying",
    "varbit",
    "boolean",
    "bool",
    "char",
    "character",
    "nchar",
    "varchar",
    "character varying",
    "nvarchar",
    "text",
    "tinytext",
    "mediumtext",
    "longtext",
    "ntext",
    "citext",
    "name",
    "bytea",
    "blob",
    "tinyblob",
    "mediumblob",
    "longblob",
    "binary",
    "varbinary",
    "image",
    "date",
    "time",
    "timetz",
    "timestamp",
    "timestamptz",
    "datetime",
    "datetime2",
    "smalldatetime",
    "datetimeoffset",
    "year",
    "interval",
    "uuid",
    "uniqueidentifier",
    "json",
    "jsonb",
    "xml",
    "inet",
    "cidr",
    "macaddr",
    "macaddr8",
    "point",
    "line",
    "lseg",
    "box",
    "path",
    "polygon",
    "circle",
    "tsvector",
    "tsquery",
    "oid",
    "regclass",
    "int4range",
    "int8range",
    "numrange",
    "tsrange",
    "tstzrange",
    "daterange",
    "geometry",
    "geography",
    "hstore",
    "ltree",
    "enum",
    "set",
    "sql_variant",
    "rowversion",
    "hierarchyid",
    "number",
];

// Se dois tipos podem ser ligados por FK (a mesma família: inteiros, textos, numéricos, datas;
// o tipo do usuário só com ele mesmo)
fn tipos_compativeis(a: &str, b: &str, diagrama: &Diagrama) -> bool {
    let familia = |t: &str| -> String {
        let (t, _) = super::seguro::separar_collate(t);
        let t = t.trim().to_lowercase();
        let t = t
            .trim_end_matches(" auto_increment")
            .replace(" unsigned", "")
            .replace(" zerofill", "");
        let raiz = t.split('(').next().unwrap_or("").trim().to_string();
        if t.ends_with(']') {
            return format!("array {raiz}");
        }
        match raiz.as_str() {
            "smallint" | "integer" | "int" | "bigint" | "int2" | "int4" | "int8" | "serial"
            | "bigserial" | "smallserial" | "serial4" | "serial8" | "serial2" | "tinyint"
            | "mediumint" => "inteiro".into(),
            "text" | "varchar" | "character varying" | "char" | "character" | "bpchar"
            | "citext" | "nvarchar" | "nchar" | "tinytext" | "mediumtext" | "longtext"
            | "string" => "texto".into(),
            "numeric" | "decimal" | "real" | "double precision" | "float" | "double" | "float4"
            | "float8" | "money" => "numero".into(),
            "date" => "data".into(),
            r if r.starts_with("timestamp") || r == "datetime" => "datahora".into(),
            r => {
                let nome = r
                    .rsplit('.')
                    .next()
                    .unwrap_or(r)
                    .trim_matches('"')
                    .to_string();
                if diagrama
                    .tipos
                    .iter()
                    .any(|u| u.nome.eq_ignore_ascii_case(&nome))
                {
                    format!("usuario {nome}")
                } else {
                    r.to_string()
                }
            }
        }
    };
    familia(a) == familia(b)
}

// O tipo (sem tamanho, colchetes nem as palavras de continuação) é conhecido
fn tipo_conhecido(base: &str) -> bool {
    TIPOS.contains(&base.trim())
}

// O tipo aceita COLLATE: os de texto (e o array deles), e o domínio do diagrama sobre um deles
fn tem_collation(tipo: &str, diagrama: &Diagrama) -> bool {
    let t = tipo.trim().trim_end_matches("[]").trim().to_lowercase();
    let cabeca = t.split('(').next().unwrap_or("").trim().to_string();
    const TEXTO: &[&str] = &[
        "text",
        "varchar",
        "character varying",
        "char",
        "character",
        "bpchar",
        "citext",
        "name",
        "tinytext",
        "mediumtext",
        "longtext",
        "nvarchar",
        "nchar",
        "national character varying",
        "enum",
        "set",
    ];
    if TEXTO.contains(&cabeca.as_str()) {
        return true;
    }
    let curto = cabeca.trim_matches('"');
    let curto = curto.rsplit('.').next().unwrap_or(curto);
    diagrama
        .tipos
        .iter()
        .find(|u| u.nome.eq_ignore_ascii_case(curto))
        .is_some_and(|u| u.tipo == "dominio" && tem_collation(&u.base, diagrama))
}

// Confere o tipo do campo: nome conhecido (ou do diagrama, ou com schema, ou o mesmo de
// antes) e tamanhos que fazem sentido (`varchar(0)`, `varchar(-1)`, `numeric(2,5)` não)
fn conferir_tipo(tipo: &str, diagrama: &Diagrama, era: Option<&str>) -> Result<(), String> {
    let tipo = tipo.trim();
    if tipo.is_empty() || era.is_some_and(|e| e.trim().eq_ignore_ascii_case(tipo)) {
        return Ok(());
    }
    // `varchar(20) COLLATE "C"`: o COLLATE fica; o tipo é conferido sem ele
    let (sem_collate, collate) = super::seguro::separar_collate(tipo);
    if let Some(c) = collate {
        let nome = c.trim_matches('"');
        if nome.is_empty()
            || !nome
                .chars()
                .all(|k| k.is_ascii_alphanumeric() || "_-.@".contains(k))
        {
            return Err(format!(
                "o COLLATE {c} não é um nome de collation (letras, números, _ - . @)."
            ));
        }
        if !tem_collation(&sem_collate, diagrama) {
            return Err(format!(
                "o COLLATE só vale em tipo de texto (text, varchar, char...); {} não tem collation.",
                sem_collate.trim()
            ));
        }
        return conferir_tipo(&sem_collate, diagrama, None);
    }
    let minusculo = tipo.to_lowercase();
    let sem_array = minusculo.trim_end_matches("[]").trim();
    let (cabeca, args) = match sem_array.find('(') {
        Some(i) => {
            let fim = sem_array[i..]
                .find(')')
                .map(|f| i + f)
                .unwrap_or(sem_array.len());
            (
                format!(
                    "{} {}",
                    sem_array[..i].trim(),
                    sem_array.get(fim + 1..).unwrap_or("").trim()
                )
                .trim()
                .to_string(),
                Some(sem_array[i + 1..fim].to_string()),
            )
        }
        None => (sem_array.to_string(), None),
    };
    // `varchar(10)(5)`: um par de parênteses só
    if sem_array
        .find(')')
        .is_some_and(|f| sem_array[f + 1..].contains('('))
    {
        return Err(format!(
            "\"{tipo}\" tem parênteses a mais: o tamanho vai num par só, como varchar(10) ou numeric(10,2)."
        ));
    }
    // As palavras de continuação depois dos parênteses (`timestamp(3) with time zone`)
    let base: String = cabeca
        .split_whitespace()
        .filter(|p| {
            ![
                "unsigned",
                "signed",
                "zerofill",
                "with",
                "without",
                "time",
                "zone",
                "auto_increment",
            ]
            .contains(p)
                || cabeca.starts_with(p)
        })
        .collect::<Vec<_>>()
        .join(" ");
    let base = if base.starts_with("time") {
        base.split_whitespace().next().unwrap_or("").to_string()
    } else {
        base
    };
    let do_diagrama = diagrama.tipos.iter().any(|t| {
        t.nome.eq_ignore_ascii_case(&base)
            || format!("{}.{}", t.schema, t.nome).eq_ignore_ascii_case(&base)
    });
    // Entre aspas: só um tipo que o diagrama tem (com o nome exato); um nome qualquer entre
    // aspas quebrava o DDL
    if base.starts_with('"') && !base.contains('.') {
        let nome = base.trim_matches('"').replace("\"\"", "\"");
        if !diagrama
            .tipos
            .iter()
            .any(|t| t.nome.eq_ignore_ascii_case(&nome))
        {
            return Err(format!(
                "o tipo {tipo} não existe neste diagrama (entre aspas, só um enum ou domínio do diagrama)."
            ));
        }
    }
    let com_schema = base.contains('.') || base.starts_with('"');
    let enum_mysql = matches!(base.as_str(), "enum" | "set");
    // Com schema: o schema tem que existir no diagrama (ou ser um dos do sistema)
    if com_schema && !do_diagrama && !base.starts_with('"') {
        let schema = base
            .rsplit_once('.')
            .map(|(s, _)| s.trim_matches('"'))
            .unwrap_or("");
        let conhecidos = diagrama
            .tabelas
            .iter()
            .map(|t| t.schema.as_str())
            .chain(diagrama.tipos.iter().map(|t| t.schema.as_str()));
        let existe = ["public", "pg_catalog", "dbo"].contains(&schema)
            || conhecidos
                .into_iter()
                .any(|s| s.eq_ignore_ascii_case(schema));
        if !existe {
            return Err(format!(
                "o schema \"{schema}\" de \"{tipo}\" não existe neste diagrama (use public.{} ou um schema das tabelas).",
                base.rsplit('.').next().unwrap_or("")
            ));
        }
    }
    if !(tipo_conhecido(&base) || do_diagrama || com_schema) {
        return Err(format!(
            "o tipo \"{tipo}\" não é reconhecido. Use um tipo do banco (integer, varchar(80), text, numeric(10,2), timestamp…); se é um enum ou domínio, escreva com o schema (public.{base})."
        ));
    }
    if let (Some(args), false) = (args, enum_mysql || do_diagrama || com_schema) {
        let numeros: Vec<&str> = args.split(',').map(str::trim).collect();
        let valores: Vec<Option<i64>> = numeros.iter().map(|n| n.parse::<i64>().ok()).collect();
        if numeros.iter().any(|n| n.eq_ignore_ascii_case("max")) && numeros.len() == 1 {
            return Ok(());
        }
        if valores.iter().any(Option::is_none) {
            return Err(format!(
                "o tamanho em \"{tipo}\" tem que ser um número inteiro."
            ));
        }
        let v: Vec<i64> = valores.into_iter().flatten().collect();
        let escala_ok = |v: &[i64]| v.len() < 2 || (v[1] >= 0 && v[1] <= v[0]);
        let minimo = if matches!(
            base.as_str(),
            "time" | "timestamp" | "timetz" | "timestamptz" | "datetime" | "datetime2" | "interval"
        ) {
            0
        } else {
            1
        };
        if v.first().is_some_and(|n| *n < minimo) {
            return Err(format!(
                "o tamanho em \"{tipo}\" tem que ser pelo menos {minimo}."
            ));
        }
        if !escala_ok(&v) {
            return Err(format!(
                "em \"{tipo}\", as casas decimais vão de 0 até a precisão."
            ));
        }
        // Os limites do PostgreSQL
        let maximo: Option<(i64, &str)> = match base.as_str() {
            "numeric" | "decimal" => Some((1000, "a precisão vai até 1000")),
            "varchar" | "character varying" | "char" | "character" | "nchar" | "nvarchar" => {
                Some((10_485_760, "o tamanho vai até 10485760"))
            }
            "time" | "timestamp" | "timetz" | "timestamptz" | "interval" => {
                Some((6, "a precisão de tempo vai até 6"))
            }
            "bit" | "bit varying" | "varbit" => Some((83_886_080, "o tamanho vai até 83886080")),
            _ => None,
        };
        if let (Some((limite, explica)), Some(n)) = (maximo, v.first()) {
            if *n > limite {
                return Err(format!("em \"{tipo}\", {explica}."));
            }
        }
    }
    Ok(())
}

// Os pedaços da linha separados por espaço, sem quebrar aspas ('texto', "nome") nem
// parênteses; o que vem depois de um `#` solto é o comentário
fn pedacos(linha: &str) -> Result<(Vec<String>, String), String> {
    let mut partes = Vec::new();
    let mut atual = String::new();
    let mut aspas: Option<char> = None;
    let mut nivel = 0i32;
    let mut chars = linha.char_indices();
    while let Some((i, c)) = chars.next() {
        match (aspas, c) {
            (Some(a), _) if c == a => {
                aspas = None;
                atual.push(c);
            }
            (Some(_), _) => atual.push(c),
            (None, '\'' | '"') => {
                aspas = Some(c);
                atual.push(c);
            }
            (None, '(') => {
                nivel += 1;
                atual.push(c);
            }
            (None, ')') => {
                nivel -= 1;
                atual.push(c);
            }
            (None, '#') if nivel == 0 => {
                if !atual.is_empty() {
                    partes.push(std::mem::take(&mut atual));
                }
                return Ok((partes, linha[i + 1..].trim().replace('\u{2420}', " ")));
            }
            (None, c) if c.is_whitespace() && nivel == 0 => {
                if !atual.is_empty() {
                    partes.push(std::mem::take(&mut atual));
                }
            }
            (None, c) => atual.push(c),
        }
    }
    if aspas.is_some() {
        return Err("aspas sem fechar".into());
    }
    if !atual.is_empty() {
        partes.push(atual);
    }
    Ok((partes, String::new()))
}

// Um identificador simples ou entre aspas duplas ("" dentro vira ")
fn ler_identificador(bruto: &str) -> Option<String> {
    // U&"..." (o nome com caractere de controle): \XXXX é o caractere, \\ é a barra
    if let Some(dentro) = bruto
        .strip_prefix("U&\"")
        .or_else(|| bruto.strip_prefix("u&\""))
        .and_then(|r| r.strip_suffix('"'))
    {
        let dentro = dentro.replace("\"\"", "\"");
        let c: Vec<char> = dentro.chars().collect();
        let mut nome = String::new();
        let mut i = 0;
        while i < c.len() {
            if c[i] == '\\' {
                if c.get(i + 1) == Some(&'\\') {
                    nome.push('\\');
                    i += 2;
                    continue;
                }
                let hex: String = c.get(i + 1..i + 5)?.iter().collect();
                nome.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                i += 5;
                continue;
            }
            nome.push(c[i]);
            i += 1;
        }
        return (!nome.is_empty()).then_some(nome);
    }
    if let Some(dentro) = bruto.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
        let nome = dentro.replace("\"\"", "\"");
        return (!nome.is_empty()).then_some(nome);
    }
    valido(bruto).then(|| bruto.to_string())
}

// `a.b.c` separado nos pontos fora das aspas, cada parte já sem aspas
pub fn separar_qualificado(texto: &str) -> Option<Vec<String>> {
    let mut partes = Vec::new();
    let mut atual = String::new();
    let mut aspas = false;
    for c in texto.trim().chars() {
        match c {
            '"' => {
                aspas = !aspas;
                atual.push(c);
            }
            '.' if !aspas => partes.push(ler_identificador(std::mem::take(&mut atual).trim())?),
            _ => atual.push(c),
        }
    }
    if aspas {
        return None;
    }
    partes.push(ler_identificador(atual.trim())?);
    Some(partes)
}

// `tabela.campo`, `schema.tabela.campo` ou só `tabela` (vai para a PK dela)
fn resolver_alvo(
    diagrama: &Diagrama,
    alvo: &str,
    propria: &str,
) -> Result<(String, String), String> {
    let partes = separar_qualificado(alvo)
        .ok_or_else(|| format!("\"{alvo}\" não é um destino válido (tabela.campo)."))?;
    let candidatos: Vec<(String, Option<String>)> = match partes.as_slice() {
        [t] => vec![(t.clone(), None)],
        [a, b] => vec![(format!("{a}.{b}"), None), (a.clone(), Some(b.clone()))],
        [s, t, c] => vec![(format!("{s}.{t}"), Some(c.clone()))],
        _ => vec![],
    };
    for (tabela, campo) in candidatos {
        let achada = diagrama
            .tabelas
            .iter()
            .find(|t| t.id() == tabela)
            .or_else(|| {
                diagrama
                    .tabelas
                    .iter()
                    .find(|t| t.nome == tabela && t.id() != propria)
            })
            .or_else(|| diagrama.tabelas.iter().find(|t| t.nome == tabela));
        if let Some(t) = achada {
            let campo = match campo {
                Some(c) => t
                    .coluna(&c)
                    .map(|c| c.nome.clone())
                    .ok_or(format!("a tabela {} não tem o campo {c}.", t.id()))?,
                None => t
                    .colunas
                    .iter()
                    .find(|c| c.pk)
                    .map(|c| c.nome.clone())
                    .unwrap_or_else(|| "id".into()),
            };
            return Ok((t.id(), campo));
        }
    }
    // A tabela que faltou é o destino sem o campo (o `.id` do fim não faz parte do nome)
    let tabela = match partes.as_slice() {
        [t] | [t, _] => t.clone(),
        [s, t, _] => format!("{s}.{t}"),
        _ => alvo.to_string(),
    };
    Err(format!(
        "a tabela de destino \"{tabela}\" não existe no diagrama."
    ))
}

// Nome sem aspas: letras (com acento), números, _, $ e emoji; sem espaço nem o que o
// editor usa (aspas, parênteses, ponto, vírgula, #, -, colchetes); não começa com número
fn valido(nome: &str) -> bool {
    !nome.is_empty()
        && !nome.starts_with(|c: char| c.is_ascii_digit())
        && nome
            .chars()
            .all(|c| !c.is_whitespace() && !c.is_control() && !"\"'(),.#;[]-`=<>+*/".contains(c))
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nome_com_quebra_de_linha_vai_e_volta() {
        for nome in ["t5-- \n; drop", "a\r\nb\tc", "x\\y\n\"z"] {
            let t = identificador(nome);
            assert!(!t.contains('\n') && !t.contains('\r'), "{t:?}");
            assert_eq!(ler_identificador(&t).as_deref(), Some(nome), "{t}");
        }
    }

    #[test]
    fn collate_so_em_texto() {
        let d = Diagrama::default();
        assert!(conferir_tipo("varchar(20) COLLATE \"C\"", &d, None).is_ok());
        assert!(conferir_tipo("text collate \"POSIX\"", &d, None).is_ok());
        let e = conferir_tipo("numeric(8,2) collate \"C\"", &d, None).unwrap_err();
        assert!(e.contains("só vale em tipo de texto"), "{e}");
        assert!(conferir_tipo("integer COLLATE \"C\"", &d, None).is_err());
    }

    #[test]
    fn cria_edita_e_renomeia() {
        let mut d = Diagrama::default();
        aplicar(
            &mut d,
            None,
            "public.lote",
            "id serial pk\nnome varchar(80) unique # O nome",
        )
        .unwrap();
        let id = aplicar(
            &mut d,
            None,
            "animal",
            "id serial pk\nlote_id integer null -> lote\npeso numeric(8,2) default 0",
        )
        .unwrap();
        assert_eq!(id, "animal");
        let l = &d.ligacoes[0];
        assert_eq!(
            (l.para.as_str(), l.para_colunas[0].as_str()),
            ("public.lote", "id")
        );
        let lote = d.tabela("public.lote").unwrap();
        assert_eq!(lote.coluna("nome").unwrap().comentario, "O nome");
        assert!(d.tabela("animal").unwrap().coluna("lote_id").unwrap().nulo);

        // Renomear a referenciada mantém a FK
        let texto_lote = para_texto(&d, "public.lote");
        aplicar(&mut d, Some("public.lote"), "public.lotes", &texto_lote).unwrap();
        assert_eq!(d.ligacoes[0].para, "public.lotes");
        // O texto volta igual
        let texto = para_texto(&d, "animal");
        assert!(
            texto.contains("lote_id integer null -> public.lotes.id"),
            "{texto}"
        );
        assert!(texto.contains("peso numeric(8,2) default 0"));
    }

    #[test]
    fn erros_claros() {
        let mut d = Diagrama::default();
        assert!(aplicar(&mut d, None, "", "id int").is_err());
        assert!(aplicar(&mut d, None, "a b", "id int").is_err());
        assert!(aplicar(&mut d, None, "a", "").is_err());
        assert!(
            aplicar(&mut d, None, "a", "id int\nid int")
                .unwrap_err()
                .contains("repetido")
        );
        assert!(
            aplicar(&mut d, None, "a", "x int -> nada")
                .unwrap_err()
                .contains("não existe")
        );
        assert!(
            aplicar(&mut d, None, "a", "x int pk chave")
                .unwrap_err()
                .contains("Linha 1")
        );
        aplicar(&mut d, None, "a", "id int pk").unwrap();
        assert!(
            aplicar(&mut d, None, "a", "id int")
                .unwrap_err()
                .contains("Já existe")
        );
        let e = aplicar(&mut d, None, "b", "x int -> naoexiste.id").unwrap_err();
        assert!(e.contains("\"naoexiste\" não existe"), "{e}");
        assert!(
            aplicar(&mut d, None, "c", "x text default 'sem fim")
                .unwrap_err()
                .contains("aspas")
        );
    }

    // Um diagrama como o lido do banco: tipos com _ e espaço, defaults com espaço, nomes
    // com espaço e acento, FK composta e FK com nome do banco
    fn lido_do_banco() -> Diagrama {
        let col = |nome: &str, tipo: &str| Coluna {
            nome: nome.into(),
            tipo: tipo.into(),
            nulo: true,
            ..Default::default()
        };
        let mut animal = Tabela {
            schema: "public".into(),
            nome: "animal".into(),
            comentario: "Os animais".into(),
            x: 300.0,
            y: 20.0,
            ..Default::default()
        };
        animal.colunas = vec![
            Coluna {
                pk: true,
                nulo: false,
                padrao: "nextval('animal_id_seq'::regclass)".into(),
                ..col("id", "integer")
            },
            col("sit", "tipo_animal"),
            Coluna {
                padrao: "'em aberto'::text".into(),
                ..col("obs", "text")
            },
            Coluna {
                padrao: "'a b'::character varying".into(),
                ..col("rotulo", "character varying(40)")
            },
            Coluna {
                padrao: "now()".into(),
                nulo: false,
                ..col("em", "timestamp with time zone")
            },
            Coluna {
                comentario: "Com # no meio".into(),
                ..col("coluna ção", "")
            },
            col("🐄 emoji", "TEXT"),
            col("pk", "int"),
            col("lote_id", "integer"),
            col("par_a", "int"),
            col("par_b", "int"),
            Coluna {
                unico: true,
                ..col("Brinco", "numeric(10, 2)")
            },
        ];
        let lote = Tabela {
            schema: "public".into(),
            nome: "lote".into(),
            colunas: vec![Coluna {
                pk: true,
                nulo: false,
                ..col("id", "integer")
            }],
            ..Default::default()
        };
        let estranha = Tabela {
            schema: "dados".into(),
            nome: "Tabela Com Espaço".into(),
            colunas: vec![
                Coluna {
                    pk: true,
                    nulo: false,
                    ..col("a", "int")
                },
                col("b", "int"),
            ],
            ..Default::default()
        };
        Diagrama {
            tabelas: vec![lote, animal, estranha],
            ligacoes: vec![
                Ligacao {
                    nome: "animal_lote_fkey".into(),
                    de: "public.animal".into(),
                    de_colunas: vec!["lote_id".into()],
                    para: "public.lote".into(),
                    para_colunas: vec!["id".into()],
                    inferida: false,
                    ..Default::default()
                },
                Ligacao {
                    nome: "par_fk".into(),
                    de: "public.animal".into(),
                    de_colunas: vec!["par_a".into(), "par_b".into()],
                    para: "dados.Tabela Com Espaço".into(),
                    para_colunas: vec!["a".into(), "b".into()],
                    inferida: false,
                    ..Default::default()
                },
            ],
            ..Default::default()
        }
    }

    #[test]
    fn ler_e_aplicar_sem_mudar_nada_nao_muda_o_diagrama() {
        let original = lido_do_banco();
        for t in original.tabelas.clone() {
            let mut d = original.clone();
            let id = t.id();
            let nome = nome_para_texto(&d, &id);
            let texto = para_texto(&d, &id);
            assert_eq!(
                aplicar(&mut d, Some(&id), &nome, &texto).unwrap(),
                id,
                "{nome}\n{texto}"
            );
            assert_eq!(d, original, "Aplicar sem mudança alterou {id}:\n{texto}");
        }
        let texto = para_texto(&original, "public.animal");
        assert!(texto.contains("sit tipo_animal null"), "{texto}");
        assert!(texto.contains("default 'em aberto'::text"), "{texto}");
        assert!(
            texto.contains("\"coluna ção\" null # Com # no meio"),
            "{texto}"
        );
        assert!(texto.contains("\"pk\" int null"), "{texto}");
        assert_eq!(
            nome_para_texto(&original, "dados.Tabela Com Espaço"),
            "dados.\"Tabela Com Espaço\""
        );
    }

    #[test]
    fn tipo_invalido_e_nome_com_acento() {
        let mut d = Diagrama {
            tipos: vec![crate::modulos::banco::modelo::TipoUsuario {
                schema: "public".into(),
                nome: "tipo_animal".into(),
                tipo: "enum".into(),
                valores: vec!["boi".into()],
                ..Default::default()
            }],
            ..Default::default()
        };
        let e = aplicar(&mut d, None, "t", "nome com espaço int").unwrap_err();
        assert!(
            e.contains("não é um tipo válido") && e.contains("\"nome com espaço\" int"),
            "{e}"
        );
        assert!(aplicar(&mut d, None, "t", "x varchar(10) lixo").is_err());
        // Acento e emoji sem aspas; tipos de várias palavras continuam valendo
        let id = aplicar(&mut d, None, "situação", "situação tipo_animal\n🐄 text\nem timestamp(3) without time zone\nn int unsigned\nv character varying(30)[]").unwrap();
        assert_eq!(id, "situação");
        let t = d.tabela("situação").unwrap();
        assert!(t.coluna("situação").is_some() && t.coluna("🐄").is_some());
        assert_eq!(
            t.coluna("em").unwrap().tipo,
            "timestamp(3) without time zone"
        );
        let texto = para_texto(&d, "situação");
        assert!(
            texto.starts_with("situação tipo_animal"),
            "sem aspas: {texto}"
        );
    }

    // QA r19: o nome da tabela tem o mesmo limite de 64 caracteres que o do campo
    #[test]
    fn nome_de_tabela_ate_64() {
        let mut d = Diagrama::default();
        let e = aplicar(&mut d, None, &"n".repeat(300), "id int").unwrap_err();
        assert!(e.contains("da tabela tem 300 caracteres"), "{e}");
        assert!(aplicar(&mut d, None, &"n".repeat(64), "id int").is_ok());
    }

    // QA r18: "a expressão calculada foi recusada" (feminino)
    #[test]
    fn expressao_recusada_no_feminino() {
        let mut d = Diagrama::default();
        let e = aplicar(
            &mut d,
            None,
            "t",
            "id int\nu int generated (id /* x */ * 2)",
        )
        .unwrap_err();
        assert!(e.contains("a expressão calculada foi recusada:"), "{e}");
    }

    #[test]
    fn sem_conexao_recusa_o_que_o_banco_recusaria() {
        let mut d = Diagrama::default();
        for (linha, pedaco) in [
            ("b boolean default 1", "número sem aspas"),
            ("a int default 99999999999999999999999", "não cabe"),
            ("a smallint default 40000", "não cabe"),
            ("a text default $a$x$a$", "$$"),
            ("a text default 'x' /* a /* b */", "comentários"),
            (
                "a \"tipo_animal\"\"; drop table x\"",
                "não existe neste diagrama",
            ),
        ] {
            let e = aplicar(&mut d, None, "t", linha).unwrap_err();
            assert!(e.contains(pedaco), "{linha}: {e}");
        }
        aplicar(
            &mut d,
            None,
            "t",
            "b boolean default '1'\na bigint default 9223372036854775807",
        )
        .unwrap();
    }

    #[test]
    fn tabela_nova_com_nome_de_outra_e_recusada() {
        let mut d = Diagrama::default();
        d.tabelas.push(Tabela {
            schema: "public".into(),
            nome: "animal".into(),
            colunas: vec![Coluna {
                nome: "id".into(),
                tipo: "int".into(),
                ..Default::default()
            }],
            ..Default::default()
        });
        for nome in ["animal", "public.animal", "Animal"] {
            let e = aplicar(&mut d, None, nome, "id serial pk").unwrap_err();
            assert!(
                e.contains("Já existe a tabela public.animal"),
                "{nome}: {e}"
            );
        }
        // Em outro schema pode, e editar a própria também
        aplicar(&mut d, None, "vendas.animal", "id serial pk").unwrap();
        aplicar(&mut d, Some("public.animal"), "public.animal", "id int pk").unwrap();
        assert_eq!(d.tabelas.len(), 2);
    }

    #[test]
    fn editor_recusa_injecao_no_default_calculada_e_tipo() {
        let mut d = Diagrama::default();
        for linha in [
            "a text default 'a'); DROP TABLE x;--",
            "a text default 'a'; select pg_sleep(5)",
            "a int default (select max(id) from t)",
            "a text default $$x$$",
            "a int\nb int generated (a)) stored; drop table x; --",
            "a int\nb int generated (a + (select 1))",
            "a int default 1 /* x */",
            "a text); drop table x; --",
            "a int default pg_sleep(5)",
            "a int default nextval('seq_inexistente')",
            "a int\nb int generated (c + 1)",
        ] {
            assert!(
                aplicar(&mut d, None, "t", linha).is_err(),
                "aceitou: {linha}"
            );
        }
        // nextval de uma sequência que o diagrama conhece passa
        aplicar(&mut d, None, "u", "id serial pk").unwrap();
        aplicar(
            &mut d,
            None,
            "v",
            "x int default nextval('u_id_seq'::regclass)",
        )
        .unwrap();
    }

    #[test]
    fn combinacoes_que_nenhum_banco_aceita() {
        let mut d = Diagrama::default();
        for (linha, pedaco) in [
            ("a text identity", "identity só vale em smallint"),
            ("a int identity default 1", "identity não tem default"),
            (
                "a int default 2 generated (b + 1)\nb int",
                "generated não tem default",
            ),
            ("a int generated ()", "está vazio"),
            (
                "a int identity generated (b)\nb int",
                "identity e generated",
            ),
            ("a int\nb int default a + 1", "o default usa o campo a"),
            ("a int identity increment 0", "increment 0"),
            ("a int identity start x", "número inteiro"),
        ] {
            let e = aplicar(&mut d, None, "t", linha).unwrap_err();
            assert!(e.contains(pedaco), "{linha}: {e}");
        }
        // Válidos: o nome do campo entre aspas no default é texto; função e cast passam
        aplicar(&mut d, None, "t", "a int\nb text default 'a'\nc timestamp default now()\nd int default 0::int\ne bigint identity always start 10 increment 2\nf int generated (a * 2) virtual").unwrap();
        let t = d.tabela("t").unwrap();
        let e = t.coluna("e").unwrap();
        assert_eq!(
            (e.identidade.as_str(), e.seq_inicio, e.seq_passo),
            ("ALWAYS", Some(10), Some(2))
        );
        assert!(t.coluna("f").unwrap().gerada_virtual);
        // E volta igual pelo texto do editor
        let texto = para_texto(&d, "t");
        assert!(
            texto.contains("e bigint identity always start 10 increment 2")
                && texto.contains("f int generated (a * 2) virtual"),
            "{texto}"
        );
        let antes = d.clone();
        aplicar(&mut d, Some("t"), "t", &texto).unwrap();
        assert_eq!(d, antes);
    }

    #[test]
    fn tipos_desconhecidos_e_tamanhos_invalidos() {
        let mut d = Diagrama::default();
        for (linha, pedaco) in [
            ("x1 inteiro null", "não é reconhecido"),
            ("x2 varchr(10) null", "não é reconhecido"),
            ("x11 varchar(-1) null", "pelo menos 1"),
            ("x12 varchar(0) null", "pelo menos 1"),
            ("x13 numeric(2,5)", "casas decimais"),
            ("x15 varchar(abc)", "número inteiro"),
            ("x16 numeric(1001)", "até 1000"),
            ("x17 varchar(10485761)", "até 10485760"),
            ("x18 timestamp(7)", "até 6"),
            ("x19 int default 'abc'", "não é um número"),
            ("x20 int default abc", "não é um número"),
            ("x21 boolean default 'talvez'", "verdadeiro/falso"),
            ("x22 vendas.tipo_x", "schema \"vendas\""),
            ("x23 varchar(10)(5)", "parênteses a mais"),
            (&format!("{} int", "n".repeat(70)), "limite do banco é 64"),
        ] {
            let e = aplicar(&mut d, None, "t", linha).unwrap_err();
            assert!(e.contains(pedaco), "{linha}: {e}");
        }
        // Sem sugestão de aspas sem sentido; o ; tem mensagem própria
        let e = aplicar(&mut d, None, "t", "x14 int; drop table t1").unwrap_err();
        assert!(
            e.contains("o ; não vale") && !e.contains("use aspas"),
            "{e}"
        );
        // A mensagem do nome não fala mais de acento
        let e = aplicar(&mut d, None, "t", "1abc int").unwrap_err();
        assert!(
            !e.contains("espaço ou acento") && e.contains("sem começar com número"),
            "{e}"
        );
        // Válidos: tamanhos, precisão de tempo, varchar(max), com schema, array e o tipo que o campo já tinha
        aplicar(&mut d, None, "t0", "n1 int default '5'\nn2 numeric default -1.5\nn3 boolean default 'true'\nn4 int default 7\nn5 numeric(1000)\nn6 varchar(10485760)").unwrap();
        aplicar(&mut d, None, "t", "a varchar(1)\nb numeric(10,2)\nc timestamp(0)\nd nvarchar(max)\ne public.meu_tipo\nf int[]\ng double precision\nh bit varying(8)").unwrap();
        d.tabela_mut("t").unwrap().colunas[0].tipo = "tipo_estranho_do_banco".into();
        aplicar(&mut d, Some("t"), "t", "a tipo_estranho_do_banco")
            .expect("o tipo lido do banco continua valendo");
    }

    #[test]
    fn aceita_default_com_espaco_e_nomes_entre_aspas() {
        let mut d = Diagrama {
            tipos: vec![crate::modulos::banco::modelo::TipoUsuario {
                schema: "public".into(),
                nome: "tipo_animal".into(),
                tipo: "enum".into(),
                valores: vec!["boi".into()],
                ..Default::default()
            }],
            ..Default::default()
        };
        let id = aplicar(
            &mut d,
            None,
            "\"Minha Tabela\"",
            "id serial pk\nobs text default 'em aberto'\nsit tipo_animal\n\"ção é\" text",
        )
        .unwrap();
        assert_eq!(id, "Minha Tabela");
        let t = d.tabela(&id).unwrap();
        assert_eq!(t.coluna("obs").unwrap().padrao, "'em aberto'");
        assert_eq!(t.coluna("sit").unwrap().tipo, "tipo_animal");
        assert!(t.coluna("ção é").is_some());
        aplicar(&mut d, None, "x", "id int pk\nm int -> \"Minha Tabela\".id").unwrap();
        assert_eq!(d.ligacoes[0].para, "Minha Tabela");
    }
}
// #endregion
