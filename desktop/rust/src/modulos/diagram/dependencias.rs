//! Dependências entre arquivos: lê os imports de JS/TS, Rust, Python e C/C++ e resolve para
//! arquivos do próprio projeto (o que vem de fora, como pacotes, fica de fora).

use std::collections::HashSet;

use crate::compartilhado::arquivos::pasta_de;

// #region Tipos
/// O que se sabe para resolver um import: os arquivos que existem no projeto.
pub struct Resolvedor<'a> {
    existentes: HashSet<&'a str>,
}
// #endregion

// #region Resolução
impl<'a> Resolvedor<'a> {
    // Monta o resolvedor a partir dos caminhos relativos do projeto
    pub fn novo(arquivos: impl IntoIterator<Item = &'a str>) -> Self {
        Self {
            existentes: arquivos.into_iter().collect(),
        }
    }

    // Arquivos do projeto que `relativo` importa, sem repetir e sem ele mesmo
    pub fn dependencias(&self, relativo: &str, conteudo: &str) -> Vec<String> {
        let extensao = relativo.rsplit_once('.').map_or("", |(_, e)| e);
        let mut achados: Vec<String> = match extensao {
            "js" | "jsx" | "ts" | "tsx" | "mjs" | "cjs" | "vue" | "svelte" => {
                especificadores_js(conteudo)
                    .iter()
                    .filter_map(|e| self.resolver_js(relativo, e))
                    .collect()
            }
            "rs" => self.resolver_rust(relativo, conteudo),
            "py" => self.resolver_python(relativo, conteudo),
            "c" | "h" | "cc" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" | "inl" => {
                self.resolver_c(relativo, conteudo)
            }
            _ => Vec::new(),
        };
        achados.retain(|a| a != relativo);
        achados.sort();
        achados.dedup();
        achados
    }

    // Resolve um import relativo (./x, ../x) ou com o atalho @/ (src/)
    fn resolver_js(&self, relativo: &str, especificador: &str) -> Option<String> {
        let base = if let Some(resto) = especificador.strip_prefix("@/") {
            format!("src/{resto}")
        } else if especificador.starts_with('.') {
            juntar(pasta_de(relativo), especificador)?
        } else {
            return None;
        };
        const EXTENSOES: [&str; 8] = ["ts", "tsx", "js", "jsx", "mjs", "cjs", "vue", "svelte"];
        if self.existe(&base) {
            return Some(base);
        }
        let sem_extensao = base.trim_end_matches(".js");
        for ext in EXTENSOES {
            for candidato in [
                format!("{sem_extensao}.{ext}"),
                format!("{base}/index.{ext}"),
            ] {
                if self.existe(&candidato) {
                    return Some(candidato);
                }
            }
        }
        None
    }

    // `mod x;` vira o arquivo do módulo; `use crate::x` vira o módulo x da raiz do crate
    fn resolver_rust(&self, relativo: &str, conteudo: &str) -> Vec<String> {
        let pasta = pasta_de(relativo);
        let nome = relativo.rsplit('/').next().unwrap_or(relativo);
        let pasta_filhos = match nome {
            "lib.rs" | "main.rs" | "mod.rs" => pasta.to_string(),
            _ => juntar_simples(pasta, nome.trim_end_matches(".rs")),
        };
        let raiz_crate = raiz_do_crate(relativo);
        let mut achados = Vec::new();
        for linha in conteudo.lines().map(str::trim) {
            if let Some(modulo) = declaracao_mod(linha) {
                let base = juntar_simples(&pasta_filhos, modulo);
                achados.extend(
                    self.primeiro_existente(&[format!("{base}.rs"), format!("{base}/mod.rs")]),
                );
            } else if let (Some(resto), Some(raiz)) =
                (linha.strip_prefix("use crate::"), raiz_crate.as_deref())
            {
                let mut base = raiz.to_string();
                let mut ultimo = None;
                for segmento in resto
                    .split("::")
                    .map(|s| s.trim_matches(|c: char| !c.is_alphanumeric() && c != '_'))
                {
                    if segmento.is_empty() {
                        break;
                    }
                    base = juntar_simples(&base, segmento);
                    match self.primeiro_existente(&[format!("{base}.rs"), format!("{base}/mod.rs")])
                    {
                        Some(achado) => ultimo = Some(achado),
                        None => break,
                    }
                }
                achados.extend(ultimo);
            }
        }
        achados
    }

    // `from .x import y`, `from pacote.mod import y` e `import pacote.mod`
    fn resolver_python(&self, relativo: &str, conteudo: &str) -> Vec<String> {
        let mut achados = Vec::new();
        for linha in conteudo.lines().map(str::trim) {
            let modulo = if let Some(resto) = linha.strip_prefix("from ") {
                resto.split_whitespace().next()
            } else if let Some(resto) = linha.strip_prefix("import ") {
                resto.split([',', ' ']).next()
            } else {
                None
            };
            let Some(modulo) = modulo.filter(|m| !m.is_empty()) else {
                continue;
            };
            let pontos = modulo.chars().take_while(|c| *c == '.').count();
            let caminho = modulo[pontos..].replace('.', "/");
            let mut bases = Vec::new();
            if pontos > 0 {
                let mut pasta = pasta_de(relativo).to_string();
                for _ in 1..pontos {
                    pasta = pasta_de(&pasta).to_string();
                }
                bases.push(juntar_simples(&pasta, &caminho));
            } else {
                bases.push(caminho.clone());
                bases.push(juntar_simples(pasta_de(relativo), &caminho));
            }
            for base in bases {
                if let Some(achado) =
                    self.primeiro_existente(&[format!("{base}.py"), format!("{base}/__init__.py")])
                {
                    achados.push(achado);
                    break;
                }
            }
        }
        achados
    }
}
// #endregion

