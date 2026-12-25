//! O RESUMO.md: o mapa do projeto em uma página (stack, estrutura e pontos de entrada),
//! para dar contexto a quem chega (pessoa ou LLM) antes do código.

use std::collections::BTreeMap;
use std::path::Path;

use crate::compartilhado::arquivos::{ArquivoProjeto, pasta_de};

// #region Tipos
/// Um sinal de stack: o arquivo que o denuncia e o que ele quer dizer.
const MANIFESTOS: [(&str, &str); 12] = [
    ("package.json", "Node.js / JavaScript"),
    ("tsconfig.json", "TypeScript"),
    ("Cargo.toml", "Rust"),
    ("pyproject.toml", "Python"),
    ("requirements.txt", "Python"),
    ("go.mod", "Go"),
    ("composer.json", "PHP"),
    ("pom.xml", "Java (Maven)"),
    ("build.gradle", "Java/Kotlin (Gradle)"),
    ("Dockerfile", "Docker"),
    ("tauri.conf.json", "Tauri"),
    (".aylisproj", "Aylis"),
];

/// Bibliotecas do package.json que vale citar na stack.
const BIBLIOTECAS_JS: [(&str, &str); 12] = [
    ("react", "React"),
    ("vue", "Vue"),
    ("svelte", "Svelte"),
    ("@angular/core", "Angular"),
    ("next", "Next.js"),
    ("nuxt", "Nuxt"),
    ("vite", "Vite"),
    ("tailwindcss", "Tailwind CSS"),
    ("@tauri-apps/api", "Tauri (front)"),
    ("electron", "Electron"),
    ("express", "Express"),
    ("cypress", "Cypress"),
];

/// Arquivos que costumam ser por onde o programa começa.
const ENTRADAS: [&str; 14] = [
    "index.html",
    "src/main.ts",
    "src/main.tsx",
    "src/main.js",
    "src/index.ts",
    "src/index.tsx",
    "src/App.tsx",
    "src/App.vue",
    "src/main.rs",
    "src/lib.rs",
    "main.py",
    "app.py",
    "manage.py",
    "main.go",
];
// #endregion

