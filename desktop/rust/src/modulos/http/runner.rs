//! Runner declarativo: uma sequência de passos (requisições da pasta ou da coleção) com
//! extrações para variáveis e asserções, escrita como texto simples, uma instrução por linha.
//! Não roda código: só o que está descrito aqui (substitui os scripts JavaScript).
//!
//! ```text
//! repetir 2
//! intervalo 500ms
//! parar na falha
//! definir usuario = admin -> ambiente
//!
//! passo Login
//!   token = json $.token -> ambiente
//!   espera status = 200
//!   espera tempo < 800ms
//!
//! passo Pedidos / Listar
//!   espera json data.items[0].id = 7
//!   espera header Content-Type contém json
//! ```

use super::envio::{self, Resposta};
use super::modelo::{self, Banco, No, Variavel};
use super::montagem;
use serde::Serialize;
use serde_json::Value;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

// #region Tipos
/// Onde uma variável é gravada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Escopo {
    Ambiente,
    Global,
    Pasta,
}

/// De onde vem o valor extraído.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "lowercase", tag = "de", content = "caminho")]
pub enum Origem {
    Json(String),
    Header(String),
    Status,
}

/// `variavel = json $.token -> ambiente`
#[derive(Debug, Clone, PartialEq)]
pub struct Extracao {
    pub variavel: String,
    pub origem: Origem,
    pub escopo: Escopo,
}

/// `definir variavel = valor -> escopo` (o valor aceita {{variaveis}})
#[derive(Debug, Clone, PartialEq)]
pub struct Definicao {
    pub variavel: String,
    pub valor: String,
    pub escopo: Escopo,
}

/// O que a asserção compara.
#[derive(Debug, Clone, PartialEq)]
pub enum Alvo {
    Status,
    Json(String),
    Header(String),
    Tempo,
    /// O corpo inteiro como texto (`espera corpo contém ok`).
    Corpo,
}

/// A comparação.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Operador {
    Igual,
    Diferente,
    Contem,
    Menor,
    Existe,
}

/// `espera status = 200`, `espera json $.nome contém Ana`, `espera tempo < 800ms`…
#[derive(Debug, Clone, PartialEq)]
pub struct Assercao {
    pub alvo: Alvo,
    pub operador: Operador,
    pub valor: String,
    /// O texto da linha, para o relatório.
    pub texto: String,
}

/// Um passo: a requisição (pelo nome ou caminho dentro da pasta) e o que fazer com a resposta.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Passo {
    pub requisicao: String,
    pub linha: usize,
    pub definicoes: Vec<Definicao>,
    pub extracoes: Vec<Extracao>,
    pub assercoes: Vec<Assercao>,
}

/// O Runner lido do texto.
#[derive(Debug, Clone, PartialEq)]
pub struct Plano {
    pub repetir: u32,
    pub intervalo: Duration,
    pub parar_na_falha: bool,
    pub definicoes: Vec<Definicao>,
    pub passos: Vec<Passo>,
}

impl Default for Plano {
    fn default() -> Self {
        Plano {
            repetir: 1,
            intervalo: Duration::ZERO,
            parar_na_falha: true,
            definicoes: Vec::new(),
            passos: Vec::new(),
        }
    }
}

/// Limites (o Runner não pode travar o app nem martelar um servidor).
pub const MAX_REPETIR: u32 = 1000;
pub const MAX_INTERVALO: Duration = Duration::from_secs(600);
pub const MAX_PASSOS: usize = 500;

/// O texto de ajuda (placeholder do editor).
pub const EXEMPLO: &str = "# Um passo por requisição desta pasta, na ordem\nrepetir 1\nintervalo 0ms\nparar na falha\n\npasso Login\n  token = json $.token -> ambiente\n  espera status = 200\n  espera tempo < 800ms\n\npasso Listar pedidos\n  espera json data.items[0].id = 7\n  espera header Content-Type contém json";
// #endregion

// #region Leitura do texto
// Texto do usuário dentro de uma mensagem (entre aspas, invisíveis à mostra)
fn v(texto: &str) -> String {
    format!("\"{}\"", crate::compartilhado::texto::valor(texto))
}

// Lê o texto do Runner; os erros dizem a linha e o que estava errado
pub fn analisar(texto: &str) -> Result<Plano, Vec<String>> {
    let mut plano = Plano::default();
    let mut erros = Vec::new();
    for (i, bruta) in texto.lines().enumerate() {
        let n = i + 1;
        let linha = bruta.trim();
        if linha.is_empty() || linha.starts_with('#') || linha.starts_with("//") {
            continue;
        }
        let (palavra, resto) = separar(linha);
        let resultado = match palavra.to_lowercase().as_str() {
            "passo" => {
                if resto.is_empty() {
                    Err("diga o nome da requisição: passo Login".to_string())
                } else if plano.passos.len() >= MAX_PASSOS {
                    Err(format!("no máximo {MAX_PASSOS} passos"))
                } else {
                    // Comentário no fim da linha do passo: "passo Login  # entra"
                    let nome = match resto.find(" #") {
                        Some(i) => resto[..i].trim_end(),
                        None => resto,
                    };
                    plano.passos.push(Passo {
                        requisicao: nome.to_string(),
                        linha: n,
                        ..Default::default()
                    });
                    Ok(())
                }
            }
            "repetir" => numero(resto)
                .filter(|v| (1..=u64::from(MAX_REPETIR)).contains(v))
                .map(|v| plano.repetir = v as u32)
                .ok_or_else(|| format!("repetir aceita de 1 a {MAX_REPETIR}: repetir 3")),
            "intervalo" => duracao(resto)
                .filter(|d| *d <= MAX_INTERVALO)
                .map(|d| plano.intervalo = d)
                .ok_or_else(|| "intervalo em ms ou s, até 600 s: intervalo 500ms".to_string()),
            "parar" => {
                plano.parar_na_falha = true;
                Ok(())
            }
            "continuar" => {
                plano.parar_na_falha = false;
                Ok(())
            }
            "definir" => definicao(resto).map(|d| match plano.passos.last_mut() {
                Some(p) => p.definicoes.push(d),
                None => plano.definicoes.push(d),
            }),
            "espera" | "esperar" => match plano.passos.last_mut() {
                None => Err("a asserção precisa vir dentro de um passo".to_string()),
                Some(p) => assercao(resto, linha).map(|a| p.assercoes.push(a)),
            },
            _ if linha.contains('=') => match plano.passos.last_mut() {
                None => Err("a extração precisa vir dentro de um passo".to_string()),
                Some(p) => extracao(linha).map(|e| p.extracoes.push(e)),
            },
            _ => Err("instrução desconhecida (use passo, espera, definir, repetir, intervalo, parar ou continuar)".to_string()),
        };
        if let Err(e) = resultado {
            erros.push(format!("Linha {n}: {e}."));
        }
    }
    if plano.passos.is_empty() && erros.is_empty() {
        erros.push("O Runner não tem passos: escreva \"passo <nome da requisição>\".".into());
    }
    if erros.is_empty() {
        Ok(plano)
    } else {
        Err(erros)
    }
}

