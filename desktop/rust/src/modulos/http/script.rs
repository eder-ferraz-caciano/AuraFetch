//! Scripts em JavaScript (boa_engine) antes do envio e depois da resposta, opcionais (ligados
//! por workspace) e isolados num processo filho: o próprio AuraFetch, aberto com
//! AURAFETCH_SCRIPT=1, sem variáveis de ambiente, com limite de memória e de CPU do sistema
//! (setrlimit) e parado pelo pai se passar do prazo. O script não tem arquivo, processo nem
//! rede. APIs: pm.{environment,globals,variables,collectionVariables,request,response,test,
//! expect,info}, aurafetch.{setEnv,getEnv,setVar,getVar,setGlobal,getGlobal,log,test,expect}
//! e console.*.

use std::cell::RefCell;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::modelo::{Ambiente, Variavel};
use super::montagem::Escopo;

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
    /// Há pasta para o setVar (requisição solta no workspace: vai para as Globais).
    pub tem_pasta: bool,
    /// prerequest ou test (o pm.info.eventName).
    pub evento: String,
    /// O nome da requisição (pm.info.requestName).
    pub requisicao: String,
    /// A requisição como está (o script de antes pode mudar).
    pub pedido: Option<PedidoJs>,
    /// A resposta (só no script de depois).
    pub resposta: Option<RespostaJs>,
}

/// Um header do pedido do script.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct HeaderJs {
    pub key: String,
    pub value: String,
    #[serde(default)]
    pub disabled: bool,
}

/// A requisição que o script vê e pode mudar (com os {{}} ainda por trocar).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PedidoJs {
    pub method: String,
    pub url: String,
    pub headers: Vec<HeaderJs>,
    pub body: String,
}

/// A resposta que o script de depois lê.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RespostaJs {
    pub code: u16,
    pub status: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
    pub tempo_ms: u64,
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
    /// A requisição depois do script de antes (None: não mexeu).
    pub pedido: Option<PedidoJs>,
    /// O erro que parou o script (em português).
    pub erro: Option<String>,
    pub tempo_ms: u128,
}

