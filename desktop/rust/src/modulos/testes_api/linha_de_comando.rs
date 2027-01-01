//! A linha de comando, sem abrir janela: `aura_fetch testar suites/ --ambiente dev`.
//! Sai com 0 se tudo passou, 1 se algo falhou e 2 se o comando estava errado.

use std::io::{IsTerminal, Read};
use std::path::PathBuf;

use super::execucao::{self, Entrada, Opcoes};
use super::{historico, relatorio, suite, variaveis};

// #region Tipos
/// O texto de ajuda.
pub const AJUDA: &str = "\
Uso: aura_fetch testar <suíte.yaml | pasta>... [opções]

Roda suítes de testes de API sem abrir a janela.

Opções:
  -a, --ambiente NOME       ambiente da suíte (dev, homolog…)
  -c, --caso NOME           só este caso (o preparo e a limpeza rodam)
  -p, --paralelo N          até N suítes ao mesmo tempo (padrão 1)
  -f, --parar-na-falha      para na primeira falha
      --atualizar-snapshots aceita as respostas de agora como snapshot
      --html ARQUIVO        grava o relatório HTML
      --junit ARQUIVO       grava o relatório JUnit XML (para o CI)
      --sem-cores           sem cores no terminal
      --sem-historico       não grava no histórico do app
  -h, --ajuda               mostra esta ajuda

Segredos: \"chaveiro:nome\" na suíte lê do chaveiro do sistema; no CI use \"env:NOME\".
Para guardar um segredo no chaveiro: echo -n valor | aura_fetch segredo NOME

Saída: 0 tudo passou · 1 algo falhou · 2 comando ou suíte inválidos.
";

/// O comando lido dos argumentos.
#[derive(Debug, Default, PartialEq)]
pub struct Comando {
    pub alvos: Vec<PathBuf>,
    pub ambiente: Option<String>,
    pub caso: Option<String>,
    pub paralelo: usize,
    pub parar_na_falha: bool,
    pub atualizar_snapshots: bool,
    pub html: Option<PathBuf>,
    pub junit: Option<PathBuf>,
    pub sem_cores: bool,
    pub sem_historico: bool,
    pub ajuda: bool,
}
// #endregion

// #region Entrada
// A ajuda do aura_fetch inteiro: abrir a janela, testar e segredo
pub fn ajuda_geral() -> String {
    format!(
        "AuraFetch\n\nUso:\n  aura_fetch                  abre a janela\n  aura_fetch testar ...       roda suítes de testes de API no terminal\n  aura_fetch segredo NOME     guarda um segredo no chaveiro do sistema\n  aura_fetch ajuda            esta ajuda\n\n{AJUDA}"
    )
}

// Os argumentos depois de "testar" viram o comando
pub fn ler_argumentos(args: &[String]) -> Result<Comando, String> {
    let mut c = Comando {
        paralelo: 1,
        ..Default::default()
    };
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let mut valor = |nome: &str| -> Result<String, String> {
            i += 1;
            args.get(i)
                .cloned()
                .ok_or_else(|| format!("{nome} precisa de um valor."))
        };
        match a {
            "-a" | "--ambiente" => c.ambiente = Some(valor(a)?),
            "-c" | "--caso" => c.caso = Some(valor(a)?),
            "-p" | "--paralelo" => {
                let v = valor(a)?;
                c.paralelo = v
                    .parse::<usize>()
                    .ok()
                    .filter(|n| (1..=32).contains(n))
                    .ok_or_else(|| format!("--paralelo {v}: use um número de 1 a 32."))?;
            }
            "-f" | "--parar-na-falha" => c.parar_na_falha = true,
            "--atualizar-snapshots" => c.atualizar_snapshots = true,
            "--html" => c.html = Some(PathBuf::from(valor(a)?)),
            "--junit" => c.junit = Some(PathBuf::from(valor(a)?)),
            "--sem-cores" => c.sem_cores = true,
            "--sem-historico" => c.sem_historico = true,
            "-h" | "--ajuda" | "--help" => c.ajuda = true,
            outro if outro.starts_with('-') => return Err(format!("Opção desconhecida: {outro}")),
            alvo => c.alvos.push(PathBuf::from(alvo)),
        }
        i += 1;
    }
    if c.alvos.is_empty() && !c.ajuda {
        return Err("Diga qual suíte (arquivo .yaml) ou pasta rodar.".into());
    }
    Ok(c)
}