// Primeira palavra e o resto da linha
fn separar(linha: &str) -> (&str, &str) {
    match linha.split_once(char::is_whitespace) {
        Some((a, b)) => (a, b.trim()),
        None => (linha, ""),
    }
}

// Número inteiro positivo
fn numero(texto: &str) -> Option<u64> {
    texto.trim().parse().ok()
}

// "500ms", "2s", "1,5s", "300" (ms)
fn duracao(texto: &str) -> Option<Duration> {
    let t = texto
        .trim()
        .to_lowercase()
        .replace(',', ".")
        .replace(' ', "");
    let (num, fator) = if let Some(n) = t.strip_suffix("ms") {
        (n, 1.0)
    } else if let Some(n) = t.strip_suffix('s') {
        (n, 1000.0)
    } else {
        (t.as_str(), 1.0)
    };
    let v: f64 = num.parse().ok()?;
    (v.is_finite() && v >= 0.0).then(|| Duration::from_millis((v * fator).round() as u64))
}

// "-> ambiente" no fim da linha (padrão: ambiente)
fn escopo_no_fim(texto: &str) -> Result<(&str, Escopo), String> {
    let Some((antes, depois)) = texto.rsplit_once("->") else {
        return Ok((texto.trim(), Escopo::Ambiente));
    };
    let escopo = match depois.trim().to_lowercase().as_str() {
        "ambiente" | "env" | "environment" => Escopo::Ambiente,
        "global" | "globais" | "globals" => Escopo::Global,
        "pasta" | "folder" => Escopo::Pasta,
        outro => {
            return Err(format!(
                "destino {} desconhecido: use -> ambiente, -> global ou -> pasta",
                v(outro)
            ));
        }
    };
    Ok((antes.trim(), escopo))
}

// Nome de variável: letras, números, _ - .
fn nome_valido(nome: &str) -> bool {
    !nome.is_empty()
        && nome.len() <= 128
        && nome
            .chars()
            .all(|c| c.is_alphanumeric() || "_-.".contains(c))
}

// definir x = valor -> escopo
fn definicao(resto: &str) -> Result<Definicao, String> {
    let (corpo, escopo) = escopo_no_fim(resto)?;
    let (nome, valor) = corpo
        .split_once('=')
        .ok_or("use: definir nome = valor -> ambiente")?;
    let nome = nome.trim();
    if !nome_valido(nome) {
        return Err(format!("nome de variável inválido: {}", v(nome)));
    }
    Ok(Definicao {
        variavel: nome.into(),
        valor: sem_aspas(valor.trim()).into(),
        escopo,
    })
}

// x = json $.token -> ambiente | x = header Nome | x = status
fn extracao(linha: &str) -> Result<Extracao, String> {
    let (corpo, escopo) = escopo_no_fim(linha)?;
    let (nome, fonte) = corpo
        .split_once('=')
        .ok_or("use: nome = json $.campo -> ambiente")?;
    let nome = nome.trim();
    if !nome_valido(nome) {
        return Err(format!("nome de variável inválido: {}", v(nome)));
    }
    let (tipo, arg) = separar(fonte.trim());
    let origem = match tipo.to_lowercase().as_str() {
        "json" => Origem::Json(caminho_valido(arg)?),
        "header" if !arg.is_empty() => Origem::Header(arg.into()),
        "status" => Origem::Status,
        _ => return Err("a extração lê json <caminho>, header <nome> ou status".into()),
    };
    Ok(Extracao {
        variavel: nome.into(),
        origem,
        escopo,
    })
}

// espera status = 200 | espera json <caminho> (=|!=|contém|existe) <valor> | espera header <nome> … | espera tempo < 800ms
fn assercao(resto: &str, linha: &str) -> Result<Assercao, String> {
    let (tipo, depois) = separar(resto);
    let (alvo, comparacao) = match tipo.to_lowercase().as_str() {
        "status" => (Alvo::Status, depois),
        "tempo" => (Alvo::Tempo, depois),
        "corpo" | "texto" => (Alvo::Corpo, depois),
        "json" => {
            let (caminho, c) = separar(depois);
            (Alvo::Json(caminho_valido(caminho)?), c)
        }
        "header" => {
            let (nome, c) = separar(depois);
            if nome.is_empty() {
                return Err("diga o header: espera header Content-Type contém json".into());
            }
            (Alvo::Header(nome.into()), c)
        }
        _ => {
            return Err(
                "a asserção confere status, json <caminho>, header <nome>, corpo ou tempo".into(),
            );
        }
    };
    let (op, valor) = separar(comparacao);
    let operador = match op.to_lowercase().as_str() {
        "=" | "==" | "é" | "igual" => Operador::Igual,
        "!=" | "<>" => Operador::Diferente,
        "contém" | "contem" | "inclui" => Operador::Contem,
        "<" => Operador::Menor,
        "existe" => Operador::Existe,
        // Sem operador ("espera status 200"): mostra a linha já corrigida
        _ if !op.is_empty() && valor.is_empty() => {
            return Err(format!(
                "falta o operador (=, !=, contém, < ou existe): escreva {} = {op}",
                linha.trim().trim_end_matches(op).trim_end()
            ));
        }
        _ => return Err("use =, !=, contém, < ou existe".into()),
    };
    match (&alvo, operador) {
        (Alvo::Tempo, Operador::Menor) => {
            duracao(valor).ok_or("o tempo vai em ms ou s: espera tempo < 800ms")?;
        }
        (Alvo::Tempo, _) => return Err("o tempo só compara com <: espera tempo < 800ms".into()),
        (Alvo::Status, Operador::Igual | Operador::Diferente | Operador::Menor) => {
            numero(valor).ok_or("o status é um número: espera status = 200")?;
        }
        (Alvo::Status, _) => return Err("o status compara com =, != ou <".into()),
        (_, Operador::Existe) => {}
        (_, Operador::Menor) => {
            valor
                .trim()
                .parse::<f64>()
                .map_err(|_| "o < compara com um número")?;
        }
        _ if valor.is_empty() => return Err("falta o valor esperado".into()),
        _ => {}
    }
    Ok(Assercao {
        alvo,
        operador,
        valor: valor.trim().into(),
        texto: linha.trim().into(),
    })
}

// Tira aspas de um valor "assim" ou 'assim'
fn sem_aspas(t: &str) -> &str {
    for q in ['"', '\''] {
        if t.len() >= 2 && t.starts_with(q) && t.ends_with(q) {
            return &t[1..t.len() - 1];
        }
    }
    t
}

