//! Scripts das pastas em JavaScript (boa_engine), isolados num processo filho: o próprio
//! AuraFetch, aberto com AURAFETCH_SCRIPT=1, sem variáveis de ambiente, com limite de memória
//! e de CPU do sistema (setrlimit) e parado pelo pai se passar do prazo. O script não tem
//! arquivo nem processo; a rede é só o fetch/pm.sendRequest, que usa o mesmo envio (e o
//! mesmo prazo) das requisições. APIs: aurafetch.{setEnv,getEnv,setVar,getVar,setGlobal,
//! getGlobal,log,test,expect}, pm.{environment,globals,variables,collectionVariables,test,
//! expect,sendRequest}, console.* e fetch.

use std::cell::RefCell;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::envio;
use super::modelo::{Ambiente, Variavel};
use super::montagem::{Escopo, Pedido};

// #region Tipos
/// O que o script recebe: o código e as variáveis que ele pode ler e mudar.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Entrada {
    pub codigo: String,
    /// As variáveis da pasta do script.
    pub pasta: Vec<Variavel>,
    /// As das pastas acima (da mais perto para a raiz).
    pub pastas_acima: Vec<Vec<Variavel>>,
    pub ambiente: Option<Ambiente>,
    pub globais: Vec<Variavel>,
    /// O prazo de cada fetch, em milissegundos.
    pub prazo_rede_ms: u64,
}

/// Uma linha do console do script.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Log {
    /// log, info, warn, error ou success.
    pub tipo: String,
    pub texto: String,
}

/// O resultado de um aurafetch.test/pm.test.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Teste {
    pub nome: String,
    pub ok: bool,
    pub erro: Option<String>,
}

/// Uma mudança de variável: valor novo, ou None para apagar.
pub type Mudanca = (String, Option<String>);

/// O que o script fez.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Saida {
    pub logs: Vec<Log>,
    pub testes: Vec<Teste>,
    pub ambiente: Vec<Mudanca>,
    pub globais: Vec<Mudanca>,
    pub pasta: Vec<Mudanca>,
    /// O erro que parou o script (em português).
    pub erro: Option<String>,
    pub tempo_ms: u128,
}

/// Quanto o script pode rodar (relógio) antes de ser parado.
pub const PRAZO_SCRIPT: Duration = Duration::from_secs(60);
/// Quanto de CPU o script pode gastar.
pub const LIMITE_CPU_S: u64 = 10;
/// Quanta memória o processo do script pode usar.
pub const LIMITE_MEMORIA_MB: u64 = 512;
/// Maior código aceito.
const LIMITE_CODIGO: usize = 1024 * 1024;
/// Linhas de log guardadas (o resto é descartado com aviso).
const LIMITE_LOGS: usize = 1000;
/// Variável de ambiente que faz o executável rodar um script e sair.
const MARCA_FILHO: &str = "AURAFETCH_SCRIPT";
/// Começo da linha com o resultado na saída do filho.
const MARCA_SAIDA: &str = "AURAFETCH-SCRIPT:";
// #endregion

// #region Processo pai
static EXECUTAVEL: OnceLock<PathBuf> = OnceLock::new();

// Diz qual executável roda os scripts (os testes apontam para o binário do app)
pub fn usar_executavel(caminho: impl Into<PathBuf>) {
    let _ = EXECUTAVEL.set(caminho.into());
}

// O executável do AuraFetch (nunca um binário de teste, que rodaria os testes de novo)
fn executavel() -> Result<PathBuf, String> {
    if let Some(c) = EXECUTAVEL.get() {
        return Ok(c.clone());
    }
    let atual = std::env::current_exe()
        .map_err(|e| format!("Não achou o executável do AuraFetch: {e}."))?;
    let nome = atual
        .file_stem()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if nome.starts_with("aura_fetch") || nome.starts_with("aurafetch") {
        Ok(atual)
    } else {
        Err("Os scripts rodam no executável do AuraFetch, que não foi encontrado.".into())
    }
}

// Roda o script num processo filho isolado e devolve o que ele fez
pub fn rodar(entrada: &Entrada) -> Saida {
    let inicio = Instant::now();
    let mut saida = rodar_processo(entrada).unwrap_or_else(|erro| Saida {
        erro: Some(erro),
        ..Default::default()
    });
    saida.tempo_ms = inicio.elapsed().as_millis();
    saida
}