// As suítes dos alvos (pasta: todas as de dentro); erro de leitura para tudo
pub fn carregar(alvos: &[PathBuf]) -> Result<Vec<Entrada>, String> {
    let mut entradas = Vec::new();
    for alvo in alvos {
        // Caminho que não existe e parece pasta (termina em / ou não tem extensão de suíte):
        // o erro diz "a pasta não existe" (QA r6: dizia "o arquivo não existe")
        let parece_pasta = !alvo.exists()
            && (alvo.to_string_lossy().ends_with(std::path::MAIN_SEPARATOR)
                || alvo.to_string_lossy().ends_with('/')
                || !matches!(
                    alvo.extension().and_then(|e| e.to_str()),
                    Some("yaml" | "yml" | "json")
                ));
        let arquivos = if alvo.is_dir() || parece_pasta {
            suite::arquivos_da_pasta(alvo)?
        } else {
            vec![alvo.clone()]
        };
        if arquivos.is_empty() {
            return Err(format!(
                "{}: nenhuma suíte (.yaml, .yml ou .json) na pasta.",
                alvo.display()
            ));
        }
        for a in arquivos {
            entradas.push(Entrada {
                suite: suite::ler_arquivo(&a)?,
                arquivo: Some(a),
            });
        }
    }
    Ok(entradas)
}
// #endregion

// #region Execução
// Roda `aura_fetch testar …` e devolve o código de saída
pub fn testar(args: &[String]) -> i32 {
    let comando = match ler_argumentos(args) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}\n\n{AJUDA}");
            return 2;
        }
    };
    if comando.ajuda {
        print!("{AJUDA}");
        return 0;
    }
    let entradas = match carregar(&comando.alvos) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let cores = !comando.sem_cores
        && std::io::stdout().is_terminal()
        && std::env::var_os("NO_COLOR").is_none();
    let opcoes = Opcoes {
        ambiente: comando.ambiente.clone(),
        paralelo: comando.paralelo,
        parar_na_falha: comando.parar_na_falha,
        atualizar_snapshots: comando.atualizar_snapshots,
        so_caso: comando.caso.clone(),
        ..Default::default()
    };
    vigiar_ctrl_c(opcoes.interromper.clone());
    // Ambiente que nenhuma suíte tem é erro de comando (2), não falha de teste
    // Nenhuma suíte com ambientes: o -a é ignorado (como na tela), com um aviso
    if let Some(amb) = &comando.ambiente
        && entradas.iter().all(|e| e.suite.ambientes.is_empty())
    {
        eprintln!("Aviso: nenhuma suíte tem ambientes; \"-a {amb}\" foi ignorado.");
    } else if let Some(amb) = &comando.ambiente
        && !entradas.iter().any(|e| e.suite.ambientes.contains_key(amb))
    {
        let mut todos: Vec<&str> = entradas
            .iter()
            .flat_map(|e| e.suite.ambientes.keys().map(String::as_str))
            .collect();
        todos.sort();
        todos.dedup();
        let lista = if todos.is_empty() {
            "nenhum".to_string()
        } else {
            todos.join(", ")
        };
        eprintln!("Nenhuma suíte tem o ambiente \"{amb}\" (há: {lista}).");
        return 2;
    }
    if let Some(nome) = &comando.caso
        && !entradas
            .iter()
            .any(|e| e.suite.casos.iter().any(|c| &c.nome == nome))
    {
        eprintln!("Nenhuma suíte tem o caso \"{nome}\".");
        return 2;
    }
    let andamento = |suite: &str, c: &execucao::ResultadoCaso| {
        if !cores {
            return;
        }
        let marca = if c.pulado.is_some() {
            "○"
        } else if c.passou {
            "✓"
        } else {
            "✗"
        };
        eprint!("\r\x1b[2K{marca} {suite} · {}", c.nome);
    };
    let execucao = execucao::rodar(
        entradas,
        &opcoes,
        &variaveis::segredo_do_chaveiro,
        &andamento,
    );
    if cores {
        eprint!("\r\x1b[2K");
    }
    print!("{}", relatorio::texto(&execucao, cores));
    let interrompida = opcoes
        .interromper
        .load(std::sync::atomic::Ordering::Relaxed);
    if interrompida {
        eprintln!("Interrompido (Ctrl+C): a limpeza rodou; os casos que faltavam foram pulados.");
    }
    let mut codigo = if interrompida {
        130
    } else if execucao.passou() {
        0
    } else {
        1
    };
    for (destino, conteudo) in [
        (
            &comando.html,
            comando.html.as_ref().map(|_| relatorio::html(&execucao)),
        ),
        (
            &comando.junit,
            comando.junit.as_ref().map(|_| relatorio::junit(&execucao)),
        ),
    ] {
        if let (Some(arquivo), Some(texto)) = (destino, conteudo) {
            match std::fs::write(arquivo, texto) {
                Ok(()) => println!("Relatório: {}", arquivo.display()),
                Err(e) => {
                    eprintln!(
                        "{}",
                        crate::compartilhado::arquivo::erro_gravacao(
                            &e,
                            &arquivo.to_string_lossy()
                        )
                    );
                    codigo = codigo.max(2);
                }
            }
        }
    }
    if !comando.sem_historico
        && let Ok(pasta) = historico::pasta_padrao()
        && let Err(e) = historico::gravar(&pasta, &execucao)
    {
        eprintln!("Histórico: {e}");
    }
    codigo
}