// Confere o caminho JSON ($.a.b[0], a.b, $[1]) já na leitura
fn caminho_valido(caminho: &str) -> Result<String, String> {
    if caminho.is_empty() {
        return Err("falta o caminho JSON: $.token ou data.items[0].id".into());
    }
    partes(caminho).map(|_| caminho.to_string())
}
// #endregion

// #region Caminho JSON
/// Um pedaço do caminho: campo ou índice.
#[derive(Debug, PartialEq)]
enum Parte {
    Campo(String),
    Indice(usize),
}

// Quebra "$.data.items[0]['id']" em partes
fn partes(caminho: &str) -> Result<Vec<Parte>, String> {
    let c = caminho.trim();
    if c.contains("..") {
        return Err(format!(
            "caminho {}: a descida recursiva ($..) não é suportada; escreva o caminho inteiro, como $.data.token",
            v(caminho)
        ));
    }
    let c = c.strip_prefix('$').unwrap_or(c);
    let mut saida = Vec::new();
    let mut atual = String::new();
    let mut chars = c.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '.' => {
                if !atual.is_empty() {
                    saida.push(Parte::Campo(std::mem::take(&mut atual)));
                }
            }
            '[' => {
                if !atual.is_empty() {
                    saida.push(Parte::Campo(std::mem::take(&mut atual)));
                }
                let mut dentro = String::new();
                loop {
                    match chars.next() {
                        Some(']') => break,
                        Some(x) => dentro.push(x),
                        None => return Err(format!("caminho {} com [ sem ]", v(caminho))),
                    }
                }
                let d = dentro.trim();
                if let Ok(i) = d.parse::<usize>() {
                    saida.push(Parte::Indice(i));
                } else {
                    let nome = sem_aspas(d);
                    if nome.is_empty() || nome == d {
                        return Err(format!("caminho {}: use [0] ou ['campo']", v(caminho)));
                    }
                    saida.push(Parte::Campo(nome.into()));
                }
            }
            _ => atual.push(ch),
        }
    }
    if !atual.is_empty() {
        saida.push(Parte::Campo(atual));
    }
    Ok(saida)
}

// O valor no caminho (None se algum pedaço não existir)
pub fn no_caminho<'a>(raiz: &'a Value, caminho: &str) -> Option<&'a Value> {
    let mut v = raiz;
    for p in partes(caminho).ok()? {
        v = match p {
            Parte::Campo(c) => v.get(c.as_str())?,
            Parte::Indice(i) => v.get(i)?,
        };
    }
    Some(v)
}

// O valor como texto para variável (string sem aspas; o resto em JSON)
fn como_texto(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        outro => outro.to_string(),
    }
}
// #endregion

// #region Execução
/// Uma asserção conferida.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ResultadoAssercao {
    pub assercao: String,
    pub passou: bool,
    pub detalhe: String,
}

/// Uma variável gravada por um passo.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Gravacao {
    pub variavel: String,
    pub valor: String,
    pub escopo: Escopo,
    /// Onde de fato ficou (Globais quando não há ambiente ativo).
    pub onde: String,
}

/// Um passo executado numa iteração.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ResultadoPasso {
    pub iteracao: u32,
    pub passo: String,
    pub metodo: String,
    pub url: String,
    pub status: Option<u16>,
    pub tempo_ms: Option<u128>,
    /// O mesmo tempo em microssegundos (para mostrar "0,4 ms").
    #[serde(skip)]
    pub tempo_us: Option<u128>,
    pub erro: Option<String>,
    pub assercoes: Vec<ResultadoAssercao>,
    pub gravacoes: Vec<Gravacao>,
    pub avisos: Vec<String>,
    pub passou: bool,
}

/// O relatório inteiro (também é o JSON exportado).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Relatorio {
    pub runner: String,
    pub inicio: String,
    pub duracao_ms: u128,
    pub repeticoes: u32,
    pub passos_executados: usize,
    pub passos_com_falha: usize,
    pub assercoes: usize,
    pub assercoes_com_falha: usize,
    pub interrompido: bool,
    /// O passo que o Parar soltou no meio do envio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parado_em: Option<String>,
    /// Parou no primeiro passo que falhou ("parar na falha").
    pub parou_na_falha: bool,
    /// Passos que não chegaram a rodar (parada ou falha).
    pub passos_nao_executados: usize,
    /// As variáveis do "definir" fora dos passos (a cada repetição).
    pub definicoes: Vec<Gravacao>,
    pub resultados: Vec<ResultadoPasso>,
}

/// O que a execução manda para a tela.
#[derive(Debug, Clone, PartialEq)]
pub enum Evento {
    /// As variáveis do "definir" de fora dos passos, gravadas no começo.
    Definicoes(Vec<Gravacao>),
    Passo(ResultadoPasso),
    Fim(Relatorio, Vec<Gravacao>),
}

/// Um passo com a requisição achada.
#[derive(Debug, Clone)]
pub struct PassoPronto {
    pub passo: Passo,
    pub id: String,
}

// As requisições dentro do dono (pasta ou workspace), com o caminho relativo a ele
fn requisicoes<'a>(no: &'a No, pai: &str, saida: &mut Vec<(String, &'a No)>) {
    for filho in no.children.as_deref().unwrap_or(&[]) {
        let caminho = if pai.is_empty() {
            filho.name.clone()
        } else {
            format!("{pai} / {}", filho.name)
        };
        if filho.tipo == "request" {
            saida.push((caminho.clone(), filho));
        }
        requisicoes(filho, &caminho, saida);
    }
}

// "Login [2]" → ("Login", Some(2)): a 2ª requisição com esse nome, na ordem da árvore
fn com_indice(alvo: &str) -> (&str, Option<usize>) {
    if let Some(sem) = alvo.strip_suffix(']')
        && let Some((nome, n)) = sem.rsplit_once('[')
        && let Ok(i) = n.trim().parse::<usize>()
    {
        return (nome.trim_end(), Some(i));
    }
    (alvo, None)
}

// Os nomes das requisições do dono (para o combo "Inserir passo"), cada um achando só uma
pub fn nomes_de_requisicoes(banco: &Banco, dono: &str) -> Vec<String> {
    let Some(no) = modelo::achar(&banco.collection, dono) else {
        return Vec::new();
    };
    let mut lista = Vec::new();
    requisicoes(no, "", &mut lista);
    let iguais = |alvo: &str| {
        lista
            .iter()
            .filter(|(c, n)| c.eq_ignore_ascii_case(alvo) || n.name.eq_ignore_ascii_case(alvo))
            .count()
    };
    let mut saida = Vec::new();
    for (i, (caminho, n)) in lista.iter().enumerate() {
        // Nome único: o nome; repetido: o caminho; ainda repetido: o nome com [n]
        let texto = if iguais(&n.name) == 1 {
            n.name.clone()
        } else if iguais(caminho) == 1 {
            caminho.clone()
        } else {
            let ordem = lista[..=i]
                .iter()
                .filter(|(c, m)| {
                    c.eq_ignore_ascii_case(&n.name) || m.name.eq_ignore_ascii_case(&n.name)
                })
                .count();
            format!("{} [{ordem}]", n.name)
        };
        saida.push(texto);
    }
    saida
}