// Abre o filho, manda a entrada, espera o prazo e lê o resultado
fn rodar_processo(entrada: &Entrada) -> Result<Saida, String> {
    if entrada.codigo.len() > LIMITE_CODIGO {
        return Err("O script passa de 1 MB.".into());
    }
    let mut filho = Command::new(executavel()?)
        .env_clear()
        .env(MARCA_FILHO, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Não abriu o processo do script: {e}."))?;
    let texto = serde_json::to_vec(entrada).map_err(|e| e.to_string())?;
    if let Some(mut stdin) = filho.stdin.take() {
        let _ = stdin.write_all(&texto);
    }
    // A saída é lida numa thread, para o pai poder parar o filho no prazo
    let mut stdout = filho
        .stdout
        .take()
        .ok_or("Sem saída do processo do script.")?;
    let leitor = std::thread::spawn(move || {
        let mut tudo = Vec::new();
        let _ = stdout
            .by_ref()
            .take(64 * 1024 * 1024)
            .read_to_end(&mut tudo);
        tudo
    });
    let limite = Instant::now() + PRAZO_SCRIPT;
    let status = loop {
        match filho.try_wait() {
            Ok(Some(s)) => break Some(s),
            Ok(None) if Instant::now() >= limite => {
                let _ = filho.kill();
                let _ = filho.wait();
                break None;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(e) => return Err(format!("O processo do script falhou: {e}.")),
        }
    };
    let bytes = leitor.join().unwrap_or_default();
    let Some(status) = status else {
        return Err(format!(
            "O script passou de {} s e foi parado.",
            PRAZO_SCRIPT.as_secs()
        ));
    };
    let texto = String::from_utf8_lossy(&bytes);
    if let Some(linha) = texto
        .lines()
        .rev()
        .find_map(|l| l.strip_prefix(MARCA_SAIDA))
    {
        return serde_json::from_str(linha)
            .map_err(|e| format!("Resultado do script ilegível: {e}."));
    }
    Err(motivo_da_parada(&status))
}

// Por que o filho parou sem resultado (sinal de CPU, memória ou outro)
fn motivo_da_parada(status: &std::process::ExitStatus) -> String {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        match status.signal() {
            Some(libc::SIGXCPU) | Some(libc::SIGKILL) => {
                return format!(
                    "O script passou de {LIMITE_CPU_S} s de processamento e foi parado (laço infinito?)."
                );
            }
            Some(libc::SIGABRT) | Some(libc::SIGSEGV) | Some(libc::SIGBUS) => {
                return format!(
                    "O script passou do limite de memória ({LIMITE_MEMORIA_MB} MB) ou da pilha e foi parado."
                );
            }
            _ => {}
        }
    }
    format!("O processo do script parou sem resultado ({status}).")
}
// #endregion

// #region Processo filho
// O executável foi aberto para rodar um script?
pub fn e_filho() -> bool {
    std::env::var_os(MARCA_FILHO).is_some()
}

// Lê a entrada, põe os limites, roda e escreve o resultado; devolve o código de saída
pub fn filho() -> i32 {
    limitar_processo();
    let mut texto = String::new();
    if std::io::stdin()
        .take(LIMITE_CODIGO as u64 * 8)
        .read_to_string(&mut texto)
        .is_err()
    {
        return 2;
    }
    let saida = match serde_json::from_str::<Entrada>(&texto) {
        Ok(entrada) => {
            // Pilha grande para o motor; a recursão do JS tem o próprio limite
            let tarefa = std::thread::Builder::new()
                .stack_size(64 * 1024 * 1024)
                .spawn(move || executar(&entrada));
            match tarefa.map(|t| t.join()) {
                Ok(Ok(s)) => s,
                _ => Saida {
                    erro: Some("O motor de JavaScript parou com um erro interno.".into()),
                    ..Default::default()
                },
            }
        }
        Err(e) => Saida {
            erro: Some(format!("Entrada do script ilegível: {e}.")),
            ..Default::default()
        },
    };
    let json = serde_json::to_string(&saida).unwrap_or_else(|_| "{}".into());
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{MARCA_SAIDA}{json}");
    let _ = out.flush();
    0
}

// Limites do sistema para este processo: memória e CPU
fn limitar_processo() {
    #[cfg(unix)]
    unsafe {
        let memoria = LIMITE_MEMORIA_MB * 1024 * 1024;
        let limite = libc::rlimit {
            rlim_cur: memoria as libc::rlim_t,
            rlim_max: memoria as libc::rlim_t,
        };
        libc::setrlimit(libc::RLIMIT_DATA, &limite);
        let cpu = libc::rlimit {
            rlim_cur: LIMITE_CPU_S as libc::rlim_t,
            rlim_max: (LIMITE_CPU_S + 1) as libc::rlim_t,
        };
        libc::setrlimit(libc::RLIMIT_CPU, &cpu);
        // Sem arquivos novos e sem processos novos (mesmo que o motor tentasse)
        let zero = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        libc::setrlimit(libc::RLIMIT_FSIZE, &zero);
        libc::setrlimit(libc::RLIMIT_CORE, &zero);
    }
}
// #endregion

// #region Motor
thread_local! {
    static ESTADO: RefCell<Estado> = RefCell::new(Estado::default());
}

/// As variáveis e o que o script já fez (uma execução por thread).
#[derive(Default)]
struct Estado {
    entrada: Entrada,
    saida: Saida,
    logs_cortados: bool,
}

// Roda o script aqui mesmo (o filho chama; os testes de unidade também)
pub fn executar(entrada: &Entrada) -> Saida {
    use boa_engine::{Context, Source};

    let inicio = Instant::now();
    ESTADO.with(|e| {
        *e.borrow_mut() = Estado {
            entrada: entrada.clone(),
            ..Default::default()
        }
    });
    let mut ctx = Context::default();
    ctx.runtime_limits_mut().set_recursion_limit(2_000);
    ctx.runtime_limits_mut().set_stack_size_limit(256 * 1024);
    let erro = (|| -> Result<(), String> {
        registrar(&mut ctx).map_err(|e| format!("Falha ao preparar o script: {e}"))?;
        ctx.eval(Source::from_bytes(PRELUDIO)).map_err(|e| format!("Falha ao preparar o script: {e}"))?;
        // O código vai dentro de uma função async (aceita await no topo), na mesma linha
        let embrulho = format!(
            "(async () => {{ {}\n}})().then(() => __af_fim('ok'), (e) => __af_fim('erro', e && e.name ? e.name + ': ' + e.message : String(e)));",
            entrada.codigo
        );
        ctx.eval(Source::from_bytes(&embrulho)).map_err(|e| traduzir(&e.to_string()))?;
        ctx.run_jobs().map_err(|e| traduzir(&e.to_string()))?;
        Ok(())
    })()
    .err();
    let mut saida = ESTADO.with(|e| {
        let mut e = e.borrow_mut();
        if e.logs_cortados {
            e.saida.logs.push(Log {
                tipo: "warn".into(),
                texto: format!("Mais de {LIMITE_LOGS} linhas de log; o resto foi descartado."),
            });
        }
        std::mem::take(&mut e.saida)
    });
    if saida.erro.is_none() {
        saida.erro = erro;
    }
    if saida.erro.is_none() && !FIM.with(|f| f.get()) {
        saida.erro = Some("O script ficou esperando uma Promise que nunca terminou.".into());
    }
    FIM.with(|f| f.set(false));
    saida.tempo_ms = inicio.elapsed().as_millis();
    saida
}

thread_local! {
    static FIM: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

// As funções nativas que o prelúdio usa
fn registrar(ctx: &mut boa_engine::Context) -> boa_engine::JsResult<()> {
    use boa_engine::{NativeFunction, js_string};
    ctx.register_global_builtin_callable(
        js_string!("__af_log"),
        2,
        NativeFunction::from_fn_ptr(nativo_log),
    )?;
    ctx.register_global_builtin_callable(
        js_string!("__af_teste"),
        3,
        NativeFunction::from_fn_ptr(nativo_teste),
    )?;
    ctx.register_global_builtin_callable(
        js_string!("__af_get"),
        2,
        NativeFunction::from_fn_ptr(nativo_get),
    )?;
    ctx.register_global_builtin_callable(
        js_string!("__af_set"),
        3,
        NativeFunction::from_fn_ptr(nativo_set),
    )?;
    ctx.register_global_builtin_callable(
        js_string!("__af_unset"),
        2,
        NativeFunction::from_fn_ptr(nativo_unset),
    )?;
    ctx.register_global_builtin_callable(
        js_string!("__af_fetch"),
        1,
        NativeFunction::from_fn_ptr(nativo_fetch),
    )?;
    ctx.register_global_builtin_callable(
        js_string!("__af_fim"),
        2,
        NativeFunction::from_fn_ptr(nativo_fim),
    )?;
    Ok(())
}

// O texto de um argumento
fn arg(
    args: &[boa_engine::JsValue],
    i: usize,
    ctx: &mut boa_engine::Context,
) -> boa_engine::JsResult<String> {
    match args.get(i) {
        Some(v) if !v.is_undefined() => Ok(v.to_string(ctx)?.to_std_string_escaped()),
        _ => Ok(String::new()),
    }
}

// Um texto do JS
fn texto_js(t: &str) -> boa_engine::JsValue {
    boa_engine::JsValue::from(boa_engine::JsString::from(t))
}

// __af_log(tipo, texto)
fn nativo_log(
    _: &boa_engine::JsValue,
    args: &[boa_engine::JsValue],
    ctx: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
    let (tipo, texto) = (arg(args, 0, ctx)?, arg(args, 1, ctx)?);
    anotar(&tipo, texto);
    Ok(boa_engine::JsValue::undefined())
}

// Guarda uma linha de log (com limite)
fn anotar(tipo: &str, texto: String) {
    ESTADO.with(|e| {
        let mut e = e.borrow_mut();
        if e.saida.logs.len() >= LIMITE_LOGS {
            e.logs_cortados = true;
        } else {
            let texto = if texto.len() > 64 * 1024 {
                format!(
                    "{}… [cortado]",
                    &texto[..texto.floor_char_boundary(64 * 1024)]
                )
            } else {
                texto
            };
            e.saida.logs.push(Log {
                tipo: tipo.into(),
                texto,
            });
        }
    });
}

// __af_teste(nome, ok, erro)
fn nativo_teste(
    _: &boa_engine::JsValue,
    args: &[boa_engine::JsValue],
    ctx: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
    let nome = arg(args, 0, ctx)?;
    let ok = args.get(1).is_some_and(boa_engine::JsValue::to_boolean);
    let erro = if ok { None } else { Some(arg(args, 2, ctx)?) };
    ESTADO.with(|e| e.borrow_mut().saida.testes.push(Teste { nome, ok, erro }));
    Ok(boa_engine::JsValue::undefined())
}

// __af_get(escopo, chave): pasta, ambiente, globais ou qualquer (pasta → ambiente → globais)
fn nativo_get(
    _: &boa_engine::JsValue,
    args: &[boa_engine::JsValue],
    ctx: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
    let (onde, chave) = (arg(args, 0, ctx)?, arg(args, 1, ctx)?);
    let valor = ESTADO.with(|e| {
        let e = e.borrow();
        let achar = |l: &[Variavel]| l.iter().find(|v| v.key == chave).map(|v| v.value.clone());
        match onde.as_str() {
            "pasta" => achar(&e.entrada.pasta),
            "ambiente" => match &e.entrada.ambiente {
                Some(a) => achar(&a.variables),
                None => achar(&e.entrada.globais),
            },
            "globais" => achar(&e.entrada.globais),
            _ => escopo(&e.entrada).valor(&chave),
        }
    });
    Ok(valor.map_or_else(boa_engine::JsValue::undefined, |v| texto_js(&v)))
}

// __af_set(escopo, chave, valor): grava e anota a mudança (sem ambiente ativo, vai às globais)
fn nativo_set(
    _: &boa_engine::JsValue,
    args: &[boa_engine::JsValue],
    ctx: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
    let (onde, chave) = (arg(args, 0, ctx)?, arg(args, 1, ctx)?);
    if chave.is_empty() {
        anotar(
            "error",
            "Variável sem nome: use setEnv(\"nome\", valor).".into(),
        );
        return Ok(boa_engine::JsValue::undefined());
    }
    if args.get(2).is_none_or(|v| v.is_null_or_undefined()) {
        anotar(
            "error",
            format!("Tentativa de salvar '{chave}' com valor nulo ou indefinido."),
        );
        return Ok(boa_engine::JsValue::undefined());
    }
    let valor = arg(args, 2, ctx)?;
    mudar(&onde, &chave, Some(valor));
    Ok(boa_engine::JsValue::undefined())
}

// __af_unset(escopo, chave)
fn nativo_unset(
    _: &boa_engine::JsValue,
    args: &[boa_engine::JsValue],
    ctx: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
    let (onde, chave) = (arg(args, 0, ctx)?, arg(args, 1, ctx)?);
    mudar(&onde, &chave, None);
    Ok(boa_engine::JsValue::undefined())
}

// Aplica uma mudança nas variáveis e anota na saída
fn mudar(onde: &str, chave: &str, valor: Option<String>) {
    ESTADO.with(|e| {
        let mut e = e.borrow_mut();
        let e = &mut *e;
        let (lista, mudancas, nome) = match onde {
            "pasta" => (&mut e.entrada.pasta, &mut e.saida.pasta, "da pasta"),
            "ambiente" if e.entrada.ambiente.is_some() => (
                &mut e.entrada.ambiente.as_mut().expect("ambiente").variables,
                &mut e.saida.ambiente,
                "de ambiente",
            ),
            _ => (&mut e.entrada.globais, &mut e.saida.globais, "global"),
        };
        if onde == "ambiente" && nome == "global" && e.saida.logs.len() < LIMITE_LOGS {
            e.saida.logs.push(Log {
                tipo: "warn".into(),
                texto: format!("Nenhum ambiente ativo: '{chave}' vai para as Globais. Escolha um ambiente no topo da coleção para gravar nele."),
            });
        }
        match &valor {
            Some(v) => match lista.iter_mut().find(|x| x.key == chave) {
                Some(x) => x.value = v.clone(),
                None => lista.push(Variavel {
                    id: super::modelo::novo_id(),
                    key: chave.into(),
                    value: v.clone(),
                }),
            },
            None => lista.retain(|x| x.key != chave),
        }
        mudancas.retain(|(k, _)| k != chave);
        mudancas.push((chave.to_string(), valor.clone()));
        let resumo: String = valor.as_deref().unwrap_or("").chars().take(10).collect();
        let texto = match valor {
            Some(_) => format!("Variável {nome} '{chave}' salva ({resumo}…)"),
            None => format!("Variável {nome} '{chave}' apagada"),
        };
        if e.saida.logs.len() < LIMITE_LOGS {
            e.saida.logs.push(Log {
                tipo: "success".into(),
                texto,
            });
        }
    });
}

// __af_fetch(json) → json: envia pelo mesmo caminho das requisições (variáveis trocadas)
fn nativo_fetch(
    _: &boa_engine::JsValue,
    args: &[boa_engine::JsValue],
    ctx: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
    let pedido_js = arg(args, 0, ctx)?;
    let resposta = (|| -> Result<serde_json::Value, String> {
        let v: serde_json::Value =
            serde_json::from_str(&pedido_js).map_err(|_| "fetch: pedido inválido.".to_string())?;
        let (escopo, prazo) = ESTADO.with(|e| {
            let e = e.borrow();
            (
                escopo(&e.entrada),
                Duration::from_millis(e.entrada.prazo_rede_ms.max(1_000)),
            )
        });
        let url = escopo.aplicar(v["url"].as_str().unwrap_or(""));
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return Err(format!(
                "fetch: a URL precisa começar com http:// ou https:// (veio \"{url}\")."
            ));
        }
        let mut headers = Vec::new();
        if let Some(h) = v["headers"].as_object() {
            for (k, valor) in h {
                headers.push((
                    escopo.aplicar(k),
                    escopo.aplicar(valor.as_str().unwrap_or("")),
                ));
            }
        }
        let corpo = v["body"]
            .as_str()
            .map(|b| escopo.aplicar(b).into_bytes())
            .unwrap_or_default();
        let metodo = v["method"].as_str().unwrap_or("GET").to_uppercase();
        anotar("info", format!("fetch {metodo} {url}"));
        let pedido = Pedido {
            metodo,
            url: url.clone(),
            headers,
            corpo,
            sem_valor: Vec::new(),
        };
        let r = envio::enviar(&pedido, prazo)?;
        Ok(serde_json::json!({
            "status": r.status,
            "statusText": r.status_texto,
            "url": url,
            "headers": r.headers,
            "body": String::from_utf8_lossy(&r.corpo),
            "tempo": r.tempo_ms as u64,
        }))
    })();
    let json = match resposta {
        Ok(v) => v,
        Err(erro) => serde_json::json!({ "erro": erro }),
    };
    Ok(texto_js(&json.to_string()))
}

// __af_fim(estado, erro): o fim da função async do script
fn nativo_fim(
    _: &boa_engine::JsValue,
    args: &[boa_engine::JsValue],
    ctx: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
    FIM.with(|f| f.set(true));
    if arg(args, 0, ctx)? == "erro" {
        let erro = traduzir(&arg(args, 1, ctx)?);
        ESTADO.with(|e| e.borrow_mut().saida.erro = Some(erro));
    }
    Ok(boa_engine::JsValue::undefined())
}

// O escopo de variáveis da entrada (pasta do script primeiro)
fn escopo(e: &Entrada) -> Escopo {
    let mut pastas = vec![e.pasta.clone()];
    pastas.extend(e.pastas_acima.iter().cloned());
    Escopo {
        pastas,
        ambiente: e.ambiente.clone(),
        globais: e.globais.clone(),
    }
}

// Os erros do motor em português (a linha é a do script: o embrulho não muda a contagem)
fn traduzir(erro: &str) -> String {
    let e = erro.trim();
    let (tipo, resto) = e.split_once(": ").unwrap_or(("", e));
    let resto = resto
        .replace(" is not defined", " não está definido")
        .replace("not a callable function", "não é uma função")
        .replace("cannot read property", "não dá para ler a propriedade")
        .replace("Maximum recursion limit", "Limite de recursão")
        .replace("exceeded", "passado")
        .replace("is not a constructor", "não é um construtor")
        .replace("Unexpected token", "Símbolo inesperado")
        .replace("unexpected token", "símbolo inesperado")
        .replace("expected token", "esperava")
        .replace("abrupt end", "o código acabou antes da hora")
        .replace("at line", "na linha")
        .replace(", col ", ", coluna ")
        .replace("line ", "linha ")
        .replace("column ", "coluna ");
    match tipo {
        "SyntaxError" => format!("Erro de sintaxe: {resto}"),
        "ReferenceError" => format!("Erro de referência: {resto}"),
        "TypeError" => format!("Erro de tipo: {resto}"),
        "RangeError" => format!("Erro de intervalo: {resto}"),
        "ErroDeRede" => format!("Erro de rede: {resto}"),
        "RuntimeLimit" => format!("Limite do script: {resto}"),
        "Error" => format!("Erro: {resto}"),
        "" => format!("Erro no script: {resto}"),
        outro => format!("{outro}: {resto}"),
    }
}
// #endregion

// #region Prelúdio
/// As APIs do script, escritas em JavaScript sobre as funções nativas.
const PRELUDIO: &str = r#"
(function () {
  const fmt = (v) => {
    if (typeof v === 'string') return v;
    if (v === undefined) return 'undefined';
    try { return JSON.stringify(v, null, 2); } catch (e) { return String(v); }
  };
  const mostrar = (v) => { try { return JSON.stringify(v); } catch (e) { return String(v); } };
  const igual = (a, b) => mostrar(a) === mostrar(b);
  const log = (tipo) => (...args) => __af_log(tipo, args.map(fmt).join(' '));
  globalThis.console = { log: log('log'), info: log('info'), warn: log('warn'), error: log('error'), debug: log('log') };

  // expect no estilo do Jest e do Chai
  const expect = (v) => {
    const falha = (m) => { throw new Error(m); };
    const api = {
      toBe: (x) => { if (v !== x) falha(`esperava ${mostrar(x)}, veio ${mostrar(v)}`); },
      toEqual: (x) => { if (!igual(v, x)) falha(`esperava ${mostrar(x)}, veio ${mostrar(v)}`); },
      toBeTruthy: () => { if (!v) falha(`esperava um valor verdadeiro, veio ${mostrar(v)}`); },
      toBeFalsy: () => { if (v) falha(`esperava um valor falso, veio ${mostrar(v)}`); },
      toContain: (x) => { if (!(v != null && typeof v.includes === 'function' && v.includes(x))) falha(`esperava que ${mostrar(v)} contivesse ${mostrar(x)}`); },
      toBeGreaterThan: (n) => { if (!(v > n)) falha(`esperava mais que ${n}, veio ${mostrar(v)}`); },
      toBeLessThan: (n) => { if (!(v < n)) falha(`esperava menos que ${n}, veio ${mostrar(v)}`); },
      toHaveProperty: (k) => { if (v == null || !(k in Object(v))) falha(`esperava a propriedade ${mostrar(k)}`); },
    };
    api.not = {
      toBe: (x) => { if (v === x) falha(`não esperava ${mostrar(x)}`); },
      toEqual: (x) => { if (igual(v, x)) falha(`não esperava ${mostrar(x)}`); },
      toContain: (x) => { if (v != null && v.includes && v.includes(x)) falha(`não esperava que contivesse ${mostrar(x)}`); },
    };
    const be = {
      above: api.toBeGreaterThan, below: api.toBeLessThan,
      a: (t) => { const real = Array.isArray(v) ? 'array' : v === null ? 'null' : typeof v; if (real !== String(t).toLowerCase()) falha(`esperava ${t}, veio ${real}`); },
    };
    be.an = be.a;
    Object.defineProperty(be, 'ok', { get() { api.toBeTruthy(); return true; } });
    Object.defineProperty(be, 'true', { get() { api.toBe(true); return true; } });
    Object.defineProperty(be, 'false', { get() { api.toBe(false); return true; } });
    Object.defineProperty(be, 'null', { get() { api.toBe(null); return true; } });
    const to = {
      equal: api.toBe, eql: api.toEqual, include: api.toContain, contain: api.toContain, be,
      have: {
        property: api.toHaveProperty,
        status: (s) => { const real = v && (v.code !== undefined ? v.code : v.status); if (real !== s) falha(`esperava status ${s}, veio ${real}`); },
      },
      not: { equal: api.not.toBe, eql: api.not.toEqual, include: api.not.toContain },
    };
    to.deep = { equal: api.toEqual };
    api.to = to;
    return api;
  };

  // Testes: síncronos ou async (o fim do script espera todos)
  const pendentes = [];
  const test = (nome, fn) => {
    try {
      const r = typeof fn === 'function' ? fn() : undefined;
      if (r && typeof r.then === 'function') {
        pendentes.push(r.then(() => __af_teste(nome, true), (e) => __af_teste(nome, false, e && e.message ? e.message : String(e))));
      } else {
        __af_teste(nome, true);
      }
    } catch (e) {
      __af_teste(nome, false, e && e.message ? e.message : String(e));
    }
  };
  globalThis.__af_pendentes = pendentes;

  // A resposta do fetch (parecida com a do navegador e com a do Postman)
  const resposta = (r) => {
    const achar = (k) => { const l = String(k).toLowerCase(); const h = r.headers.find(([n]) => n.toLowerCase() === l); return h ? h[1] : null; };
    return {
      status: r.status, ok: r.status >= 200 && r.status < 300, statusText: r.statusText, url: r.url,
      code: r.status, responseTime: r.tempo,
      headers: { get: achar, has: (k) => achar(k) !== null, forEach: (f) => r.headers.forEach(([k, v]) => f(v, k)), entries: () => r.headers.slice() },
      text() { return r.body; },
      json() { return JSON.parse(r.body); },
    };
  };
  const pedir = (url, opcoes) => {
    const o = opcoes || {};
    const h = {};
    const hs = o.headers || {};
    if (Array.isArray(hs)) { for (const x of hs) { if (Array.isArray(x)) h[x[0]] = String(x[1]); else if (x && x.key !== undefined && !x.disabled) h[x.key] = String(x.value); } }
    else { for (const k of Object.keys(hs)) h[k] = String(hs[k]); }
    let body = o.body;
    if (body != null && typeof body === 'object') {
      if (body.mode === 'raw') body = body.raw;
      else if (body.mode === 'urlencoded') body = (body.urlencoded || []).filter((x) => !x.disabled).map((x) => encodeURIComponent(x.key) + '=' + encodeURIComponent(x.value)).join('&');
      else body = JSON.stringify(body);
    }
    const r = JSON.parse(__af_fetch(JSON.stringify({ url: String(url), method: String(o.method || 'GET'), headers: h, body: body == null ? null : String(body) })));
    if (r.erro) { const e = new Error(r.erro); e.name = 'ErroDeRede'; throw e; }
    return resposta(r);
  };
  // fetch devolve a resposta com text()/json() que também funcionam com await
  globalThis.fetch = async (url, opcoes) => {
    const r = pedir(url, opcoes);
    const texto = r.text();
    r.text = async () => texto;
    r.json = async () => JSON.parse(texto);
    return r;
  };

  const variaveis = (onde) => ({
    get: (k) => __af_get(onde, k),
    set: (k, v) => __af_set(onde, k, v),
    unset: (k) => __af_unset(onde, k),
    has: (k) => __af_get(onde, k) !== undefined,
  });
  globalThis.aurafetch = {
    setEnv: (k, v) => __af_set('ambiente', k, v),
    getEnv: (k) => __af_get('qualquer', k),
    setVar: (k, v) => __af_set('pasta', k, v),
    getVar: (k) => __af_get('pasta', k),
    setGlobal: (k, v) => __af_set('globais', k, v),
    getGlobal: (k) => __af_get('globais', k),
    log: (...a) => __af_log('log', a.map(fmt).join(' ')),
    test, expect,
  };
  globalThis.pm = {
    environment: variaveis('ambiente'),
    globals: variaveis('globais'),
    collectionVariables: variaveis('pasta'),
    variables: { get: (k) => __af_get('qualquer', k), set: (k, v) => __af_set('pasta', k, v), has: (k) => __af_get('qualquer', k) !== undefined, replaceIn: (t) => String(t).replace(/\{\{\s*([^{}]+?)\s*\}\}/g, (m, k) => { const v = __af_get('qualquer', k); return v === undefined ? m : v; }) },
    info: { eventName: 'prerequest', requestName: '' },
    test, expect,
    sendRequest: (req, cb) => {
      const o = typeof req === 'string' ? { url: req } : req;
      let res = null, err = null;
      try { res = pedir(o.url && o.url.raw ? o.url.raw : o.url, { method: o.method, headers: o.header || o.headers, body: o.body }); }
      catch (e) { err = e; }
      if (typeof cb === 'function') { cb(err, res); return; }
      return err ? Promise.reject(err) : Promise.resolve(res);
    },
  };
  globalThis.test = test;
  globalThis.expect = expect;
})();
"#;
// #endregion

#[cfg(test)]
mod testes {
    use super::*;
    use std::net::TcpListener;

    // Entrada com um ambiente e o código
    fn entrada(codigo: &str) -> Entrada {
        Entrada {
            codigo: codigo.into(),
            ambiente: Some(Ambiente {
                id: "a".into(),
                name: "Dev".into(),
                variables: vec![Variavel {
                    id: "1".into(),
                    key: "base".into(),
                    value: "http://x".into(),
                }],
            }),
            prazo_rede_ms: 5_000,
            ..Default::default()
        }
    }

    #[test]
    fn variaveis_log_e_testes() {
        let s = executar(&entrada(
            "aurafetch.setEnv('token', 'abc123456789'); aurafetch.setVar('id', 7); pm.globals.set('g', true);\n\
             aurafetch.log({ a: 1 }); console.warn('cuidado');\n\
             pm.test('base', () => pm.expect(pm.environment.get('base')).to.equal('http://x'));\n\
             aurafetch.test('falha', () => aurafetch.expect(1).toBe(2));\n\
             pm.test('ok', () => { pm.expect([1, 2]).to.include(2); pm.expect(true).to.be.true; });\n\
             aurafetch.setEnv('nada', null);",
        ));
        assert_eq!(s.erro, None);
        assert_eq!(
            s.ambiente,
            vec![("token".into(), Some("abc123456789".into()))]
        );
        assert_eq!(s.pasta, vec![("id".into(), Some("7".into()))]);
        assert_eq!(s.globais, vec![("g".into(), Some("true".into()))]);
        assert!(
            s.logs
                .iter()
                .any(|l| l.tipo == "log" && l.texto == "{\n  \"a\": 1\n}")
        );
        assert!(
            s.logs
                .iter()
                .any(|l| l.tipo == "warn" && l.texto == "cuidado")
        );
        assert!(
            s.logs
                .iter()
                .any(|l| l.tipo == "error" && l.texto.contains("'nada' com valor nulo"))
        );
        assert_eq!(s.testes.len(), 3);
        assert!(s.testes[0].ok && s.testes[2].ok);
        assert_eq!(s.testes[1].erro.as_deref(), Some("esperava 2, veio 1"));
    }

    #[test]
    fn erros_em_portugues() {
        let s = executar(&entrada("naoExiste();"));
        assert!(
            s.erro
                .as_deref()
                .unwrap()
                .starts_with("Erro de referência: naoExiste não está definido"),
            "{:?}",
            s.erro
        );
        let s = executar(&entrada("let = ;"));
        assert!(
            s.erro.as_deref().unwrap().starts_with("Erro de sintaxe"),
            "{:?}",
            s.erro
        );
        let s = executar(&entrada("throw new Error('meu erro')"));
        assert_eq!(s.erro.as_deref(), Some("Erro: meu erro"));
        let s = executar(&entrada("function f() { return f(); } f();"));
        assert!(s.erro.is_some(), "recursão infinita para com erro");
        let s = executar(&entrada("await new Promise(() => {});"));
        assert_eq!(
            s.erro.as_deref(),
            Some("O script ficou esperando uma Promise que nunca terminou.")
        );
        // Sem arquivo, processo ou require
        let s = executar(&entrada("require('fs')"));
        assert!(
            s.erro
                .as_deref()
                .unwrap()
                .contains("require não está definido"),
            "{:?}",
            s.erro
        );
        let s = executar(&entrada("Deno.readFile('x')"));
        assert!(s.erro.is_some());
    }

    #[test]
    fn fetch_e_send_request() {
        let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = ouvinte.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for _ in 0..2 {
                let (mut c, _) = ouvinte.accept().unwrap();
                let mut b = [0u8; 4096];
                let n = c.read(&mut b).unwrap();
                let pedido = String::from_utf8_lossy(&b[..n]).to_string();
                let linha = pedido.lines().next().unwrap_or("").to_string();
                let corpo = serde_json::json!({ "linha": linha, "token": "t-1" }).to_string();
                write!(c, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{corpo}", corpo.len()).unwrap();
            }
        });
        let mut e = entrada(&format!(
            "const r = await fetch('http://127.0.0.1:{porta}/login', {{ method: 'POST', body: JSON.stringify({{ a: '{{{{base}}}}' }}) }});\n\
             const d = await r.json();\n\
             aurafetch.setEnv('token', d.token);\n\
             pm.test('status', () => pm.expect(r.status).to.equal(200));\n\
             pm.sendRequest('http://127.0.0.1:{porta}/eu', (err, res) => {{ pm.test('send', () => pm.expect(res).to.have.status(200)); aurafetch.log(res.json().linha); }});\n\
             try {{ await fetch('file:///etc/passwd'); }} catch (e) {{ aurafetch.log(e.message); }}"
        ));
        e.prazo_rede_ms = 5_000;
        let s = executar(&e);
        assert_eq!(s.erro, None, "{:?}", s.logs);
        assert_eq!(s.ambiente, vec![("token".into(), Some("t-1".into()))]);
        assert!(s.testes.iter().all(|t| t.ok), "{:?}", s.testes);
        assert!(s.logs.iter().any(|l| l.texto == "GET /eu HTTP/1.1"));
        assert!(
            s.logs
                .iter()
                .any(|l| l.texto.starts_with("fetch: a URL precisa começar com http")),
            "{:?}",
            s.logs
        );
        // Erro de rede sai como "Erro de rede", não "Erro de tipo"
        let s = executar(&entrada("await fetch('http://127.0.0.1:1/x');"));
        assert!(
            s.erro.as_deref().unwrap().starts_with("Erro de rede: "),
            "{:?}",
            s.erro
        );
        // Sem ambiente, setEnv vai para as Globais com aviso
        let s = executar(&Entrada {
            codigo: "aurafetch.setEnv('k', 1)".into(),
            ..Default::default()
        });
        assert_eq!(s.globais, vec![("k".into(), Some("1".into()))]);
        assert!(
            s.logs
                .iter()
                .any(|l| l.tipo == "warn" && l.texto.starts_with("Nenhum ambiente ativo: 'k'"))
        );
    }

    #[test]
    fn traduz_erros() {
        assert_eq!(
            traduzir("ReferenceError: x is not defined"),
            "Erro de referência: x não está definido"
        );
        assert_eq!(
            traduzir("TypeError: not a callable function"),
            "Erro de tipo: não é uma função"
        );
    }
}