// Ctrl+C: a 1ª vez pede para parar (a limpeza roda); a 2ª sai na hora com 130
#[cfg(unix)]
fn vigiar_ctrl_c(interromper: std::sync::Arc<std::sync::atomic::AtomicBool>) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static VEZES: AtomicUsize = AtomicUsize::new(0);
    let aviso: &'static [u8] =
        "\nParando: rodando a limpeza (depois). Ctrl+C de novo sai na hora.\n".as_bytes();
    // SAFETY: o tratador só mexe em atômicos e chama write/_exit, que podem rodar num sinal
    let _ = unsafe {
        signal_hook_registry::register(libc::SIGINT, move || {
            if VEZES.fetch_add(1, Ordering::SeqCst) == 0 {
                interromper.store(true, Ordering::SeqCst);
                libc::write(2, aviso.as_ptr().cast(), aviso.len());
            } else {
                libc::_exit(130);
            }
        })
    };
}

// Windows: o mesmo combinado (1ª vez para e limpa, a 2ª deixa o sistema encerrar)
#[cfg(windows)]
fn vigiar_ctrl_c(interromper: std::sync::Arc<std::sync::atomic::AtomicBool>) {
    use std::sync::atomic::{AtomicBool, Ordering};
    use windows_sys::Win32::System::Console::{CTRL_C_EVENT, SetConsoleCtrlHandler};
    static PARAR: std::sync::OnceLock<std::sync::Arc<AtomicBool>> = std::sync::OnceLock::new();
    // Roda numa thread do sistema; devolver 1 diz que o evento foi tratado
    unsafe extern "system" fn tratar(evento: u32) -> windows_sys::core::BOOL {
        match PARAR.get() {
            Some(p) if evento == CTRL_C_EVENT && !p.swap(true, Ordering::SeqCst) => {
                eprintln!("\nParando: rodando a limpeza (depois). Ctrl+C de novo sai na hora.");
                1
            }
            Some(_) if evento == CTRL_C_EVENT => std::process::exit(130),
            _ => 0,
        }
    }
    let _ = PARAR.set(interromper);
    // SAFETY: a função é estática e só mexe em atômicos e na saída de erro
    unsafe { SetConsoleCtrlHandler(Some(tratar), 1) };
}

// Nos outros sistemas, o Ctrl+C segue o padrão (sai na hora)
#[cfg(not(any(unix, windows)))]
fn vigiar_ctrl_c(_interromper: std::sync::Arc<std::sync::atomic::AtomicBool>) {}