// Acha a requisição de cada passo (pelo nome ou pelo caminho "Pasta / Nome")
pub fn preparar(banco: &Banco, dono: &str, plano: &Plano) -> Result<Vec<PassoPronto>, Vec<String>> {
    let Some(no) = modelo::achar(&banco.collection, dono) else {
        return Err(vec!["A pasta do Runner não existe mais.".into()]);
    };
    let eh_pasta = no.tipo == "folder";
    let mut lista = Vec::new();
    requisicoes(no, "", &mut lista);
    let mut erros = Vec::new();
    let mut prontos = Vec::new();
    for p in &plano.passos {
        let (alvo, indice) = com_indice(p.requisicao.trim());
        let achados: Vec<&(String, &No)> = lista
            .iter()
            .filter(|(caminho, n)| {
                caminho.eq_ignore_ascii_case(alvo) || n.name.eq_ignore_ascii_case(alvo)
            })
            .collect();
        let achados: Vec<&(String, &No)> = match indice {
            Some(i) if i >= 1 && i <= achados.len() => vec![achados[i - 1]],
            Some(i) => {
                erros.push(format!(
                    "Linha {}: {} tem {} requisições com esse nome; [{i}] não existe.",
                    p.linha,
                    v(alvo),
                    achados.len()
                ));
                continue;
            }
            None => achados,
        };
        match achados.as_slice() {
            [] => erros.push(format!(
                "Linha {}: não achei a requisição {} aqui dentro.",
                p.linha,
                v(alvo)
            )),
            [(_, n)] => prontos.push(PassoPronto {
                passo: p.clone(),
                id: n.id.clone(),
            }),
            varios => erros.push(format!(
                "Linha {}: {} é ambíguo ({} requisições com esse nome); diga qual, como {}.",
                p.linha,
                v(alvo),
                varios.len(),
                v(&format!("{alvo} [2]"))
            )),
        }
        if !eh_pasta {
            let usa_pasta = p.extracoes.iter().any(|e| e.escopo == Escopo::Pasta)
                || p.definicoes.iter().any(|d| d.escopo == Escopo::Pasta);
            if usa_pasta {
                erros.push(format!(
                    "Linha {}: \"-> pasta\" só vale no Runner de uma pasta; aqui use -> ambiente.",
                    p.linha
                ));
            }
        }
    }
    if !eh_pasta && plano.definicoes.iter().any(|d| d.escopo == Escopo::Pasta) {
        erros.push("\"definir … -> pasta\" só vale no Runner de uma pasta.".into());
    }
    if erros.is_empty() {
        Ok(prontos)
    } else {
        Err(erros)
    }
}

// Grava a variável no banco (o mesmo passo vale para a cópia da execução e para o banco real)
pub fn gravar(
    banco: &mut Banco,
    dono: &str,
    variavel: &str,
    valor: &str,
    escopo: Escopo,
) -> String {
    let caminho: Vec<String> = modelo::caminho(&banco.collection, dono)
        .iter()
        .map(|n| n.id.clone())
        .collect();
    let workspace = caminho.first().cloned().unwrap_or_default();
    let colocar = |lista: &mut Vec<Variavel>| match lista.iter_mut().find(|v| v.key == variavel) {
        Some(v) => v.value = valor.to_string(),
        None => lista.push(Variavel {
            id: modelo::novo_id(),
            key: variavel.to_string(),
            value: valor.to_string(),
        }),
    };
    match escopo {
        Escopo::Pasta => {
            if let Some(no) = modelo::achar_mut(&mut banco.collection, dono) {
                let config = no.folder_config.get_or_insert_with(Default::default);
                colocar(config.variables.get_or_insert_with(Vec::new));
                return "pasta".into();
            }
            "pasta (não achada)".into()
        }
        Escopo::Ambiente => {
            let ambiente = modelo::achar_mut(&mut banco.collection, &workspace)
                .and_then(|w| w.workspace_config.as_mut())
                .and_then(|c| {
                    let ativo = c.active_environment_id.clone()?;
                    c.environments.iter_mut().find(|a| a.id == ativo)
                });
            match ambiente {
                Some(a) => {
                    colocar(&mut a.variables);
                    format!("ambiente {}", a.name)
                }
                None => {
                    colocar(&mut banco.globals);
                    "Globais (sem ambiente ativo)".into()
                }
            }
        }
        Escopo::Global => {
            colocar(&mut banco.globals);
            "Globais".into()
        }
    }
}

// Confere uma asserção na resposta
fn conferir(a: &Assercao, r: &Resposta, json: Option<&Value>) -> ResultadoAssercao {
    let (passou, detalhe) = match &a.alvo {
        Alvo::Tempo => {
            let limite = duracao(&a.valor).unwrap_or_default().as_millis();
            (r.tempo_ms < limite, format!("{} ms", r.tempo_ms))
        }
        Alvo::Status => {
            let esperado = numero(&a.valor).unwrap_or(0);
            let s = u64::from(r.status);
            let ok = match a.operador {
                Operador::Igual => s == esperado,
                Operador::Diferente => s != esperado,
                _ => s < esperado,
            };
            (ok, format!("veio {}", r.status))
        }
        Alvo::Header(nome) => {
            let valor = r
                .headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(nome))
                .map(|(_, v)| v.clone());
            comparar_texto(a, valor)
        }
        Alvo::Corpo => comparar_texto(a, Some(String::from_utf8_lossy(&r.corpo).into_owned())),
        Alvo::Json(caminho) => match json {
            None => (false, "a resposta não é JSON".into()),
            Some(raiz) => match no_caminho(raiz, caminho) {
                None => (
                    a.operador == Operador::Diferente,
                    format!("{caminho} não existe"),
                ),
                Some(v) => comparar_json(a, v),
            },
        },
    };
    ResultadoAssercao {
        assercao: a.texto.clone(),
        passou,
        detalhe,
    }
}

// Compara um valor de texto (header)
fn comparar_texto(a: &Assercao, valor: Option<String>) -> (bool, String) {
    let Some(v) = valor else {
        return (a.operador == Operador::Diferente, "header ausente".into());
    };
    let esperado = sem_aspas(&a.valor);
    let ok = match a.operador {
        Operador::Igual => v == esperado,
        Operador::Diferente => v != esperado,
        Operador::Contem => v.to_lowercase().contains(&esperado.to_lowercase()),
        Operador::Existe => true,
        Operador::Menor => v
            .trim()
            .parse::<f64>()
            .ok()
            .zip(esperado.parse::<f64>().ok())
            .is_some_and(|(x, y)| x < y),
    };
    (
        ok,
        format!(
            "veio {}",
            crate::compartilhado::texto::valor(&cortar(&v, 120))
        ),
    )
}

