//! Roda suítes: o preparo (antes), os casos em ordem (as extrações de um valem para os
//! seguintes), a limpeza (depois, mesmo com falha). Várias suítes podem rodar em paralelo;
//! dentro da suíte a ordem é a do arquivo, porque um caso pode depender do anterior.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::assercoes::{self, Verificacao};
use super::snapshot;
use super::suite::{Caso, Suite};
use super::variaveis::{self, Variaveis};
use crate::modulos::http::envio::{self, Resposta};
use crate::modulos::http::montagem;
use crate::modulos::http::runner::no_caminho;

// #region Tipos
/// Como rodar.
#[derive(Clone, Default)]
pub struct Opcoes {
    pub ambiente: Option<String>,
    /// Quantas suítes ao mesmo tempo (0 ou 1: uma de cada vez).
    pub paralelo: usize,
    /// Para tudo na primeira falha.
    pub parar_na_falha: bool,
    /// Regrava os snapshots que diferem (aceitar).
    pub atualizar_snapshots: bool,
    /// Só os casos com este nome (o preparo e a limpeza rodam sempre).
    pub so_caso: Option<String>,
    pub cancelar: Arc<AtomicBool>,
    /// Ctrl+C no terminal: não começa caso novo, mas a limpeza (depois) roda.
    pub interromper: Arc<AtomicBool>,
}

/// Uma suíte para rodar: o conteúdo e o arquivo (a pasta dos snapshots).
#[derive(Clone)]
pub struct Entrada {
    pub suite: Suite,
    pub arquivo: Option<PathBuf>,
}

/// O que foi enviado (com os segredos mascarados).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PedidoFeito {
    pub metodo: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub corpo: String,
}

/// O que voltou (o corpo até 256 KB, com os segredos mascarados).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RespostaFeita {
    pub status: u16,
    pub tempo_ms: u128,
    pub headers: Vec<(String, String)>,
    pub corpo: String,
    pub cortado: bool,
}

/// O resultado de um caso.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ResultadoCaso {
    pub nome: String,
    /// antes, caso ou depois.
    pub fase: String,
    pub passou: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pulado: Option<String>,
    /// Erro antes de haver resposta (rede, variável sem valor…).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub erro: Option<String>,
    pub verificacoes: Vec<Verificacao>,
    pub pedido: PedidoFeito,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resposta: Option<RespostaFeita>,
    /// As variáveis extraídas (nome → valor, segredos mascarados).
    pub extraidas: Vec<(String, String)>,
    pub duracao_ms: u128,
}

/// O resultado de uma suíte.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ResultadoSuite {
    pub nome: String,
    pub arquivo: String,
    pub ambiente: String,
    pub casos: Vec<ResultadoCaso>,
    /// Erro da suíte inteira (ambiente inexistente, segredo faltando).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub erro: Option<String>,
    pub duracao_ms: u128,
    /// Avisos que não reprovam (segredo curto demais para mascarar no texto livre…).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub avisos: Vec<String>,
}

/// Uma execução completa (o que vai para o histórico e os relatórios).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Execucao {
    /// Quando começou (RFC 3339, horário local).
    pub inicio: String,
    pub ambiente: String,
    pub suites: Vec<ResultadoSuite>,
    pub duracao_ms: u128,
    pub cancelada: bool,
}

/// Os números de uma execução.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct Totais {
    pub casos: usize,
    pub passaram: usize,
    pub falharam: usize,
    pub pulados: usize,
    pub verificacoes: usize,
    pub verificacoes_falhas: usize,
    /// Preparo (antes) ou limpeza (depois) que falharam: não são casos, mas reprovam a execução.
    pub preparo_falhas: usize,
}

/// Maior corpo guardado no resultado (o resto é cortado, avisando).
pub const LIMITE_CORPO: usize = 256 * 1024;
// #endregion

// #region Execução
impl ResultadoCaso {
    // Não houve resposta (rede, prazo, variável sem valor): no JUnit é <error>, não <failure>
    pub fn erro_sem_resposta(&self) -> bool {
        self.erro.is_some() && self.resposta.is_none()
    }
}