// #region C e C++
impl Resolvedor<'_> {
    // Os #include "x" e <x> que existem no projeto: ao lado do arquivo, na raiz, em include/ ou src/
    fn resolver_c(&self, relativo: &str, conteudo: &str) -> Vec<String> {
        let pasta = pasta_de(relativo);
        conteudo
            .lines()
            .filter_map(incluido_c)
            .filter_map(|nome| {
                let candidatos: Vec<String> = [pasta, ".", "include", "src"]
                    .iter()
                    .filter_map(|base| juntar(base, nome))
                    .collect();
                self.primeiro_existente(&candidatos)
            })
            .collect()
    }
}

// O arquivo de uma linha `#include "x.h"` ou `# include <x/y.h>`
fn incluido_c(linha: &str) -> Option<&str> {
    let resto = linha
        .trim_start()
        .strip_prefix('#')?
        .trim_start()
        .strip_prefix("include")?
        .trim_start();
    let (abre, fecha) = match resto.chars().next()? {
        '"' => ('"', '"'),
        '<' => ('<', '>'),
        _ => return None,
    };
    let dentro = resto.strip_prefix(abre)?;
    dentro.split(fecha).next().filter(|n| !n.is_empty())
}
// #endregion

// #region Auxiliares
impl Resolvedor<'_> {
    // Diz se o caminho é um arquivo do projeto
    fn existe(&self, caminho: &str) -> bool {
        self.existentes.contains(caminho)
    }

    // O primeiro candidato que existe no projeto
    fn primeiro_existente(&self, candidatos: &[String]) -> Option<String> {
        candidatos.iter().find(|c| self.existe(c)).cloned()
    }
}

// Os textos entre aspas depois de `from`, `import` e `require(` de um fonte JS/TS
pub fn especificadores_js(conteudo: &str) -> Vec<String> {
    let mut achados = Vec::new();
    for linha in conteudo.lines().map(str::trim) {
        if linha.starts_with("//") || linha.starts_with('*') {
            continue;
        }
        for chave in [" from ", "import ", "import(", "require(", "export * from "] {
            let mut resto = linha;
            while let Some(posicao) = resto.find(chave) {
                resto = &resto[posicao + chave.len()..];
                if let Some(texto) = primeiro_texto_entre_aspas(resto) {
                    achados.push(texto.to_string());
                }
            }
        }
    }
    achados
}