// Compara um valor JSON (o esperado em JSON se der: 7, true, "x"; senão texto)
fn comparar_json(a: &Assercao, v: &Value) -> (bool, String) {
    let veio = format!("veio {}", cortar(&v.to_string(), 120));
    let esperado_json: Option<Value> = serde_json::from_str(&a.valor).ok();
    let texto_esperado = sem_aspas(&a.valor).to_string();
    let igual = || match &esperado_json {
        Some(e) => e == v || (v.is_string() && como_texto(v) == texto_esperado),
        None => como_texto(v) == texto_esperado,
    };
    let ok = match a.operador {
        Operador::Igual => igual(),
        Operador::Diferente => !igual(),
        // A chave existe, mesmo com null
        Operador::Existe => true,
        Operador::Menor => v
            .as_f64()
            .zip(a.valor.parse::<f64>().ok())
            .is_some_and(|(x, y)| x < y),
        Operador::Contem => match v {
            Value::Array(itens) => itens.iter().any(|i| match &esperado_json {
                Some(e) => i == e,
                None => como_texto(i) == texto_esperado,
            }),
            Value::Object(o) => o.contains_key(&texto_esperado),
            outro => como_texto(outro)
                .to_lowercase()
                .contains(&texto_esperado.to_lowercase()),
        },
    };
    (ok, veio)
}

// Corta um texto longo para o relatório
fn cortar(t: &str, max: usize) -> String {
    if t.chars().count() <= max {
        t.into()
    } else {
        format!("{}…", t.chars().take(max).collect::<String>())
    }
}

// Roda o plano numa cópia do banco (as variáveis de um passo valem nos seguintes) e avisa a tela
pub fn executar(
    mut banco: Banco,
    dono: String,
    nome: String,
    plano: Plano,
    passos: Vec<PassoPronto>,
    parar: Arc<AtomicBool>,
    eventos: Sender<Evento>,
    prazo: Duration,
) {
    let inicio = Instant::now();
    let mut gravacoes = Vec::new();
    let mut resultados = Vec::new();
    let mut interrompido = false;
    let mut parado_em = None;
    let mut parou_na_falha = false;
    let mut definicoes = Vec::new();
    'iteracoes: for iteracao in 1..=plano.repetir {
        for d in &plano.definicoes {
            let valor = montagem::escopo(&banco, &dono).aplicar(&d.valor);
            let onde = gravar(&mut banco, &dono, &d.variavel, &valor, d.escopo);
            let g = Gravacao {
                variavel: d.variavel.clone(),
                valor,
                escopo: d.escopo,
                onde,
            };
            if iteracao == 1 {
                definicoes.push(g.clone());
            }
            gravacoes.push(g);
        }
        if iteracao == 1 && !definicoes.is_empty() {
            let _ = eventos.send(Evento::Definicoes(definicoes.clone()));
        }
        for (i, pronto) in passos.iter().enumerate() {
            if parar.load(Ordering::SeqCst) {
                interrompido = true;
                break 'iteracoes;
            }
            if (iteracao > 1 || i > 0)
                && !plano.intervalo.is_zero()
                && esperar(plano.intervalo, &parar)
            {
                interrompido = true;
                break 'iteracoes;
            }
            // Parar no meio do envio: o passo é abandonado (a resposta, se vier, é ignorada)
            let Some(resultado) = rodar_passo(
                &mut banco,
                &dono,
                iteracao,
                pronto,
                prazo,
                &mut gravacoes,
                &parar,
            ) else {
                interrompido = true;
                parado_em = Some(pronto.passo.requisicao.clone());
                break 'iteracoes;
            };
            let falhou = !resultado.passou;
            let _ = eventos.send(Evento::Passo(resultado.clone()));
            resultados.push(resultado);
            if falhou && plano.parar_na_falha {
                parou_na_falha = true;
                break 'iteracoes;
            }
        }
    }
    let assercoes = resultados.iter().map(|r| r.assercoes.len()).sum();
    let falhas_assercao = resultados
        .iter()
        .map(|r| r.assercoes.iter().filter(|a| !a.passou).count())
        .sum();
    let relatorio = Relatorio {
        runner: nome,
        inicio: crate::compartilhado::datas::agora_iso(),
        duracao_ms: inicio.elapsed().as_millis(),
        repeticoes: plano.repetir,
        passos_executados: resultados.len(),
        passos_com_falha: resultados.iter().filter(|r| !r.passou).count(),
        assercoes,
        assercoes_com_falha: falhas_assercao,
        interrompido,
        parado_em,
        parou_na_falha,
        passos_nao_executados: (passos.len() * plano.repetir as usize)
            .saturating_sub(resultados.len()),
        definicoes,
        resultados,
    };
    let _ = eventos.send(Evento::Fim(relatorio, gravacoes));
}

// Envia numa thread e espera em fatias: o Parar solta o passo na hora (None), como o
// Cancelar da requisição; a thread termina sozinha no prazo e a resposta é descartada
fn enviar_cancelavel(
    pedido: montagem::Pedido,
    prazo: Duration,
    parar: &AtomicBool,
) -> Option<Result<Resposta, String>> {
    let (tx, rx) = std::sync::mpsc::channel();
    // O Parar também corta o download do corpo na thread do envio
    let cancelar = std::sync::Arc::new(AtomicBool::new(false));
    let sinal = cancelar.clone();
    std::thread::spawn(move || {
        let _ = tx.send(envio::enviar_cancelavel(&pedido, prazo, &sinal));
    });
    loop {
        match rx.recv_timeout(Duration::from_millis(50)) {
            Ok(r) => return Some(r),
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                return Some(Err("o envio parou sem resposta".into()));
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                if parar.load(Ordering::SeqCst) {
                    cancelar.store(true, Ordering::SeqCst);
                    return None;
                }
            }
        }
    }
}

// Espera o intervalo em fatias (o Parar responde logo); true se mandaram parar
fn esperar(total: Duration, parar: &AtomicBool) -> bool {
    let fim = Instant::now() + total;
    while Instant::now() < fim {
        if parar.load(Ordering::SeqCst) {
            return true;
        }
        std::thread::sleep(
            Duration::from_millis(50).min(fim.saturating_duration_since(Instant::now())),
        );
    }
    false
}