// #region Geração
// Monta o RESUMO.md a partir dos arquivos já listados pelo Ingest: as contas (estrutura,
// maiores) são só dos incluídos no texto, como na situação da tela; os omitidos aparecem à parte
pub fn gerar_resumo(
    raiz: &Path,
    nome: &str,
    todos: &[ArquivoProjeto],
    omitidos: &[String],
    tokens: usize,
) -> String {
    let incluidos: Vec<ArquivoProjeto> = todos
        .iter()
        .filter(|a| !omitidos.contains(&a.relativo))
        .cloned()
        .collect();
    let arquivos = incluidos.as_slice();
    let mut texto = format!("# {nome} — resumo do projeto\n\n");
    texto.push_str(&format!(
        "{} de texto no Ingest, cerca de {} tokens no total.\n",
        crate::compartilhado::texto::plural(arquivos.len(), "arquivo", "arquivos"),
        crate::compartilhado::texto::milhar(tokens)
    ));
    if !omitidos.is_empty() {
        texto.push_str(&format!(
            "{} só na árvore (grande demais ou sem valor para o LLM): {}.\n",
            crate::compartilhado::texto::plural(omitidos.len(), "arquivo", "arquivos"),
            omitidos
                .iter()
                .map(|o| format!("`{o}`"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    texto.push('\n');
    texto.push_str("## Stack\n\n");
    // A stack olha todos os arquivos: um manifesto omitido também denuncia a tecnologia
    for item in stack(raiz, todos) {
        texto.push_str(&format!("- {item}\n"));
    }
    texto.push_str("\n## Estrutura\n\n| Pasta | Arquivos | Linhas |\n|---|---:|---:|\n");
    for (pasta, (quantidade, linhas)) in estrutura(arquivos) {
        texto.push_str(&format!("| `{pasta}` | {quantidade} | {linhas} |\n"));
    }
    texto.push_str("\n## Pontos de entrada\n\n");
    let entradas = pontos_de_entrada(raiz, arquivos);
    if entradas.is_empty() {
        texto.push_str("- (nenhum dos pontos de entrada conhecidos)\n");
    }
    for entrada in entradas {
        texto.push_str(&format!("- {entrada}\n"));
    }
    texto.push_str("\n## Maiores arquivos\n\n");
    for (caminho, linhas) in maiores(arquivos, 10) {
        texto.push_str(&format!(
            "- `{caminho}` — {}\n",
            crate::compartilhado::texto::plural(linhas, "linha", "linhas")
        ));
    }
    texto
}
// #endregion

// #region Stack
// As tecnologias denunciadas pelos manifestos e pelas dependências do package.json
fn stack(raiz: &Path, arquivos: &[ArquivoProjeto]) -> Vec<String> {
    let mut achados: Vec<String> = Vec::new();
    for (manifesto, tecnologia) in MANIFESTOS {
        let tem = arquivos.iter().any(|a| {
            let nome = a.relativo.rsplit('/').next().unwrap_or(&a.relativo);
            nome == manifesto || (manifesto.starts_with('.') && nome.ends_with(manifesto))
        });
        if tem && !achados.iter().any(|t| t == tecnologia) {
            achados.push(tecnologia.to_string());
        }
    }
    if let Ok(pacote) = std::fs::read_to_string(raiz.join("package.json")) {
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&pacote) {
            for secao in ["dependencies", "devDependencies"] {
                for (biblioteca, nome) in BIBLIOTECAS_JS {
                    if let Some(versao) = json[secao][biblioteca].as_str() {
                        achados.push(format!("{nome} {versao}"));
                    }
                }
            }
        }
    }
    if achados.is_empty() {
        achados.push("(não identificada)".to_string());
    }
    achados
}
// #endregion

// #region Estrutura
// Arquivos e linhas por pasta de primeiro nível ("." para a raiz)
fn estrutura(arquivos: &[ArquivoProjeto]) -> BTreeMap<String, (usize, usize)> {
    let mut mapa: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for arquivo in arquivos {
        let topo = arquivo
            .relativo
            .split_once('/')
            .map_or(".".to_string(), |(p, _)| format!("{p}/"));
        let item = mapa.entry(topo).or_default();
        item.0 += 1;
        item.1 += linhas(arquivo);
    }
    mapa
}

// Os pontos de entrada conhecidos que existem, mais os scripts do package.json e os binários Rust
fn pontos_de_entrada(raiz: &Path, arquivos: &[ArquivoProjeto]) -> Vec<String> {
    let mut entradas: Vec<String> = Vec::new();
    for arquivo in arquivos {
        let caminho = arquivo.relativo.as_str();
        let conhecido = ENTRADAS
            .iter()
            .any(|e| caminho == *e || caminho.ends_with(&format!("/{e}")));
        if conhecido && pasta_de(caminho).split('/').count() <= 3 {
            entradas.push(format!("`{caminho}`"));
        }
    }
    if let Ok(pacote) = std::fs::read_to_string(raiz.join("package.json")) {
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&pacote) {
            if let Some(scripts) = json["scripts"].as_object() {
                for (nome, comando) in scripts {
                    entradas.push(format!(
                        "`npm run {nome}` → `{}`",
                        comando.as_str().unwrap_or_default()
                    ));
                }
            }
        }
    }
    entradas
}

// Os n arquivos com mais linhas
fn maiores(arquivos: &[ArquivoProjeto], n: usize) -> Vec<(String, usize)> {
    let mut lista: Vec<(String, usize)> = arquivos
        .iter()
        .map(|a| (a.relativo.clone(), linhas(a)))
        .collect();
    lista.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    lista.truncate(n);
    lista
}
// #endregion

// #region Auxiliares
// Linhas de um arquivo (0 se não der para ler)
fn linhas(arquivo: &ArquivoProjeto) -> usize {
    std::fs::read_to_string(&arquivo.absoluto).map_or(0, |c| c.lines().count())
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use crate::compartilhado::arquivos::listar_arquivos;

    #[test]
    fn resume_projeto_vite() {
        let raiz = std::env::temp_dir().join(format!("aurafetch-resumo-{}", std::process::id()));
        std::fs::create_dir_all(raiz.join("src")).unwrap();
        let pacote = r#"{"scripts":{"dev":"vite"},"dependencies":{"react":"^18.2.0"},"devDependencies":{"vite":"^5.0.0"}}"#;
        std::fs::write(raiz.join("package.json"), pacote).unwrap();
        std::fs::write(raiz.join("src/main.tsx"), "a\nb\nc\n").unwrap();
        let arquivos = listar_arquivos(&raiz).unwrap();
        let resumo = gerar_resumo(&raiz, "demo", &arquivos, &[], 42);
        std::fs::remove_dir_all(&raiz).ok();
        assert!(resumo.contains("- React ^18.2.0"));
        assert!(resumo.contains("- Vite ^5.0.0"));
        assert!(resumo.contains("`src/main.tsx`"));
        assert!(resumo.contains("`npm run dev` → `vite`"));
        assert!(resumo.contains("| `src/` | 1 | 3 |"));
    }
}
// #endregion