// Roda as suítes; `ao_terminar_caso` é chamado a cada caso (para a tela andar)
pub fn rodar(
    entradas: Vec<Entrada>,
    opcoes: &Opcoes,
    ler_segredo: &(dyn Fn(&str) -> Result<Option<String>, String> + Sync),
    ao_terminar_caso: &(dyn Fn(&str, &ResultadoCaso) + Sync),
) -> Execucao {
    let inicio = Instant::now();
    let parou = AtomicBool::new(false);
    let quantas = opcoes.paralelo.max(1).min(entradas.len().max(1));
    let mut suites: Vec<Option<ResultadoSuite>> = vec![None; entradas.len()];
    if quantas <= 1 {
        for (i, e) in entradas.iter().enumerate() {
            if parando(opcoes) || parou.load(Ordering::Relaxed) {
                break;
            }
            suites[i] = Some(rodar_suite(
                e,
                opcoes,
                ler_segredo,
                ao_terminar_caso,
                &parou,
            ));
        }
    } else {
        let proxima = std::sync::atomic::AtomicUsize::new(0);
        let saida = std::sync::Mutex::new(&mut suites);
        std::thread::scope(|s| {
            for _ in 0..quantas {
                s.spawn(|| {
                    loop {
                        let i = proxima.fetch_add(1, Ordering::SeqCst);
                        if i >= entradas.len() || parando(opcoes) || parou.load(Ordering::Relaxed) {
                            break;
                        }
                        let r = rodar_suite(
                            &entradas[i],
                            opcoes,
                            ler_segredo,
                            ao_terminar_caso,
                            &parou,
                        );
                        if let Ok(mut lista) = saida.lock() {
                            lista[i] = Some(r);
                        }
                    }
                });
            }
        });
    }
    Execucao {
        inicio: chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false),
        ambiente: opcoes.ambiente.clone().unwrap_or_default(),
        suites: suites.into_iter().flatten().collect(),
        duracao_ms: inicio.elapsed().as_millis(),
        cancelada: parando(opcoes),
    }
}

// Uma suíte: variáveis, antes, casos e depois
fn rodar_suite(
    entrada: &Entrada,
    opcoes: &Opcoes,
    ler_segredo: &(dyn Fn(&str) -> Result<Option<String>, String> + Sync),
    ao_terminar_caso: &(dyn Fn(&str, &ResultadoCaso) + Sync),
    parou: &AtomicBool,
) -> ResultadoSuite {
    let inicio = Instant::now();
    let suite = &entrada.suite;
    let mut r = ResultadoSuite {
        nome: suite.nome.clone(),
        arquivo: entrada
            .arquivo
            .as_ref()
            .map(|a| a.display().to_string())
            .unwrap_or_default(),
        ambiente: opcoes.ambiente.clone().unwrap_or_default(),
        ..Default::default()
    };
    let mut vars = match variaveis::do_ambiente(suite, opcoes.ambiente.as_deref(), ler_segredo) {
        Ok(v) => v,
        Err(e) => {
            r.erro = Some(e);
            if opcoes.parar_na_falha {
                parou.store(true, Ordering::Relaxed);
            }
            return r;
        }
    };
    let pasta = entrada
        .arquivo
        .as_deref()
        .and_then(Path::parent)
        .map(Path::to_path_buf);
    let contexto = Contexto {
        suite: &suite.nome,
        pasta: pasta.as_deref(),
        opcoes,
    };
    let mut preparo_ok = true;
    for caso in &suite.antes {
        let c = rodar_caso(caso, "antes", &mut vars, &contexto);
        preparo_ok &= c.passou || c.pulado.is_some();
        ao_terminar_caso(&suite.nome, &c);
        r.casos.push(c);
        if !preparo_ok || parando(opcoes) {
            break;
        }
    }
    for caso in &suite.casos {
        if opcoes.so_caso.as_deref().is_some_and(|n| n != caso.nome) {
            continue;
        }
        let c = if !preparo_ok {
            pulado(caso, "o preparo (antes) falhou")
        } else if parando(opcoes) || parou.load(Ordering::Relaxed) {
            pulado(caso, "execução interrompida")
        } else {
            rodar_caso(caso, "caso", &mut vars, &contexto)
        };
        if !c.passou && c.pulado.is_none() && opcoes.parar_na_falha {
            parou.store(true, Ordering::Relaxed);
        }
        ao_terminar_caso(&suite.nome, &c);
        r.casos.push(c);
    }
    // A limpeza roda mesmo com falha (é o que desfaz o que os casos criaram)
    for caso in &suite.depois {
        if cancelado(opcoes) {
            break;
        }
        let c = rodar_caso(caso, "depois", &mut vars, &contexto);
        ao_terminar_caso(&suite.nome, &c);
        r.casos.push(c);
    }
    if !preparo_ok && opcoes.parar_na_falha {
        parou.store(true, Ordering::Relaxed);
    }
    for (nome, tamanho) in vars.curtos() {
        r.avisos.push(format!(
            "o segredo \"{nome}\" tem só {tamanho} caractere(s): ele é mascarado no Authorization, no par usuario:senha do Basic e nos campos com nome de segredo, mas não no texto livre (use um segredo maior)"
        ));
    }
    // Um segredo descoberto depois (token extraído adiante) também some dos casos anteriores
    for c in &mut r.casos {
        limpar_segredos(c, &vars);
    }
    r.duracao_ms = inicio.elapsed().as_millis();
    r
}