// Um passo: definições, envio, asserções e extrações
fn rodar_passo(
    banco: &mut Banco,
    dono: &str,
    iteracao: u32,
    pronto: &PassoPronto,
    prazo: Duration,
    gravacoes: &mut Vec<Gravacao>,
    parar: &AtomicBool,
) -> Option<ResultadoPasso> {
    let p = &pronto.passo;
    let mut resultado = ResultadoPasso {
        iteracao,
        passo: p.requisicao.clone(),
        metodo: String::new(),
        url: String::new(),
        status: None,
        tempo_ms: None,
        tempo_us: None,
        erro: None,
        assercoes: Vec::new(),
        gravacoes: Vec::new(),
        avisos: Vec::new(),
        passou: false,
    };
    for d in &p.definicoes {
        let valor = montagem::escopo(banco, &pronto.id).aplicar(&d.valor);
        let onde = gravar(banco, dono, &d.variavel, &valor, d.escopo);
        let g = Gravacao {
            variavel: d.variavel.clone(),
            valor,
            escopo: d.escopo,
            onde,
        };
        resultado.gravacoes.push(g.clone());
        gravacoes.push(g);
    }
    let Some(requisicao) =
        modelo::achar(&banco.collection, &pronto.id).and_then(|n| n.request.clone())
    else {
        resultado.erro = Some("a requisição não existe mais".into());
        return Some(resultado);
    };
    if requisicao.method.eq_ignore_ascii_case("WS") {
        resultado.erro = Some("o Runner não roda WebSocket".into());
        return Some(resultado);
    }
    let pedido = match montagem::montar(banco, &pronto.id, &requisicao) {
        Ok(p) => p,
        Err(e) => {
            resultado.erro = Some(format!("não enviado: {e}"));
            return Some(resultado);
        }
    };
    resultado.metodo = pedido.metodo.clone();
    resultado.url = pedido.url.clone();
    if !pedido.sem_valor.is_empty() {
        resultado
            .avisos
            .push(format!("sem valor: {}", pedido.sem_valor.join(", ")));
    }
    let resposta = match enviar_cancelavel(pedido, prazo, parar)? {
        Ok(r) => r,
        Err(e) => {
            resultado.erro = Some(e);
            return Some(resultado);
        }
    };
    resultado.status = Some(resposta.status);
    resultado.tempo_ms = Some(resposta.tempo_ms);
    resultado.tempo_us = Some(resposta.tempo_us);
    let json: Option<Value> = serde_json::from_slice(&resposta.corpo).ok();
    resultado.assercoes = p
        .assercoes
        .iter()
        .map(|a| conferir(a, &resposta, json.as_ref()))
        .collect();
    for e in &p.extracoes {
        let valor = match &e.origem {
            Origem::Status => Some(resposta.status.to_string()),
            Origem::Header(nome) => resposta
                .headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(nome))
                .map(|(_, v)| v.clone()),
            Origem::Json(caminho) => json
                .as_ref()
                .and_then(|j| no_caminho(j, caminho))
                .map(como_texto),
        };
        match valor {
            Some(v) => {
                let onde = gravar(banco, dono, &e.variavel, &v, e.escopo);
                let g = Gravacao {
                    variavel: e.variavel.clone(),
                    valor: v,
                    escopo: e.escopo,
                    onde,
                };
                resultado.gravacoes.push(g.clone());
                gravacoes.push(g);
            }
            None => resultado.avisos.push(format!(
                "{}: nada para extrair ({})",
                e.variavel,
                descrever_origem(&e.origem)
            )),
        }
    }
    resultado.passou = resultado.assercoes.iter().all(|a| a.passou);
    // 4xx/5xx sem "espera status": falha (como na tela da requisição), dizendo como aceitar
    let confere_status = p.assercoes.iter().any(|a| a.alvo == Alvo::Status);
    if resposta.status >= 400 && !confere_status {
        resultado.passou = false;
        resultado.avisos.push(format!(
            "status {} sem \"espera status\": conta como falha (escreva espera status = {} se for o esperado)",
            resposta.status, resposta.status
        ));
    }
    Some(resultado)
}

// "json $.token", "header X", "status"
fn descrever_origem(o: &Origem) -> String {
    match o {
        Origem::Json(c) => format!("json {c}"),
        Origem::Header(h) => format!("header {h}"),
        Origem::Status => "status".into(),
    }
}
// #endregion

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
            super::exibicao::tempo(r.tempo_us.unwrap_or(0))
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

// #region Conversão de scripts
/// O que a conversão de um script antigo produziu.
#[derive(Debug, Default, PartialEq)]
pub struct Conversao {
    /// Linhas do Runner (definir, extrações, asserções).
    pub linhas: Vec<String>,
    /// As linhas do script que não viraram passo (vão como comentário).
    pub nao_convertidas: Vec<String>,
}

// Converte os casos simples de um script do Postman/AuraFetch em linhas do Runner
pub fn converter_script(codigo: &str) -> Conversao {
    let mut c = Conversao::default();
    let mut apelidos: Vec<String> = Vec::new();
    for bruta in codigo.lines() {
        let linha = bruta.trim().trim_end_matches(';').trim();
        if linha.is_empty()
            || linha.starts_with("//")
            || linha == "});"
            || linha == "})"
            || linha == "}"
        {
            continue;
        }
        // pm.test("nome", function () {  → só o invólucro
        if (linha.starts_with("pm.test(") || linha.starts_with("test("))
            && (linha.ends_with('{') || linha.ends_with("=> {"))
        {
            continue;
        }
        // const dados = pm.response.json()
        if let Some(nome) = apelido_de_json(linha) {
            apelidos.push(nome);
            continue;
        }
        match converter_linha(linha, &apelidos) {
            Some(l) => c.linhas.push(l),
            None => c.nao_convertidas.push(bruta.trim().to_string()),
        }
    }
    c
}

// "const x = pm.response.json()" → Some("x")
fn apelido_de_json(linha: &str) -> Option<String> {
    let resto = ["const ", "let ", "var "]
        .iter()
        .find_map(|p| linha.strip_prefix(p))?;
    let (nome, valor) = resto.split_once('=')?;
    let valor = valor.trim();
    (valor == "pm.response.json()" || valor == "JSON.parse(responseBody)")
        .then(|| nome.trim().to_string())
}