// O texto da primeira aspa (simples, dupla ou crase), se ela vier logo no começo
fn primeiro_texto_entre_aspas(texto: &str) -> Option<&str> {
    let texto = texto.trim_start_matches([' ', '(']);
    let aspa = texto
        .chars()
        .next()
        .filter(|c| matches!(c, '\'' | '"' | '`'))?;
    let resto = &texto[1..];
    resto.find(aspa).map(|fim| &resto[..fim])
}

// O nome de `mod x;` (com `pub`, `pub(crate)`...), sem os módulos em linha (`mod x {`)
fn declaracao_mod(linha: &str) -> Option<&str> {
    let linha = linha
        .trim_start_matches("pub(crate) ")
        .trim_start_matches("pub(super) ")
        .trim_start_matches("pub ");
    let nome = linha.strip_prefix("mod ")?.strip_suffix(';')?.trim();
    nome.chars()
        .all(|c| c.is_alphanumeric() || c == '_')
        .then_some(nome)
}

// A pasta `src` do crate ao qual o arquivo Rust pertence
fn raiz_do_crate(relativo: &str) -> Option<String> {
    if relativo.starts_with("src/") {
        return Some("src".to_string());
    }
    relativo
        .find("/src/")
        .map(|i| relativo[..i + 4].to_string())
}

// Junta pasta e nome sem normalizar ("." é a raiz)
fn juntar_simples(pasta: &str, nome: &str) -> String {
    if pasta == "." || pasta.is_empty() {
        nome.to_string()
    } else {
        format!("{pasta}/{nome}")
    }
}

// Junta pasta e caminho relativo resolvendo `.` e `..`; sair da raiz dá None
fn juntar(pasta: &str, caminho: &str) -> Option<String> {
    let mut partes: Vec<&str> = if pasta == "." {
        Vec::new()
    } else {
        pasta.split('/').collect()
    };
    for parte in caminho.split('/') {
        match parte {
            "" | "." => {}
            ".." => {
                partes.pop()?;
            }
            outra => partes.push(outra),
        }
    }
    Some(partes.join("/"))
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn resolve_imports_js() {
        let r = Resolvedor::novo([
            "src/App.tsx",
            "src/util/data.ts",
            "src/comp/index.tsx",
            "src/a.js",
        ]);
        let fonte = "import x from './util/data';\nimport { Y } from \"./comp\";\nimport React from 'react';\nconst a = require('./a.js');";
        assert_eq!(
            r.dependencias("src/App.tsx", fonte),
            vec!["src/a.js", "src/comp/index.tsx", "src/util/data.ts"]
        );
    }

    #[test]
    fn resolve_mod_e_use_rust() {
        let r = Resolvedor::novo([
            "src/lib.rs",
            "src/forms/mod.rs",
            "src/forms/a.rs",
            "src/util.rs",
        ]);
        assert_eq!(
            r.dependencias("src/lib.rs", "pub mod forms;\nmod util;\nmod dentro {"),
            vec!["src/forms/mod.rs", "src/util.rs"]
        );
        assert_eq!(
            r.dependencias("src/forms/a.rs", "use crate::util::x;"),
            vec!["src/util.rs"]
        );
    }

    #[test]
    fn resolve_imports_python() {
        let r = Resolvedor::novo(["app/main.py", "app/servicos/__init__.py", "app/modelo.py"]);
        let fonte = "from .modelo import X\nimport app.servicos\nimport os";
        assert_eq!(
            r.dependencias("app/main.py", fonte),
            vec!["app/modelo.py", "app/servicos/__init__.py"]
        );
    }

    #[test]
    fn resolve_includes_c() {
        let r = Resolvedor::novo(["src/main.c", "src/util.h", "include/lib/api.h", "stdio.h"]);
        let codigo = "#include \"util.h\"\n#  include <lib/api.h>\n#include <stdio.h>\n#include <naoexiste.h>\n";
        assert_eq!(
            r.dependencias("src/main.c", codigo),
            ["include/lib/api.h", "src/util.h", "stdio.h"]
        );
    }
}
// #endregion