/// O que um caso precisa saber da suíte.
struct Contexto<'a> {
    suite: &'a str,
    pasta: Option<&'a Path>,
    opcoes: &'a Opcoes,
}

// A execução foi cancelada pela tela
fn cancelado(o: &Opcoes) -> bool {
    o.cancelar.load(Ordering::Relaxed)
}

// Cancelado ou interrompido (Ctrl+C): não começa caso nem suíte nova
fn parando(o: &Opcoes) -> bool {
    cancelado(o) || o.interromper.load(Ordering::Relaxed)
}

// Um caso marcado como pulado, com o motivo
fn pulado(caso: &Caso, motivo: &str) -> ResultadoCaso {
    ResultadoCaso {
        nome: caso.nome.clone(),
        fase: "caso".into(),
        passou: false,
        pulado: Some(motivo.into()),
        ..Default::default()
    }
}

// Um caso: monta, envia, confere e extrai
// Roda um caso e passa a máscara em tudo o que ele guarda (esperado, obtido, diff, pedido,
// resposta, erro): nenhum segredo sai para o terminal, o JUnit, o HTML ou o histórico
fn rodar_caso(
    caso: &Caso,
    fase: &'static str,
    vars: &mut Variaveis,
    ctx: &Contexto,
) -> ResultadoCaso {
    let mut r = rodar_caso_cru(caso, fase, vars, ctx);
    limpar_segredos(&mut r, vars);
    r
}

// Troca cada segredo conhecido por ••• em todos os textos do resultado
pub fn limpar_segredos(r: &mut ResultadoCaso, vars: &Variaveis) {
    let m = |t: &mut String| {
        let limpo = vars.mascarar(t);
        if limpo != *t {
            *t = limpo;
        }
    };
    for v in &mut r.verificacoes {
        v.esperado = super::mascara::mascarar_campos_json(&v.esperado);
        v.obtido = super::mascara::mascarar_campos_json(&v.obtido);
        m(&mut v.descricao);
        m(&mut v.esperado);
        m(&mut v.obtido);
        v.diff.iter_mut().for_each(m);
    }
    if let Some(e) = &mut r.erro {
        m(e);
    }
    m(&mut r.pedido.url);
    r.pedido.corpo = super::mascara::mascarar_campos_json(&r.pedido.corpo);
    m(&mut r.pedido.corpo);
    for (_, v) in &mut r.pedido.headers {
        m(v);
    }
    if let Some(resp) = &mut r.resposta {
        resp.corpo = super::mascara::mascarar_campos_json(&resp.corpo);
        m(&mut resp.corpo);
        for (_, v) in &mut resp.headers {
            m(v);
        }
    }
    for (_, v) in &mut r.extraidas {
        m(v);
    }
}

