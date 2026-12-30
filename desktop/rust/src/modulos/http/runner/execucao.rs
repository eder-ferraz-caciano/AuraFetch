#[allow(unused_imports)]
use crate::modulos::http::script_fila::{self, Fase};
use super::*;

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
pub(super) fn requisicoes<'a>(no: &'a No, pai: &str, saida: &mut Vec<(String, &'a No)>) {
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
pub(super) fn com_indice(alvo: &str) -> (&str, Option<usize>) {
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
        None => lista.push(Variavel { description: None,
            id: modelo::novo_id(),
            key: variavel.to_string(),
            value: valor.to_string(),
            secret: false,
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
pub(super) fn conferir(a: &Assercao, r: &Resposta, json: Option<&Value>) -> ResultadoAssercao {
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
pub(super) fn comparar_texto(a: &Assercao, valor: Option<String>) -> (bool, String) {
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
pub(super) fn comparar_json(a: &Assercao, v: &Value) -> (bool, String) {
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
pub(super) fn cortar(t: &str, max: usize) -> String {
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
pub(super) fn enviar_cancelavel(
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
pub(super) fn esperar(total: Duration, parar: &AtomicBool) -> bool {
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
pub(super) fn rodar_passo(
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
    let Some(mut requisicao) =
        modelo::achar(&banco.collection, &pronto.id).and_then(|n| n.request.clone())
    else {
        resultado.erro = Some("a requisição não existe mais".into());
        return Some(resultado);
    };
    // Scripts de antes (ligados no workspace): rodam aqui, como no envio pela tela
    let com_scripts = script_fila::ligados(banco, &pronto.id);
    if com_scripts {
        let antes = resultado.gravacoes.len();
        let r = rodar_scripts_do_passo(banco, &pronto.id, &requisicao, Fase::Antes, None, &mut resultado);
        gravacoes.extend(resultado.gravacoes[antes..].iter().cloned());
        match r {
            Err(e) => {
                resultado.erro = Some(e);
                return Some(resultado);
            }
            Ok(Some(p)) => script_fila::aplicar_pedido(&mut requisicao, &p),
            Ok(None) => {}
        }
    }
    // A aba Testes da requisição vale também no Runner (como no Postman)
    let testes_req = match ler_testes(requisicao.test_script.as_deref().unwrap_or("")) {
        Ok(t) => t,
        Err(e) => {
            resultado.erro = Some(format!("Testes da requisição: {}", e.join(" ")));
            return Some(resultado);
        }
    };
    for g in definir_antes(&testes_req, banco, &pronto.id) {
        resultado.gravacoes.push(g.clone());
        gravacoes.push(g);
    }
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
        match extrair(&e.origem, &resposta, json.as_ref()) {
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
    if !testes_req.assercoes.is_empty() || !testes_req.extracoes.is_empty() {
        let t = testar_resposta(&testes_req, &resposta, banco, &pronto.id);
        for mut a in t.assercoes {
            a.assercao = format!("{} [Testes]", a.assercao);
            resultado.assercoes.push(a);
        }
        resultado.avisos.extend(t.avisos);
        for g in t.gravacoes {
            resultado.gravacoes.push(g.clone());
            gravacoes.push(g);
        }
    }
    // Scripts de depois: os pm.test entram como asserções do passo
    if com_scripts {
        let antes = resultado.gravacoes.len();
        let r = rodar_scripts_do_passo(banco, &pronto.id, &requisicao, Fase::Depois, Some(&resposta), &mut resultado);
        gravacoes.extend(resultado.gravacoes[antes..].iter().cloned());
        if let Err(e) = r {
            resultado.assercoes.push(ResultadoAssercao { assercao: "script de depois".into(), passou: false, detalhe: e });
        }
    }
    resultado.passou = resultado.assercoes.iter().all(|a| a.passou);
    // 4xx/5xx sem "espera status": falha (como na tela da requisição), dizendo como aceitar
    let confere_status = p.assercoes.iter().chain(&testes_req.assercoes).any(|a| a.alvo == Alvo::Status);
    if resposta.status >= 400 && !confere_status {
        resultado.passou = false;
        resultado.avisos.push(format!(
            "status {} sem \"espera status\": conta como falha (escreva espera status = {} se for o esperado)",
            resposta.status, resposta.status
        ));
    }
    Some(resultado)
}

// Roda a fila de scripts de uma fase no passo: grava as variáveis, põe os pm.test e os logs
// no resultado e devolve a requisição mudada (Antes) ou o erro que parou
fn rodar_scripts_do_passo(
    banco: &mut Banco,
    id: &str,
    requisicao: &modelo::Requisicao,
    fase: Fase,
    resposta: Option<&Resposta>,
    resultado: &mut ResultadoPasso,
) -> Result<Option<crate::modulos::http::script::PedidoJs>, String> {
    let itens = script_fila::fila(banco, id, fase);
    if itens.is_empty() {
        return Ok(None);
    }
    let ctx = script_fila::contexto(banco, id);
    let ambiente_id = ctx.ambiente.as_ref().map(|a| a.id.clone());
    let segredos = montagem::segredos_do_envio(banco, id, requisicao);
    let mut ponte = script_fila::Ponte {
        opcoes: montagem::montar(banco, id, requisicao).map(|p| p.opcoes).unwrap_or_default(),
        segredos: segredos.clone(),
        producao: montagem::ambiente_efetivo(banco, id).filter(|(a, _)| a.e_producao()).map(|(a, _)| a.name),
        ..Default::default()
    };
    let nome = modelo::achar(&banco.collection, id).map(|n| n.name.clone()).unwrap_or_default();
    let (feitos, pedido) = script_fila::rodar(
        ctx,
        &itens,
        fase,
        &nome,
        Some(script_fila::pedido_de(requisicao)),
        resposta.map(script_fila::resposta_de),
        &mut ponte,
    );
    script_fila::gravar(banco, id, ambiente_id.as_deref(), &feitos);
    // O que o script gravou volta como gravação do passo (o fim do Runner grava no banco real)
    for f in &feitos {
        let s = &f.saida;
        for (lista, escopo) in [(&s.ambiente, Escopo::Ambiente), (&s.globais, Escopo::Global), (&s.pasta, Escopo::Pasta), (&s.colecao, Escopo::Pasta)] {
            for (chave, valor) in lista {
                if let Some(valor) = valor {
                    resultado.gravacoes.push(Gravacao { variavel: chave.clone(), valor: valor.clone(), escopo, onde: format!("script ({})", f.origem) });
                }
            }
        }
        for l in &s.logs {
            if l.tipo != "error" && l.tipo != "warn" {
                resultado.avisos.push(format!("[{}] console: {}", f.origem, montagem::mascarar(&l.texto, &segredos)));
            }
        }
    }
    for c in &ponte.chamadas {
        resultado.avisos.push(format!("via script: {} {} {}", c.metodo, c.url, c.erro.clone().unwrap_or_else(|| c.status.to_string())));
    }
    let mut erro = None;
    for f in &feitos {
        for l in f.saida.logs.iter().filter(|l| l.tipo == "error" || l.tipo == "warn") {
            resultado.avisos.push(format!("[{}] {}", f.origem, montagem::mascarar(&l.texto, &segredos)));
        }
        for t in &f.saida.testes {
            resultado.assercoes.push(ResultadoAssercao {
                assercao: format!("pm.test {} [{}]", t.nome, f.origem),
                passou: t.ok,
                detalhe: t.erro.clone().unwrap_or_default(),
            });
        }
        if let Some(e) = &f.saida.erro {
            erro = Some(format!("script da {}: {e}", f.origem));
        }
    }
    match erro {
        Some(e) => Err(e),
        None => Ok(pedido),
    }
}

// O valor de uma extração na resposta (None: não há o que extrair)
pub(super) fn extrair(o: &Origem, resposta: &Resposta, json: Option<&Value>) -> Option<String> {
    match o {
        Origem::Status => Some(resposta.status.to_string()),
        Origem::Header(nome) => resposta
            .headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(nome))
            .map(|(_, v)| v.clone()),
        Origem::Json(caminho) => json.and_then(|j| no_caminho(j, caminho)).map(como_texto),
    }
}

/// O resultado dos testes de uma requisição (aba Testes).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ResultadoTestes {
    pub assercoes: Vec<ResultadoAssercao>,
    pub gravacoes: Vec<Gravacao>,
    pub avisos: Vec<String>,
}

impl ResultadoTestes {
    // Quantas asserções passaram, de quantas
    pub fn placar(&self) -> (usize, usize) {
        (
            self.assercoes.iter().filter(|a| a.passou).count(),
            self.assercoes.len(),
        )
    }
}

// Lê os testes de uma requisição: as linhas de um passo, sem o "passo" (espera…, x = json…,
// definir…). Os "definir" rodam antes do envio; o resto, depois da resposta
pub fn ler_testes(texto: &str) -> Result<Passo, Vec<String>> {
    if texto.trim().is_empty() {
        return Ok(Passo::default());
    }
    let recusadas = [
        "passo ",
        "repetir",
        "intervalo",
        "parar na falha",
        "continuar",
    ];
    let mut erros = Vec::new();
    for (i, l) in texto.lines().enumerate() {
        let l = l.trim().to_lowercase();
        if recusadas.iter().any(|r| l.starts_with(r)) {
            erros.push(format!(
                "Linha {}: \"{}\" é do Runner da pasta; aqui só vão espera, extrações e definir.",
                i + 1,
                l.split_whitespace().next().unwrap_or("")
            ));
        }
    }
    if !erros.is_empty() {
        return Err(erros);
    }
    let plano = analisar(&format!("passo _\n{texto}"))
        .map_err(|e| e.into_iter().map(|m| renumerar(&m)).collect::<Vec<_>>())?;
    let mut passo = plano.passos.into_iter().next().unwrap_or_default();
    // O "definir" antes de qualquer passo ficou no plano: também vale aqui
    let mut definicoes = plano.definicoes;
    definicoes.append(&mut passo.definicoes);
    passo.definicoes = definicoes;
    Ok(passo)
}

// "Linha 3: …" do texto com o "passo _" na frente → "Linha 2: …"
fn renumerar(m: &str) -> String {
    if let Some(resto) = m.strip_prefix("Linha ")
        && let Some((n, depois)) = resto.split_once(':')
        && let Ok(n) = n.trim().parse::<usize>()
    {
        return format!("Linha {}:{depois}", n.saturating_sub(1).max(1));
    }
    m.to_string()
}

// Roda as asserções e extrações dos testes na resposta, gravando as variáveis no banco
pub fn testar_resposta(
    passo: &Passo,
    resposta: &Resposta,
    banco: &mut Banco,
    dono: &str,
) -> ResultadoTestes {
    let json: Option<Value> = serde_json::from_slice(&resposta.corpo).ok();
    let mut r = ResultadoTestes {
        assercoes: passo
            .assercoes
            .iter()
            .map(|a| conferir(a, resposta, json.as_ref()))
            .collect(),
        ..Default::default()
    };
    for e in &passo.extracoes {
        match extrair(&e.origem, resposta, json.as_ref()) {
            Some(v) => {
                let onde = gravar(banco, dono, &e.variavel, &v, e.escopo);
                r.gravacoes.push(Gravacao {
                    variavel: e.variavel.clone(),
                    valor: v,
                    escopo: e.escopo,
                    onde,
                });
            }
            None => r.avisos.push(format!(
                "{}: nada para extrair ({})",
                e.variavel,
                descrever_origem(&e.origem)
            )),
        }
    }
    r
}

// Os "definir" antes do envio (pré-requisição): valores com {{variáveis}} já aplicadas
pub fn definir_antes(passo: &Passo, banco: &mut Banco, dono: &str) -> Vec<Gravacao> {
    let escopo = montagem::escopo(banco, dono);
    passo
        .definicoes
        .iter()
        .map(|d| {
            let valor = escopo.aplicar(&d.valor);
            let onde = gravar(banco, dono, &d.variavel, &valor, d.escopo);
            Gravacao {
                variavel: d.variavel.clone(),
                valor,
                escopo: d.escopo,
                onde,
            }
        })
        .collect()
}

// "json $.token", "header X", "status"
pub(super) fn descrever_origem(o: &Origem) -> String {
    match o {
        Origem::Json(c) => format!("json {c}"),
        Origem::Header(h) => format!("header {h}"),
        Origem::Status => "status".into(),
    }
}
// #endregion