// Os comandos de terminal (testar, segredo, ajuda); None: não é um deles
pub fn executar(args: &[String]) -> Option<i32> {
    match args.first().map(String::as_str) {
        Some("testar") => Some(testar(&args[1..])),
        // Ajuda no terminal, sem abrir a janela (QA r7: --help abria a janela e "ajuda" era erro)
        Some("--help" | "-h" | "--ajuda" | "ajuda" | "help") => {
            print!("{}", ajuda_geral());
            Some(0)
        }
        Some("segredo") => Some(segredo(&args[1..])),
        // Subcomando que não existe é erro (no CI, abrir a janela deixaria o job pendurado)
        Some(outro) if !outro.starts_with('-') && !outro.contains(['/', '\\', '.']) => {
            eprintln!(
                "Comando desconhecido: \"{outro}\". Use \"aura_fetch testar ...\" ou \"aura_fetch segredo NOME\" (sem argumentos, abre a janela)."
            );
            Some(2)
        }
        _ => None,
    }
}

// `aura_fetch segredo NOME`: guarda no chaveiro o valor lido da entrada padrão
pub fn segredo(args: &[String]) -> i32 {
    const USO: &str =
        "Uso: echo -n valor | aura_fetch segredo NOME\n     aura_fetch segredo --apagar NOME";
    // `--apagar NOME` (ou `NOME --apagar`): tira o segredo do chaveiro
    if args.iter().any(|a| a == "--apagar") {
        let nomes: Vec<&String> = args.iter().filter(|a| *a != "--apagar").collect();
        let [nome] = nomes.as_slice() else {
            eprintln!("{USO}");
            return 2;
        };
        if nome.starts_with('-') || nome.trim().is_empty() {
            eprintln!("{USO}");
            return 2;
        }
        return match variaveis::apagar_segredo(nome) {
            Ok(true) => {
                println!("Apagado do chaveiro: \"{nome}\".");
                0
            }
            Ok(false) => {
                eprintln!("Não há segredo \"{nome}\" no chaveiro: nada foi apagado.");
                1
            }
            Err(e) => {
                eprintln!("{e}");
                1
            }
        };
    }
    let Some(nome) = args.first().filter(|n| !n.starts_with('-')) else {
        eprintln!("{USO}");
        return 2;
    };
    let mut valor = String::new();
    if std::io::stdin().is_terminal() {
        let fim = if cfg!(windows) { "Ctrl+Z e Enter numa linha nova" } else { "Ctrl+D" };
        eprintln!("Digite o valor e tecle {fim}:");
    }
    if std::io::stdin().read_to_string(&mut valor).is_err() {
        eprintln!("Não li a entrada padrão.");
        return 2;
    }
    let valor = valor.trim_end_matches(['\n', '\r']);
    if valor.is_empty() {
        eprintln!("O valor está vazio: nada foi guardado.");
        return 2;
    }
    match variaveis::guardar_segredo(nome, valor) {
        Ok(()) => {
            println!("Guardado no chaveiro: \"{nome}\" (use chaveiro:{nome} na suíte).");
            0
        }
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // Argumentos lidos; os errados explicam
    #[test]
    fn argumentos() {
        let a = |s: &str| s.split_whitespace().map(String::from).collect::<Vec<_>>();
        let c = ler_argumentos(&a("suites -a dev -p 4 -f --junit r.xml")).unwrap();
        assert_eq!(c.alvos, vec![PathBuf::from("suites")]);
        assert_eq!(
            (c.ambiente.as_deref(), c.paralelo, c.parar_na_falha),
            (Some("dev"), 4, true)
        );
        assert_eq!(c.junit, Some(PathBuf::from("r.xml")));
        assert!(ler_argumentos(&a("x -p 0")).unwrap_err().contains("1 a 32"));
        assert!(
            ler_argumentos(&a("x --nada"))
                .unwrap_err()
                .contains("desconhecida")
        );
        assert!(
            ler_argumentos(&a("-a dev"))
                .unwrap_err()
                .contains("qual suíte")
        );
        assert!(
            ler_argumentos(&a("x -a"))
                .unwrap_err()
                .contains("precisa de um valor")
        );
    }
}
// #endregion