// O caso em si (sem a máscara final)
fn rodar_caso_cru(
    caso: &Caso,
    fase: &'static str,
    vars: &mut Variaveis,
    ctx: &Contexto,
) -> ResultadoCaso {
    let inicio = Instant::now();
    let mut r = ResultadoCaso {
        nome: caso.nome.clone(),
        fase: fase.into(),
        ..Default::default()
    };
    if let Some(motivo) = &caso.pular {
        r.pulado = Some(if motivo.trim().is_empty() {
            "pular".into()
        } else {
            motivo.clone()
        });
        return r;
    }
    let pedido = match montar(caso, vars, ctx.pasta) {
        Ok(p) => p,
        Err(e) => {
            r.erro = Some(vars.mascarar(&e));
            return r;
        }
    };
    r.pedido = PedidoFeito {
        metodo: pedido.metodo.clone(),
        url: vars.mascarar(&pedido.url),
        headers: pedido
            .headers
            .iter()
            .map(|(k, v)| (k.clone(), mascarar_header(k, v, vars)))
            .collect(),
        corpo: vars.mascarar(&String::from_utf8_lossy(&pedido.corpo)),
    };
    let prazo = Duration::from_millis(caso.pedido.prazo_ms.unwrap_or(30_000).clamp(100, 600_000));
    let resposta = match enviar(&pedido, prazo, fase, ctx.opcoes) {
        Ok(x) => x,
        Err(e) => {
            r.erro = Some(vars.mascarar(&e));
            r.duracao_ms = inicio.elapsed().as_millis();
            return r;
        }
    };
    // A máscara vale dentro das asserções: todo corte de texto já sai mascarado
    let _mascara = super::mascara::ativar(&vars.segredos);
    r.verificacoes = assercoes::avaliar(&espera_com_variaveis(caso, vars), &resposta);
    if caso.espera.snapshot {
        r.verificacoes.push(conferir_snapshot(caso, &resposta, ctx, vars));
    }
    r.extraidas = extrair(caso, &resposta, vars, &mut r.verificacoes);
    r.resposta = Some(guardar_resposta(&resposta, vars));
    r.passou = r.verificacoes.iter().all(|v| v.passou);
    r.duracao_ms = inicio.elapsed().as_millis();
    r
}

// Envia o pedido; no preparo e nos casos o Ctrl+C (interromper) aborta o pedido em voo, na
// limpeza não (ela precisa terminar); o Cancelar da tela aborta sempre
fn enviar(
    pedido: &montagem::Pedido,
    prazo: Duration,
    fase: &str,
    o: &Opcoes,
) -> Result<Resposta, String> {
    if fase == "depois" {
        return envio::enviar_cancelavel(pedido, prazo, &o.cancelar);
    }
    // O pedido corre numa thread própria; no Ctrl+C o caso desiste dele na hora (a thread
    // termina sozinha no prazo, e o processo sai logo depois da limpeza)
    if parando(o) {
        return Err(envio::CANCELADO.into());
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let p = pedido.clone();
    let cancelar = o.cancelar.clone();
    std::thread::spawn(move || {
        let _ = tx.send(envio::enviar_cancelavel(&p, prazo, &cancelar));
    });
    loop {
        match rx.recv_timeout(Duration::from_millis(25)) {
            Ok(r) => return r,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                return Err("O envio parou sem resposta.".into());
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) if parando(o) => {
                return Err(envio::CANCELADO.into());
            }
            Err(_) => {}
        }
    }
}

// O snapshot do caso (precisa do arquivo da suíte para saber a pasta)
fn conferir_snapshot(caso: &Caso, resposta: &Resposta, ctx: &Contexto, vars: &Variaveis) -> Verificacao {
    let falha = |obtido: &str| Verificacao {
        descricao: "snapshot".into(),
        passou: false,
        esperado: "JSON gravado".into(),
        obtido: obtido.into(),
        diff: Vec::new(),
    };
    let Some(pasta) = ctx.pasta else {
        return falha("a suíte não está num arquivo (salve-a para ter snapshots)");
    };
    let Ok(json) = serde_json::from_slice::<Value>(&resposta.corpo) else {
        return falha("a resposta não é JSON");
    };
    snapshot::conferir(
        &snapshot::arquivo(pasta, ctx.suite, &caso.nome),
        &json,
        ctx.opcoes.atualizar_snapshots,
        &|v| vars.mascarar_json(v),
    )
}
// #endregion