// Uma linha do script → uma linha do Runner (None se não for um caso simples)
fn converter_linha(linha: &str, apelidos: &[String]) -> Option<String> {
    let alvos = [
        ("pm.environment.set(", "ambiente"),
        ("pm.globals.set(", "global"),
        ("pm.collectionVariables.set(", "ambiente"),
        ("pm.variables.set(", "ambiente"),
        ("aurafetch.setEnv(", "ambiente"),
        ("aurafetch.setGlobal(", "global"),
        ("aurafetch.setVar(", "ambiente"),
    ];
    for (prefixo, escopo) in alvos {
        if let Some(args) = linha
            .strip_prefix(prefixo)
            .and_then(|r| r.strip_suffix(')'))
        {
            let (nome, valor) = dividir_args(args)?;
            let nome = literal_texto(&nome)?;
            if let Some(origem) = origem_js(&valor, apelidos) {
                return Some(format!("{nome} = {origem} -> {escopo}"));
            }
            let lit = literal_valor(&valor)?;
            return Some(format!("definir {nome} = {lit} -> {escopo}"));
        }
    }
    // pm.response.to.have.status(200)
    if let Some(s) = linha
        .strip_prefix("pm.response.to.have.status(")
        .and_then(|r| r.strip_suffix(')'))
    {
        return s
            .trim()
            .parse::<u16>()
            .ok()
            .map(|n| format!("espera status = {n}"));
    }
    // pm.expect(X).to.equal(Y) / .to.eql(Y) / .to.include(Y) / .to.be.below(Y) / .to.exist
    let dentro = linha
        .strip_prefix("pm.expect(")
        .or_else(|| linha.strip_prefix("expect("))?;
    let (x, cauda) = fechar_parenteses(dentro)?;
    let x = x.trim();
    let (op, y) = if let Some(y) = cauda
        .strip_prefix(".to.equal(")
        .or(cauda.strip_prefix(".to.eql("))
        .or(cauda.strip_prefix(".to.be.equal("))
        .and_then(|r| r.strip_suffix(')'))
    {
        ("=", y.trim())
    } else if let Some(y) = cauda
        .strip_prefix(".to.not.equal(")
        .or(cauda.strip_prefix(".to.not.eql("))
        .and_then(|r| r.strip_suffix(')'))
    {
        ("!=", y.trim())
    } else if let Some(y) = cauda
        .strip_prefix(".to.include(")
        .or(cauda.strip_prefix(".to.contain("))
        .and_then(|r| r.strip_suffix(')'))
    {
        ("contém", y.trim())
    } else if let Some(y) = cauda
        .strip_prefix(".to.be.below(")
        .or(cauda.strip_prefix(".to.be.lessThan("))
        .and_then(|r| r.strip_suffix(')'))
    {
        ("<", y.trim())
    } else if cauda == ".to.exist" || cauda == ".to.be.ok" {
        ("existe", "")
    } else {
        return None;
    };
    let valor = if op == "existe" {
        String::new()
    } else {
        literal_valor(y)?
    };
    match x {
        "pm.response.code" | "pm.response.status" | "responseCode.code" => {
            let n: u16 = valor.parse().ok()?;
            Some(format!("espera status {op} {n}"))
        }
        "pm.response.responseTime" | "responseTime" if op == "<" => {
            Some(format!("espera tempo < {valor}ms"))
        }
        _ => {
            let origem = origem_js(x, apelidos)?;
            let resto = if op == "existe" {
                "existe".to_string()
            } else {
                format!("{op} {valor}")
            };
            Some(format!("espera {origem} {resto}"))
        }
    }
}

// pm.response.json().a.b / dados.a / pm.response.headers.get("X") / pm.response.code → origem do Runner
fn origem_js(expr: &str, apelidos: &[String]) -> Option<String> {
    let e = expr.trim();
    if e == "pm.response.code" || e == "pm.response.status" {
        return Some("status".into());
    }
    if e == "pm.response.text()" || e == "responseBody" {
        return Some("corpo".into());
    }
    if let Some(h) = e
        .strip_prefix("pm.response.headers.get(")
        .and_then(|r| r.strip_suffix(')'))
    {
        return Some(format!("header {}", literal_texto(h)?));
    }
    let cauda = e.strip_prefix("pm.response.json()").or_else(|| {
        apelidos.iter().find_map(|a| {
            e.strip_prefix(a.as_str())
                .filter(|r| r.is_empty() || r.starts_with(['.', '[']))
        })
    })?;
    let caminho = format!("${}", cauda.replace("[\"", "['").replace("\"]", "']"));
    partes(&caminho).ok()?;
    Some(format!("json {caminho}"))
}

// Divide "a, b" no primeiro nível (respeita aspas e parênteses)
fn dividir_args(args: &str) -> Option<(String, String)> {
    let mut nivel = 0i32;
    let mut aspas: Option<char> = None;
    for (i, ch) in args.char_indices() {
        match (aspas, ch) {
            (Some(q), c) if c == q => aspas = None,
            (Some(_), _) => {}
            (None, '"' | '\'' | '`') => aspas = Some(ch),
            (None, '(' | '[' | '{') => nivel += 1,
            (None, ')' | ']' | '}') => nivel -= 1,
            (None, ',') if nivel == 0 => {
                return Some((args[..i].trim().into(), args[i + 1..].trim().into()));
            }
            _ => {}
        }
    }
    None
}

// "(x).to…" → ("x", ".to…") a partir do texto logo depois do "("
fn fechar_parenteses(texto: &str) -> Option<(&str, &str)> {
    let mut nivel = 1i32;
    let mut aspas: Option<char> = None;
    for (i, ch) in texto.char_indices() {
        match (aspas, ch) {
            (Some(q), c) if c == q => aspas = None,
            (Some(_), _) => {}
            (None, '"' | '\'' | '`') => aspas = Some(ch),
            (None, '(') => nivel += 1,
            (None, ')') => {
                nivel -= 1;
                if nivel == 0 {
                    return Some((&texto[..i], &texto[i + 1..]));
                }
            }
            _ => {}
        }
    }
    None
}

// 'x' ou "x" → x (só literal de texto simples, sem ${})
fn literal_texto(t: &str) -> Option<String> {
    let t = t.trim();
    let s = sem_aspas(t);
    (s.len() + 2 == t.len() && !s.contains("${") && nome_valido(s)).then(|| s.to_string())
}