/// Quanto o script pode rodar (relógio) antes de ser parado.
pub const PRAZO_SCRIPT: Duration = Duration::from_secs(30);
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
        // Os dados da requisição e da resposta entram como JSON (um literal válido em JS)
        let dados = serde_json::json!({
            "evento": entrada.evento,
            "requisicao": entrada.requisicao,
            "pedido": entrada.pedido,
            "resposta": entrada.resposta,
        });
        ctx.eval(Source::from_bytes(&format!("globalThis.__af_dados = {dados};")))
            .map_err(|e| format!("Falha ao preparar o script: {e}"))?;
        ctx.eval(Source::from_bytes(PRELUDIO)).map_err(|e| format!("Falha ao preparar o script: {e}"))?;
        // O código vai dentro de uma função async (aceita await no topo), na mesma linha;
        // no fim, espera os testes async e devolve a requisição (se o script mexeu)
        let embrulho = format!(
            "(async () => {{ {}\n}})().then(() => Promise.all(__af_pendentes)).then(() => {{ __af_devolver(); __af_fim('ok'); }}, (e) => __af_fim('erro', e && e.name ? e.name + ': ' + e.message : String(e)));",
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
        js_string!("__af_pedido"),
        1,
        NativeFunction::from_fn_ptr(nativo_pedido),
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
        let sem_pasta = onde == "pasta" && !e.entrada.tem_pasta;
        if sem_pasta && e.saida.logs.len() < LIMITE_LOGS {
            e.saida.logs.push(Log {
                tipo: "warn".into(),
                texto: format!("A requisição não está numa pasta: '{chave}' vai para as Globais."),
            });
        }
        let (lista, mudancas, nome) = match onde {
            "pasta" if !sem_pasta => (&mut e.entrada.pasta, &mut e.saida.pasta, "da pasta"),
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
                texto: format!("Nenhum ambiente: '{chave}' vai para as Globais. Escolha um ambiente no workspace ou na requisição para gravar nele."),
            });
        }
        match &valor {
            Some(v) => match lista.iter_mut().find(|x| x.key == chave) {
                Some(x) => x.value = v.clone(),
                None => lista.push(Variavel {
                    id: super::modelo::novo_id(),
                    key: chave.into(),
                    value: v.clone(),
                    ..Default::default()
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

// __af_pedido(json): a requisição como o script deixou
fn nativo_pedido(
    _: &boa_engine::JsValue,
    args: &[boa_engine::JsValue],
    ctx: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
    let texto = arg(args, 0, ctx)?;
    match serde_json::from_str::<PedidoJs>(&texto) {
        Ok(p) => ESTADO.with(|e| {
            let mut e = e.borrow_mut();
            if e.entrada.pedido.as_ref() != Some(&p) {
                e.saida.pedido = Some(p);
            }
        }),
        Err(_) => anotar("error", "A requisição ficou num formato inválido e não foi mudada.".into()),
    }
    Ok(boa_engine::JsValue::undefined())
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
        "SemRede" => format!("Sem rede no script: {resto}"),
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

  // Sem rede: fetch e pm.sendRequest explicam e param
  const semRede = () => { const e = new Error('os scripts não acessam a rede. Use uma requisição da coleção antes (ex.: login) e guarde o valor numa variável.'); e.name = 'SemRede'; throw e; };
  globalThis.fetch = async () => semRede();

  // pm.request: método, URL, headers e corpo que o script de antes pode mudar
  const p = __af_dados.pedido || { method: 'GET', url: '', headers: [], body: '' };
  const lista = p.headers.map((h) => ({ key: String(h.key), value: String(h.value), disabled: !!h.disabled }));
  const achar = (k) => lista.find((h) => !h.disabled && h.key.toLowerCase() === String(k).toLowerCase());
  const headers = {
    add: (h, v) => { const x = typeof h === 'object' ? h : { key: h, value: v }; lista.push({ key: String(x.key), value: String(x.value), disabled: false }); },
    upsert: (h, v) => { const x = typeof h === 'object' ? h : { key: h, value: v }; const a = achar(x.key); if (a) a.value = String(x.value); else headers.add(x); },
    remove: (k) => { for (let i = lista.length - 1; i >= 0; i--) if (lista[i].key.toLowerCase() === String(k).toLowerCase()) lista.splice(i, 1); },
    get: (k) => { const a = achar(k); return a ? a.value : undefined; },
    has: (k) => !!achar(k),
    toObject: () => Object.fromEntries(lista.filter((h) => !h.disabled).map((h) => [h.key, h.value])),
    each: (f) => lista.filter((h) => !h.disabled).forEach(f),
    all: () => lista.slice(),
  };
  let corpo = String(p.body || '');
  const request = { method: String(p.method || 'GET'), url: String(p.url || ''), headers };
  Object.defineProperty(request, 'body', {
    get() { return { mode: 'raw', raw: corpo, toString: () => corpo }; },
    set(v) { corpo = v == null ? '' : typeof v === 'string' ? v : v.raw !== undefined ? String(v.raw) : JSON.stringify(v); },
  });
  globalThis.__af_devolver = () => __af_dados.pedido && __af_pedido(JSON.stringify({
    method: String(request.method).toUpperCase(), url: String(request.url),
    headers: lista, body: corpo,
  }));

  // pm.response: só no script de depois
  const r = __af_dados.resposta;
  const resposta = r ? (() => {
    const h = (k) => { const l = String(k).toLowerCase(); const x = r.headers.find(([n]) => n.toLowerCase() === l); return x ? x[1] : undefined; };
    const o = {
      code: r.code, status: r.status, responseTime: r.tempo_ms, responseSize: r.body.length,
      headers: { get: h, has: (k) => h(k) !== undefined, toObject: () => Object.fromEntries(r.headers) },
      text: () => r.body,
      json: () => { try { return JSON.parse(r.body); } catch (e) { throw new Error('a resposta não é JSON: ' + e.message); } },
    };
    o.to = expect(o).to;
    return o;
  })() : undefined;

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
    info: { eventName: __af_dados.evento || 'prerequest', requestName: __af_dados.requisicao || '' },
    request, response: resposta,
    test, expect,
    sendRequest: () => semRede(),
  };
  globalThis.test = test;
  globalThis.expect = expect;
})();
"#;
// #endregion

#[cfg(test)]
mod testes {
    use super::*;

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
                    ..Default::default()
                }],
                production: None,
            }),
            tem_pasta: true,
            evento: "prerequest".into(),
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
        assert_eq!(s.ambiente, vec![("token".into(), Some("abc123456789".into()))]);
        assert_eq!(s.pasta, vec![("id".into(), Some("7".into()))]);
        assert_eq!(s.globais, vec![("g".into(), Some("true".into()))]);
        assert!(s.logs.iter().any(|l| l.tipo == "log" && l.texto == "{\n  \"a\": 1\n}"));
        assert!(s.logs.iter().any(|l| l.tipo == "warn" && l.texto == "cuidado"));
        assert!(s.logs.iter().any(|l| l.tipo == "error" && l.texto.contains("'nada' com valor nulo")));
        assert_eq!(s.testes.len(), 3);
        assert!(s.testes[0].ok && s.testes[2].ok);
        assert_eq!(s.testes[1].erro.as_deref(), Some("esperava 2, veio 1"));
        assert_eq!(s.pedido, None);
    }

    #[test]
    fn request_muda_e_response_le() {
        let mut e = entrada(
            "pm.request.headers.add({ key: 'X-Assinatura', value: 'abc' });\n\
             pm.request.headers.upsert({ key: 'Accept', value: 'text/plain' });\n\
             pm.request.headers.remove('X-Velho');\n\
             pm.request.url = pm.request.url + '?t=1';\n\
             pm.request.body = { a: pm.request.headers.get('accept') };\n\
             pm.test('nome', () => pm.expect(pm.info.requestName).to.equal('Login'));",
        );
        e.requisicao = "Login".into();
        e.pedido = Some(PedidoJs {
            method: "post".into(),
            url: "{{base}}/login".into(),
            headers: vec![
                HeaderJs { key: "Accept".into(), value: "*/*".into(), disabled: false },
                HeaderJs { key: "X-Velho".into(), value: "1".into(), disabled: false },
            ],
            body: String::new(),
        });
        let s = executar(&e);
        assert_eq!(s.erro, None, "{:?}", s.logs);
        assert!(s.testes.iter().all(|t| t.ok), "{:?}", s.testes);
        let p = s.pedido.expect("mudou");
        assert_eq!(p.method, "POST");
        assert_eq!(p.url, "{{base}}/login?t=1");
        assert_eq!(p.body, "{\"a\":\"text/plain\"}");
        let nomes: Vec<&str> = p.headers.iter().map(|h| h.key.as_str()).collect();
        assert_eq!(nomes, ["Accept", "X-Assinatura"]);

        let mut e = entrada(
            "pm.test('status', () => pm.response.to.have.status(200));\n\
             const d = pm.response.json(); pm.environment.set('token', d.token);\n\
             pm.test('header', () => pm.expect(pm.response.headers.get('content-type')).to.include('json'));\n\
             pm.test('tempo', () => pm.expect(pm.response.responseTime).to.be.below(1000));",
        );
        e.evento = "test".into();
        e.resposta = Some(RespostaJs {
            code: 200,
            status: "OK".into(),
            headers: vec![("Content-Type".into(), "application/json".into())],
            body: "{\"token\":\"t-1\"}".into(),
            tempo_ms: 12,
        });
        let s = executar(&e);
        assert_eq!(s.erro, None);
        assert!(s.testes.iter().all(|t| t.ok), "{:?}", s.testes);
        assert_eq!(s.ambiente, vec![("token".into(), Some("t-1".into()))]);
    }

    #[test]
    fn sem_rede_arquivo_nem_processo() {
        let s = executar(&entrada("await fetch('http://127.0.0.1:1/x');"));
        assert!(s.erro.as_deref().unwrap().starts_with("Sem rede no script: "), "{:?}", s.erro);
        let s = executar(&entrada("pm.sendRequest('http://127.0.0.1:1/x', () => {});"));
        assert!(s.erro.as_deref().unwrap().starts_with("Sem rede no script: "), "{:?}", s.erro);
        let s = executar(&entrada("require('fs')"));
        assert!(s.erro.as_deref().unwrap().contains("require não está definido"), "{:?}", s.erro);
        let s = executar(&entrada("Deno.readFile('x')"));
        assert!(s.erro.is_some());
        let s = executar(&entrada("typeof process"));
        assert_eq!(s.erro, None);
        let s = executar(&entrada("if (typeof process !== 'undefined' || typeof XMLHttpRequest !== 'undefined') throw new Error('vazou');"));
        assert_eq!(s.erro, None);
    }

    #[test]
    fn erros_em_portugues() {
        let s = executar(&entrada("naoExiste();"));
        assert!(s.erro.as_deref().unwrap().starts_with("Erro de referência: naoExiste não está definido"), "{:?}", s.erro);
        let s = executar(&entrada("let = ;"));
        assert!(s.erro.as_deref().unwrap().starts_with("Erro de sintaxe"), "{:?}", s.erro);
        let s = executar(&entrada("throw new Error('meu erro')"));
        assert_eq!(s.erro.as_deref(), Some("Erro: meu erro"));
        let s = executar(&entrada("function f() { return f(); } f();"));
        assert!(s.erro.is_some(), "recursão infinita para com erro");
        let s = executar(&entrada("await new Promise(() => {});"));
        assert_eq!(s.erro.as_deref(), Some("O script ficou esperando uma Promise que nunca terminou."));
        // Sem pasta: setVar vai às Globais com aviso; sem ambiente, setEnv também
        let s = executar(&Entrada { codigo: "aurafetch.setVar('v', 1); aurafetch.setEnv('k', 1)".into(), ..Default::default() });
        assert_eq!(s.globais, vec![("v".into(), Some("1".into())), ("k".into(), Some("1".into()))]);
        assert!(s.logs.iter().any(|l| l.texto.starts_with("A requisição não está numa pasta")));
        assert!(s.logs.iter().any(|l| l.texto.starts_with("Nenhum ambiente: 'k'")));
    }

    #[test]
    fn traduz_erros() {
        assert_eq!(traduzir("ReferenceError: x is not defined"), "Erro de referência: x não está definido");
        assert_eq!(traduzir("TypeError: not a callable function"), "Erro de tipo: não é uma função");
    }
}