// #region Montagem do pedido
// O pedido com as variáveis aplicadas; variável sem valor é erro (não manda {{x}} ao servidor)
pub fn montar(
    caso: &Caso,
    vars: &Variaveis,
    pasta: Option<&Path>,
) -> Result<montagem::Pedido, String> {
    // Na URL, o valor de cada variável é codificado pelo lugar onde ela está (QA r5)
    let (url_trocada, mut faltando) = url_com_variaveis(caso.pedido.url.trim(), vars);
    let mut aplicar = |t: &str| {
        let (s, f) = vars.aplicar(t);
        faltando.extend(f);
        s
    };
    let mut url = url_trocada;
    if !caso.pedido.query.is_empty() {
        let pares: Vec<(String, String)> = caso
            .pedido
            .query
            .iter()
            .map(|(k, v)| (aplicar(k), aplicar(v)))
            .collect();
        let mut u = url::Url::parse(&url).map_err(|e| format!("URL inválida ({url}): {e}"))?;
        u.query_pairs_mut().extend_pairs(pares);
        url = u.to_string();
    }
    let mut headers: Vec<(String, String)> = caso
        .pedido
        .headers
        .iter()
        .map(|(k, v)| (aplicar(k), aplicar(v)))
        .collect();
    let form = headers.iter().any(|(k, v)| {
        k.eq_ignore_ascii_case("content-type")
            && v.to_ascii_lowercase().contains("x-www-form-urlencoded")
    });
    if !caso.pedido.multipart.is_empty() && caso.pedido.corpo.is_some() {
        return Err("o pedido tem corpo e multipart: use um dos dois.".into());
    }
    let corpo = match &caso.pedido.corpo {
        None | Some(Value::Null) if !caso.pedido.multipart.is_empty() => {
            corpo_multipart(&caso.pedido.multipart, &mut aplicar, pasta, &mut headers)?
        }
        None | Some(Value::Null) => Vec::new(),
        // Form: o valor de cada variável é codificado depois da troca (um "a&b=c" não quebra o form)
        Some(Value::String(s)) if form => {
            let (t, f) = vars.aplicar_codificando(s, &|v: &str| {
                url::form_urlencoded::byte_serialize(v.as_bytes()).collect()
            });
            faltando.extend(f);
            t.into_bytes()
        }
        Some(Value::String(s)) => aplicar(s).into_bytes(),
        Some(outro) => {
            let v = vars.aplicar_json(outro, &mut faltando);
            if !headers
                .iter()
                .any(|(k, _)| k.eq_ignore_ascii_case("content-type"))
            {
                headers.push(("Content-Type".into(), "application/json".into()));
            }
            serde_json::to_vec(&v).map_err(|e| e.to_string())?
        }
    };
    faltando.sort();
    faltando.dedup();
    if !faltando.is_empty() {
        return Err(format!(
            "variável sem valor: {} (defina na suíte, no ambiente ou extraia de um caso anterior)",
            faltando
                .iter()
                .map(|f| format!("{{{{{f}}}}}"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    Ok(montagem::Pedido {
        metodo: caso.pedido.metodo.trim().to_ascii_uppercase(),
        url,
        headers,
        corpo,
        sem_valor: Vec::new(),
        opcoes: Default::default(),
        cookies: None,
    })
}

// Troca as {{variaveis}} da URL codificando o valor pelo lugar: no começo (esquema e host, o
// {{base}}) vai como está; no caminho, tudo menos "/" é codificado; na query, como form
pub fn url_com_variaveis(modelo: &str, vars: &Variaveis) -> (String, Vec<String>) {
    let mut saida = String::new();
    let mut faltando = Vec::new();
    let mut resto = modelo;
    while let Some(i) = resto.find("{{") {
        saida.push_str(&resto[..i]);
        let Some(f) = resto[i..].find("}}") else {
            saida.push_str(&resto[i..]);
            resto = "";
            break;
        };
        let pedaco = &resto[i..i + f + 2];
        let (valor, falta) = vars.aplicar(pedaco);
        if !falta.is_empty() {
            faltando.extend(falta);
            saida.push_str(pedaco);
        } else {
            // Onde está: antes do caminho (sem "://x/" ainda), no caminho, ou depois do "?"
            let depois_do_host = saida
                .find("://")
                .map(|p| saida[p + 3..].contains('/'))
                .unwrap_or(!saida.is_empty());
            if saida.contains('?') {
                saida.extend(url::form_urlencoded::byte_serialize(valor.as_bytes()));
            } else if depois_do_host {
                for parte in valor.split('/').enumerate() {
                    if parte.0 > 0 {
                        saida.push('/');
                    }
                    saida.push_str(&codificar_caminho(parte.1));
                }
            } else {
                saida.push_str(&valor);
            }
        }
        resto = &resto[i + f + 2..];
    }
    saida.push_str(resto);
    (saida, faltando)
}

// Codifica um pedaço do caminho da URL (letras, números e -._~ ficam; o resto vira %XX)
fn codificar_caminho(texto: &str) -> String {
    texto
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

// O corpo multipart/form-data (texto e arquivo), com o Content-Type e a fronteira
fn corpo_multipart(
    campos: &[super::suite::CampoMultipart],
    aplicar: &mut dyn FnMut(&str) -> String,
    pasta: Option<&Path>,
    headers: &mut Vec<(String, String)>,
) -> Result<Vec<u8>, String> {
    let fronteira = format!("----AuraFetch{}", uuid::Uuid::new_v4().simple());
    let mut saida = Vec::new();
    for c in campos {
        let nome = aplicar(&c.nome).replace('"', "%22");
        saida.extend(format!("--{fronteira}\r\n").into_bytes());
        match (&c.valor, &c.arquivo) {
            (_, Some(arquivo)) => {
                let arquivo = aplicar(arquivo);
                if arquivo.trim().is_empty() {
                    return Err(format!("multipart \"{nome}\": falta o arquivo (preencha \"arquivo:\" na suíte)"));
                }
                let caminho = PathBuf::from(arquivo);
                let caminho = match pasta {
                    Some(p) if caminho.is_relative() => p.join(caminho),
                    _ => caminho,
                };
                let bytes = std::fs::read(&caminho).map_err(|e| {
                    format!("multipart \"{nome}\": não li {}: {e}", caminho.display())
                })?;
                let arquivo = caminho
                    .file_name()
                    .map(|n| n.to_string_lossy().replace('"', "%22"))
                    .unwrap_or_default();
                saida.extend(format!("Content-Disposition: form-data; name=\"{nome}\"; filename=\"{arquivo}\"\r\nContent-Type: application/octet-stream\r\n\r\n").into_bytes());
                saida.extend(bytes);
            }
            (valor, None) => {
                saida.extend(
                    format!(
                        "Content-Disposition: form-data; name=\"{nome}\"\r\n\r\n{}",
                        aplicar(valor.as_deref().unwrap_or(""))
                    )
                    .into_bytes(),
                );
            }
        }
        saida.extend(b"\r\n");
    }
    saida.extend(format!("--{fronteira}--\r\n").into_bytes());
    headers.retain(|(k, _)| !k.eq_ignore_ascii_case("content-type"));
    headers.push((
        "Content-Type".into(),
        format!("multipart/form-data; boundary={fronteira}"),
    ));
    Ok(saida)
}

// O esperado também aceita {{variaveis}} ("igual: {{brinco}}"); sem valor fica como está
fn espera_com_variaveis(caso: &Caso, vars: &Variaveis) -> super::suite::Espera {
    let Ok(bruto) = serde_json::to_value(&caso.espera) else {
        return caso.espera.clone();
    };
    let mut faltando = Vec::new();
    serde_json::from_value(vars.aplicar_json(&bruto, &mut faltando))
        .unwrap_or_else(|_| caso.espera.clone())
}

// Authorization/Cookie/chaves vão mascarados por inteiro no relatório
fn mascarar_header(nome: &str, valor: &str, vars: &Variaveis) -> String {
    let n = nome.to_ascii_lowercase();
    // Authorization (qualquer esquema), cookies e headers com nome de segredo: o valor some
    // inteiro, mesmo curto; do Authorization fica só o esquema ("Basic •••")
    if n == "authorization" || n == "proxy-authorization" {
        match valor.trim().split_once(' ') {
            Some((tipo, _))
                if tipo.len() < 16
                    && tipo.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') =>
            {
                format!("{tipo} •••")
            }
            _ => "•••".into(),
        }
    } else if n == "cookie" || n == "set-cookie" || super::variaveis::nome_secreto(&n) {
        "•••".into()
    } else {
        vars.mascarar(valor)
    }
}

// A resposta para o relatório (corpo limitado, segredos mascarados)
fn guardar_resposta(r: &Resposta, vars: &Variaveis) -> RespostaFeita {
    // Máscara no corpo inteiro e só então o corte (um segredo na borda não deixa prefixo)
    let texto = match serde_json::from_slice::<Value>(&r.corpo) {
        Ok(v) => serde_json::to_string_pretty(&v).unwrap_or_default(),
        Err(_) => String::from_utf8_lossy(&r.corpo).to_string(),
    };
    let mut texto = vars.mascarar(&super::mascara::mascarar_campos_json(&texto));
    let cortado = r.cortado || texto.len() > LIMITE_CORPO;
    if texto.len() > LIMITE_CORPO {
        let mut fim = LIMITE_CORPO;
        while !texto.is_char_boundary(fim) {
            fim -= 1;
        }
        texto.truncate(fim);
    }
    RespostaFeita {
        status: r.status,
        tempo_ms: r.tempo_ms,
        headers: r
            .headers
            .iter()
            .map(|(k, v)| (k.clone(), mascarar_header(k, v, vars)))
            .collect(),
        corpo: texto,
        cortado,
    }
}
// #endregion

// #region Extração
// Guarda as variáveis pedidas; o que não existe vira uma verificação falha (o próximo
// caso falharia sem explicar o porquê)
fn extrair(
    caso: &Caso,
    r: &Resposta,
    vars: &mut Variaveis,
    verificacoes: &mut Vec<Verificacao>,
) -> Vec<(String, String)> {
    let json: Option<Value> = serde_json::from_slice(&r.corpo).ok();
    let mut feitas = Vec::new();
    for (nome, de) in &caso.extrair {
        let valor = if de.trim() == "status" {
            Some(r.status.to_string())
        } else if let Some(h) = de.trim().strip_prefix("header:") {
            r.headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(h.trim()))
                .map(|(_, v)| v.clone())
        } else {
            json.as_ref()
                .and_then(|j| no_caminho(j, de))
                .map(|v| match v {
                    Value::String(s) => s.clone(),
                    outro => outro.to_string(),
                })
        };
        match valor {
            Some(v) => {
                // Token, senha e afins nunca aparecem no relatório
                if variaveis::nome_secreto(nome) {
                    vars.segredos.push(v.clone());
                }
                vars.valores.insert(nome.clone(), v.clone());
                feitas.push((nome.clone(), vars.mascarar(&v)));
            }
            None => verificacoes.push(Verificacao {
                descricao: format!("extrair {nome}"),
                passou: false,
                esperado: format!("{de} na resposta"),
                obtido: "(não existe)".into(),
                diff: Vec::new(),
            }),
        }
    }
    feitas
}
// #endregion

// #region Totais
impl Execucao {
    // Conta casos e verificações (o preparo e a limpeza contam)
    pub fn totais(&self) -> Totais {
        let mut t = Totais::default();
        for s in &self.suites {
            if s.erro.is_some() {
                t.casos += 1;
                t.falharam += 1;
            }
            for c in &s.casos {
                t.verificacoes += c.verificacoes.len();
                t.verificacoes_falhas += c.verificacoes.iter().filter(|v| !v.passou).count();
                // Caso que falhou sem asserção vermelha (cancelado, conexão caiu): o pedido conta
                // como uma asserção que falhou (QA r4: "2 de 2 asserções" com o caso cancelado)
                if !c.passou && c.pulado.is_none() && c.verificacoes.iter().all(|v| v.passou) {
                    t.verificacoes += 1;
                    t.verificacoes_falhas += 1;
                }
                // [antes] e [depois] não entram em "N de M casos"
                if c.fase == "antes" || c.fase == "depois" {
                    if !c.passou && c.pulado.is_none() {
                        t.preparo_falhas += 1;
                    }
                    continue;
                }
                t.casos += 1;
                if c.pulado.is_some() {
                    t.pulados += 1;
                } else if c.passou {
                    t.passaram += 1;
                } else {
                    t.falharam += 1;
                }
            }
        }
        t
    }

    // O caso entra em "N de M casos" ([antes] e [depois] não)
    pub fn e_caso(c: &ResultadoCaso) -> bool {
        c.fase != "antes" && c.fase != "depois"
    }

    // Tudo passou (e nada foi cancelado)
    pub fn passou(&self) -> bool {
        let t = self.totais();
        !self.cancelada && t.falharam == 0 && t.preparo_falhas == 0
    }
}
// #endregion