// Literal JS (texto, número, booleano) → valor do Runner
fn literal_valor(t: &str) -> Option<String> {
    let t = t.trim();
    if t == "true" || t == "false" || t == "null" || t.parse::<f64>().is_ok() {
        return Some(t.into());
    }
    let s = sem_aspas(t);
    (s.len() + 2 == t.len() && !s.contains("${") && !s.contains('\n')).then(|| format!("\"{s}\""))
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;

    // "espera status 200" (sem =) diz o que falta e mostra a linha certa
    #[test]
    fn assercao_sem_operador_mostra_a_correcao() {
        let erros = analisar("passo Login\n  espera status 200").unwrap_err();
        assert!(
            erros
                .iter()
                .any(|e| e.contains("falta o operador") && e.contains("espera status = 200")),
            "{erros:?}"
        );
    }

    #[test]
    fn le_o_texto_e_aponta_erros() {
        let plano = analisar("repetir 3\nintervalo 1,5s\ncontinuar\ndefinir u = admin -> global\n\npasso Login\n  token = json $.token\n  espera status = 200\n  espera json data.items[0].id = 7\n  espera tempo < 800ms\n  espera header Content-Type contém json").unwrap();
        assert_eq!(plano.repetir, 3);
        assert_eq!(plano.intervalo, Duration::from_millis(1500));
        assert!(!plano.parar_na_falha);
        assert_eq!(plano.definicoes[0].escopo, Escopo::Global);
        let p = &plano.passos[0];
        assert_eq!(
            p.extracoes[0],
            Extracao {
                variavel: "token".into(),
                origem: Origem::Json("$.token".into()),
                escopo: Escopo::Ambiente
            }
        );
        assert_eq!(p.assercoes.len(), 4);
        let erros = analisar("espera status = 200\npasso\npasso X\n  espera tempo = 3\n  x = json\n  y = foo -> lugar\nrepetir 0\nbla").unwrap_err();
        assert_eq!(erros.len(), 7, "{erros:?}");
        assert!(erros[0].starts_with("Linha 1: a asserção precisa vir dentro de um passo"));
        assert!(analisar("").unwrap_err()[0].contains("não tem passos"));
    }

    #[test]
    fn caminho_json() {
        let v: Value =
            serde_json::json!({"data": {"items": [{"id": 7, "nome": "a b"}]}, "token": "t"});
        assert_eq!(no_caminho(&v, "$.token"), Some(&serde_json::json!("t")));
        assert_eq!(
            no_caminho(&v, "data.items[0].id"),
            Some(&serde_json::json!(7))
        );
        assert_eq!(
            no_caminho(&v, "$['data']['items'][0]['nome']"),
            Some(&serde_json::json!("a b"))
        );
        assert_eq!(no_caminho(&v, "data.items[3]"), None);
        assert!(partes("a[0").is_err());
    }

    #[test]
    fn converte_scripts_simples() {
        let c = converter_script(
            "pm.test(\"ok\", function () {\n    pm.expect(pm.response.code).to.equal(200);\n});\nconst d = pm.response.json();\npm.environment.set(\"token\", d.token);\npm.globals.set('id', pm.response.json().data.items[0].id);\npm.environment.set(\"fixo\", \"abc\");\npm.response.to.have.status(201);\npm.expect(pm.response.json().nome).to.include('Ana');\npm.expect(pm.response.responseTime).to.be.below(500);\nconsole.log(pm.response.text());\nif (x) { postman.setNextRequest(null) }",
        );
        assert_eq!(
            c.linhas,
            [
                "espera status = 200",
                "token = json $.token -> ambiente",
                "id = json $.data.items[0].id -> global",
                "definir fixo = \"abc\" -> ambiente",
                "espera status = 201",
                "espera json $.nome contém \"Ana\"",
                "espera tempo < 500ms",
            ]
        );
        assert_eq!(c.nao_convertidas.len(), 2);
        // O que converteu volta a ler sem erro
        let texto = format!("passo X\n{}", c.linhas.join("\n"));
        assert!(analisar(&texto).is_ok(), "{:?}", analisar(&texto));
    }

    #[test]
    fn grava_e_compara() {
        let r = Resposta {
            status: 200,
            status_texto: "OK".into(),
            tempo_ms: 30,
            tempo_us: 30_000,
            headers: vec![("Content-Type".into(), "application/json".into())],
            content_type: "application/json".into(),
            corpo: br#"{"n": 7, "s": "Ana Maria", "l": [1, 2]}"#.to_vec(),
            tipo: "json",
            cortado: false,
        };
        let j: Value = serde_json::from_slice(&r.corpo).unwrap();
        let caso = |linha: &str| {
            let a = assercao(linha.strip_prefix("espera ").unwrap(), linha).unwrap();
            conferir(&a, &r, Some(&j)).passou
        };
        assert!(caso("espera status = 200"));
        assert!(!caso("espera status != 200"));
        assert!(caso("espera json $.n = 7"));
        assert!(caso("espera json $.s = \"Ana Maria\""));
        assert!(caso("espera json $.s contém maria"));
        assert!(caso("espera json $.l contém 2"));
        assert!(caso("espera json $.n < 8"));
        assert!(!caso("espera json $.x existe"));
        assert!(caso("espera header content-type contém JSON"));
        assert!(caso("espera tempo < 1s"));
        assert!(!caso("espera tempo < 10ms"));
    }

    #[test]
    fn ajustes_da_r14() {
        // existe com null passa (a chave existe); corpo como texto
        let r = Resposta {
            status: 200,
            status_texto: "OK".into(),
            tempo_ms: 1,
            tempo_us: 1_000,
            headers: vec![],
            content_type: "application/json".into(),
            corpo: br#"{"user": {"nulo": null}, "msg": "tudo ok"}"#.to_vec(),
            tipo: "json",
            cortado: false,
        };
        let j: Value = serde_json::from_slice(&r.corpo).unwrap();
        let caso = |linha: &str| {
            let a = assercao(linha.strip_prefix("espera ").unwrap(), linha).unwrap();
            conferir(&a, &r, Some(&j)).passou
        };
        assert!(caso("espera json $.user.nulo existe"));
        assert!(!caso("espera json $.user.outro existe"));
        assert!(caso("espera corpo contém tudo ok"));
        // $.. recusado com mensagem; comentário no fim do passo; [n] para nomes repetidos
        let e = analisar("passo A\n  x = json $..token -> ambiente").unwrap_err();
        assert!(
            e[0].contains("descida recursiva ($..) não é suportada"),
            "{e:?}"
        );
        let p = analisar("passo Login   # entra\npasso Login [2]").unwrap();
        assert_eq!(p.passos[0].requisicao, "Login");
        assert_eq!(com_indice(&p.passos[1].requisicao), ("Login", Some(2)));
        // Marcas de direção à mostra no relatório
        assert_eq!(sem_controles("a\u{202E}b"), "a<U+202E>b");
        // pm.response.text() vira corpo
        let c = converter_script("pm.expect(pm.response.text()).to.include(\"ok\");");
        assert_eq!(c.linhas, vec!["espera corpo contém \"ok\"".to_string()]);
    }

    #[test]
    fn nomes_repetidos_tem_referencia_unica() {
        use crate::modulos::http::modelo::{self, Banco};
        let mut pasta = modelo::nova_pasta("Fluxo");
        pasta.children = Some(vec![
            modelo::nova_requisicao("Login"),
            modelo::nova_requisicao("Login"),
            modelo::nova_requisicao("Perfil"),
        ]);
        let id = pasta.id.clone();
        let banco = Banco {
            collection: vec![pasta],
            globals: Vec::new(),
        };
        let nomes = nomes_de_requisicoes(&banco, &id);
        assert_eq!(nomes, vec!["Login [1]", "Login [2]", "Perfil"]);
        // Cada nome do combo acha exatamente uma requisição
        let texto: String = nomes.iter().map(|n| format!("passo {n}\n")).collect();
        let prontos = preparar(&banco, &id, &analisar(&texto).unwrap()).unwrap();
        assert_eq!(prontos.len(), 3);
        assert_ne!(prontos[0].id, prontos[1].id);
        let erro = preparar(&banco, &id, &analisar("passo Login").unwrap()).unwrap_err();
        assert!(
            erro[0].contains("diga qual, como \"Login [2]\""),
            "{erro:?}"
        );
        let erro = preparar(&banco, &id, &analisar("passo Login [3]").unwrap()).unwrap_err();
        assert!(erro[0].contains("[3] não existe"), "{erro:?}");
    }
}
