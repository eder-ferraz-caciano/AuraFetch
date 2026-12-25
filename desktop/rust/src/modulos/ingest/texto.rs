//! O texto do Ingest: cabeçalho, árvore de pastas e o conteúdo de cada arquivo, no formato
//! que os LLMs leem bem (separador com o caminho antes de cada arquivo).

use std::collections::BTreeMap;
use std::path::Path;

use super::tokens::contar_tokens;
use crate::compartilhado::arquivos::{ArquivoProjeto, Varredura, listar_arquivos_com};

// #region Tipos
/// O resultado do Ingest.
#[derive(Debug, Clone, Default)]
pub struct Ingest {
    pub nome: String,
    pub texto: String,
    pub arquivos: Vec<ArquivoProjeto>,
    pub incluidos: usize,
    pub omitidos: Vec<String>,
    pub tokens: usize,
}

/// Arquivos que só fazem volume para o LLM (travas de dependências).
const SEM_VALOR: [&str; 7] = [
    "package-lock.json",
    "yarn.lock",
    "pnpm-lock.yaml",
    "Cargo.lock",
    "poetry.lock",
    "composer.lock",
    "bun.lockb",
];

/// Arquivo maior que isto entra só na árvore.
const LIMITE_BYTES: u64 = 512 * 1024;

const SEPARADOR: &str = "================================================";
// #endregion

// #region Geração
// Lê a pasta e monta o texto completo (árvore + arquivos) com a contagem de tokens
pub fn gerar(raiz: &Path) -> Result<Ingest, String> {
    gerar_com(raiz, &Varredura::default())
}

// Gera com o controle da tela (progresso e cancelar)
pub fn gerar_com(raiz: &Path, controle: &Varredura) -> Result<Ingest, String> {
    let arquivos = listar_arquivos_com(raiz, controle)?;
    let nome = raiz.file_name().map_or_else(
        || raiz.display().to_string(),
        |n| n.to_string_lossy().to_string(),
    );
    let mut corpo = String::new();
    let mut omitidos = Vec::new();
    let mut incluidos = 0;
    for arquivo in &arquivos {
        let nome_arquivo = arquivo
            .relativo
            .rsplit('/')
            .next()
            .unwrap_or(&arquivo.relativo);
        if SEM_VALOR.contains(&nome_arquivo) || arquivo.bytes > LIMITE_BYTES {
            omitidos.push(arquivo.relativo.clone());
            continue;
        }
        let Ok(conteudo) = std::fs::read_to_string(&arquivo.absoluto) else {
            omitidos.push(arquivo.relativo.clone());
            continue;
        };
        corpo.push_str(&format!(
            "{SEPARADOR}\nARQUIVO: {}\n{SEPARADOR}\n",
            arquivo.relativo
        ));
        corpo.push_str(conteudo.trim_end());
        corpo.push_str("\n\n");
        incluidos += 1;
    }
    let arvore = arvore(&nome, arquivos.iter().map(|a| a.relativo.as_str()));
    let tokens = contar_tokens(&arvore) + contar_tokens(&corpo);
    let mut texto = format!(
        "Projeto: {nome}\nArquivos incluídos: {incluidos}\nTokens: {}\n",
        crate::compartilhado::texto::milhar(tokens)
    );
    if !omitidos.is_empty() {
        texto.push_str(&format!(
            "Só na árvore (travas, grandes ou ilegíveis): {}\n",
            omitidos.join(", ")
        ));
    }
    texto.push_str(&format!("\nEstrutura:\n{arvore}\n"));
    texto.push_str(&corpo);
    Ok(Ingest {
        nome,
        texto,
        arquivos,
        incluidos,
        omitidos,
        tokens,
    })
}
// #endregion

// #region Árvore
/// Um nível da árvore: subpastas (ordenadas) e arquivos.
#[derive(Default)]
struct Pasta<'a> {
    pastas: BTreeMap<&'a str, Pasta<'a>>,
    arquivos: Vec<&'a str>,
}

// Desenha a árvore de pastas com ├── e └──, pastas antes dos arquivos
pub fn arvore<'a>(nome: &str, caminhos: impl IntoIterator<Item = &'a str>) -> String {
    let mut raiz = Pasta::default();
    for caminho in caminhos {
        let mut atual = &mut raiz;
        let mut partes = caminho.split('/').peekable();
        while let Some(parte) = partes.next() {
            if partes.peek().is_some() {
                atual = atual.pastas.entry(parte).or_default();
            } else {
                atual.arquivos.push(parte);
            }
        }
    }
    let mut texto = format!("└── {nome}/\n");
    desenhar(&raiz, "    ", &mut texto);
    texto
}

// Escreve um nível da árvore com o recuo dado
fn desenhar(pasta: &Pasta, recuo: &str, texto: &mut String) {
    let total = pasta.pastas.len() + pasta.arquivos.len();
    let itens = pasta
        .pastas
        .iter()
        .map(|(n, p)| (*n, Some(p)))
        .chain(pasta.arquivos.iter().map(|n| (*n, None)));
    for (i, (nome, filha)) in itens.enumerate() {
        let ultimo = i + 1 == total;
        let ramo = if ultimo { "└── " } else { "├── " };
        match filha {
            Some(filha) => {
                texto.push_str(&format!("{recuo}{ramo}{nome}/\n"));
                desenhar(
                    filha,
                    &format!("{recuo}{}", if ultimo { "    " } else { "│   " }),
                    texto,
                );
            }
            None => texto.push_str(&format!("{recuo}{ramo}{nome}\n")),
        }
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn desenha_arvore() {
        let texto = arvore("demo", ["README.md", "src/a.ts", "src/util/b.ts"]);
        let esperado = "└── demo/\n    ├── src/\n    │   ├── util/\n    │   │   └── b.ts\n    │   └── a.ts\n    └── README.md\n";
        assert_eq!(texto, esperado);
    }

    #[test]
    fn gera_texto_sem_travas_nem_binarios() {
        let raiz = std::env::temp_dir().join(format!("aurafetch-ingest-{}", std::process::id()));
        std::fs::create_dir_all(raiz.join("src")).unwrap();
        std::fs::write(raiz.join("src/a.ts"), "export const a = 1;\n").unwrap();
        std::fs::write(raiz.join("package-lock.json"), "{}").unwrap();
        std::fs::write(raiz.join("logo.png"), [0u8, 159, 146]).unwrap();
        let ingest = gerar(&raiz).unwrap();
        std::fs::remove_dir_all(&raiz).ok();
        assert_eq!(ingest.incluidos, 1);
        assert_eq!(ingest.omitidos, vec!["package-lock.json"]);
        assert!(ingest.texto.contains("ARQUIVO: src/a.ts\n"));
        assert!(!ingest.texto.contains("logo.png"));
        assert!(ingest.tokens > 0);
    }
}
// #endregion
