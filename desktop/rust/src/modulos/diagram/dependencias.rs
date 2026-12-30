//! Dependências entre arquivos: lê os imports de JS/TS, Rust, Python, C/C++, Go, Java/Kotlin,
//! PHP e C# e resolve para arquivos do próprio projeto (o que vem de fora, como pacotes, fica
//! de fora).

use std::collections::{HashMap, HashSet};

use crate::compartilhado::arquivos::pasta_de;

// #region Tipos
/// O que se sabe para resolver um import: os arquivos que existem no projeto.
pub struct Resolvedor<'a> {
    existentes: HashSet<&'a str>,
    /// Os arquivos pelo nome sem extensão (`User` → `app/Models/User.php`), para os imports
    /// por pacote (Java, Kotlin, PHP).
    por_nome: HashMap<String, Vec<&'a str>>,
    /// As pastas pelo último nome (`servicos` → `internal/servicos`), com os arquivos de cada
    /// uma, para os imports por pasta (Go, C#).
    por_pasta: HashMap<String, Vec<(&'a str, Vec<&'a str>)>>,
}
// #endregion

// #region Resolução
impl<'a> Resolvedor<'a> {
    // Monta o resolvedor a partir dos caminhos relativos do projeto
    pub fn novo(arquivos: impl IntoIterator<Item = &'a str>) -> Self {
        let existentes: HashSet<&'a str> = arquivos.into_iter().collect();
        let mut por_nome: HashMap<String, Vec<&'a str>> = HashMap::new();
        let mut pastas: HashMap<&'a str, Vec<&'a str>> = HashMap::new();
        for &arquivo in &existentes {
            let nome = arquivo.rsplit('/').next().unwrap_or(arquivo);
            let tronco = nome.split_once('.').map_or(nome, |(t, _)| t);
            por_nome
                .entry(tronco.to_lowercase())
                .or_default()
                .push(arquivo);
            pastas.entry(pasta_de(arquivo)).or_default().push(arquivo);
        }
        let mut por_pasta: HashMap<String, Vec<(&'a str, Vec<&'a str>)>> = HashMap::new();
        for (pasta, mut lista) in pastas {
            lista.sort_unstable();
            let ultimo = pasta.rsplit('/').next().unwrap_or(pasta).to_lowercase();
            por_pasta.entry(ultimo).or_default().push((pasta, lista));
        }
        Self {
            existentes,
            por_nome,
            por_pasta,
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
            "go" => self.resolver_go(conteudo),
            "java" | "kt" | "kts" | "scala" => self.resolver_jvm(conteudo),
            "php" => self.resolver_php(relativo, conteudo),
            "cs" => self.resolver_cs(conteudo),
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
        // Sem `src/` no caminho: a pasta analisada é a própria `src` (tem lib.rs ou main.rs)
        let raiz_crate = raiz_do_crate(relativo)
            .or_else(|| (self.existe("lib.rs") || self.existe("main.rs")).then(|| ".".to_string()));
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

// #region Go, JVM, PHP e C#
impl Resolvedor<'_> {
    // `import "modulo/pasta"` (e o bloco `import (...)`): os .go da pasta com o caminho mais longo em comum
    fn resolver_go(&self, conteudo: &str) -> Vec<String> {
        let mut achados = Vec::new();
        let mut no_bloco = false;
        for linha in conteudo.lines().map(str::trim) {
            let caminho = if no_bloco {
                if linha.starts_with(')') {
                    no_bloco = false;
                    continue;
                }
                texto_entre_aspas(linha)
            } else if linha == "import (" || linha.starts_with("import (") {
                no_bloco = true;
                continue;
            } else if let Some(resto) = linha.strip_prefix("import ") {
                texto_entre_aspas(resto)
            } else {
                None
            };
            if let Some(caminho) = caminho.filter(|c| c.contains('/')) {
                let arquivos = self.pasta_pelo_sufixo(caminho, '/');
                achados.extend(
                    arquivos
                        .into_iter()
                        .filter(|a| a.ends_with(".go") && !a.ends_with("_test.go"))
                        .map(str::to_string),
                );
            }
        }
        achados
    }

    // `import a.b.Classe;` e `import a.b.*`: o arquivo da classe (ou a pasta) pelo caminho do pacote
    fn resolver_jvm(&self, conteudo: &str) -> Vec<String> {
        let mut achados = Vec::new();
        for linha in conteudo.lines().map(str::trim) {
            let Some(resto) = linha.strip_prefix("import ") else {
                continue;
            };
            let resto = resto
                .trim_start_matches("static ")
                .trim()
                .trim_end_matches(';')
                .split_whitespace()
                .next()
                .unwrap_or("");
            if let Some(pacote) = resto.strip_suffix(".*") {
                achados.extend(
                    self.pasta_pelo_sufixo(pacote, '.')
                        .into_iter()
                        .filter(|a| eh_jvm(a))
                        .map(str::to_string),
                );
            } else {
                // `a.b.Classe.metodo` (import static): tenta do mais longo ao mais curto
                let partes: Vec<&str> = resto.split('.').collect();
                for fim in (1..=partes.len()).rev() {
                    if let Some(achado) = self.arquivo_pelo_sufixo(&partes[..fim], eh_jvm) {
                        achados.push(achado.to_string());
                        break;
                    }
                }
            }
        }
        achados
    }

    // `require/include 'x.php'` relativo e `use App\Modelos\Usuario;` (PSR-4)
    fn resolver_php(&self, relativo: &str, conteudo: &str) -> Vec<String> {
        let mut achados = Vec::new();
        for linha in conteudo.lines().map(str::trim) {
            let inclusao = ["require_once", "include_once", "require", "include"]
                .iter()
                .any(|p| linha.starts_with(p));
            if inclusao {
                if let Some(nome) = texto_entre_aspas(linha) {
                    let nome = nome.trim_start_matches('/');
                    let candidatos: Vec<String> = [pasta_de(relativo), "."]
                        .iter()
                        .filter_map(|b| juntar(b, nome))
                        .collect();
                    achados.extend(self.primeiro_existente(&candidatos));
                }
            } else if let Some(resto) = linha.strip_prefix("use ") {
                let classe = resto
                    .trim_end_matches(';')
                    .split([' ', ',', '{'])
                    .next()
                    .unwrap_or("")
                    .trim_start_matches('\\');
                let partes: Vec<&str> = classe.split('\\').filter(|p| !p.is_empty()).collect();
                if partes.len() > 1 {
                    achados.extend(
                        self.arquivo_pelo_sufixo(&partes, |a| a.ends_with(".php"))
                            .map(str::to_string),
                    );
                }
            }
        }
        achados
    }

    // `using Empresa.Projeto.Servicos;`: os .cs da pasta que termina no caminho do namespace
    fn resolver_cs(&self, conteudo: &str) -> Vec<String> {
        let mut achados = Vec::new();
        for linha in conteudo.lines().map(str::trim) {
            let Some(resto) = linha.strip_prefix("using ") else {
                continue;
            };
            if resto.contains('=') || resto.starts_with("static ") || resto.starts_with('(') {
                continue;
            }
            let namespace = resto.trim_end_matches(';').trim();
            if namespace.starts_with("System")
                || namespace.starts_with("Microsoft")
                || !namespace.contains('.')
            {
                continue;
            }
            achados.extend(
                self.pasta_pelo_sufixo(namespace, '.')
                    .into_iter()
                    .filter(|a| a.ends_with(".cs"))
                    .map(str::to_string),
            );
        }
        achados
    }

    // O arquivo cujo caminho (sem extensão) termina nas partes dadas (`["a","b","C"]` → `.../a/b/C.x`)
    fn arquivo_pelo_sufixo(&self, partes: &[&str], aceita: impl Fn(&str) -> bool) -> Option<&str> {
        let ultimo = partes.last()?.to_lowercase();
        let sufixo = partes.join("/").to_lowercase();
        let candidatos = self.por_nome.get(&ultimo)?;
        let mut melhores: Vec<&str> = candidatos
            .iter()
            .copied()
            .filter(|a| aceita(a))
            .filter(|a| {
                let sem = a.rsplit_once('.').map_or(*a, |(t, _)| t).to_lowercase();
                sem == sufixo || sem.ends_with(&format!("/{sufixo}"))
            })
            .collect();
        // Só o nome bate (pacote diferente do caminho): aceita quando é o único
        if melhores.is_empty() && partes.len() > 1 {
            let soltos: Vec<&str> = candidatos.iter().copied().filter(|a| aceita(a)).collect();
            if soltos.len() == 1 {
                melhores = soltos;
            }
        }
        melhores.sort_unstable();
        melhores.first().copied()
    }

    // Os arquivos da pasta com o maior sufixo em comum com o caminho (`a/b/c` → `.../b/c/`)
    fn pasta_pelo_sufixo(&self, caminho: &str, separador: char) -> Vec<&str> {
        let partes: Vec<String> = caminho
            .split(separador)
            .filter(|p| !p.is_empty())
            .map(str::to_lowercase)
            .collect();
        let Some(ultimo) = partes.last() else {
            return Vec::new();
        };
        let Some(pastas) = self.por_pasta.get(ultimo) else {
            return Vec::new();
        };
        let mut melhor: Option<(usize, &(&str, Vec<&str>))> = None;
        for item in pastas {
            let nomes: Vec<String> = item.0.split('/').map(str::to_lowercase).collect();
            let comum = nomes
                .iter()
                .rev()
                .zip(partes.iter().rev())
                .take_while(|(a, b)| a == b)
                .count();
            if melhor.is_none_or(|(m, _)| comum > m) {
                melhor = Some((comum, item));
            }
        }
        melhor
            .map(|(_, (_, arquivos))| arquivos.clone())
            .unwrap_or_default()
    }
}

// O primeiro texto entre aspas em qualquer ponto da linha (`sv "a/b"`, `require_once '../x.php'`)
fn texto_entre_aspas(linha: &str) -> Option<&str> {
    let inicio = linha.find(['"', '\''])?;
    primeiro_texto_entre_aspas(&linha[inicio..])
}

// Fonte da JVM (Java, Kotlin, Scala)
fn eh_jvm(arquivo: &str) -> bool {
    [".java", ".kt", ".kts", ".scala"]
        .iter()
        .any(|e| arquivo.ends_with(e))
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
        // A pasta analisada é a própria src
        let so_src = Resolvedor::novo(["lib.rs", "forms/a.rs", "util.rs"]);
        assert_eq!(
            so_src.dependencias("forms/a.rs", "use crate::util::x;"),
            vec!["util.rs"]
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
    #[test]
    fn resolve_go() {
        let r = Resolvedor::novo([
            "cmd/api/main.go",
            "internal/servicos/usuario.go",
            "internal/servicos/usuario_test.go",
            "internal/db/db.go",
        ]);
        let fonte = "package main\n\nimport (\n\t\"fmt\"\n\tsv \"github.com/eu/app/internal/servicos\"\n)\nimport \"github.com/eu/app/internal/db\"";
        assert_eq!(
            r.dependencias("cmd/api/main.go", fonte),
            ["internal/db/db.go", "internal/servicos/usuario.go"]
        );
    }

    #[test]
    fn resolve_java_kotlin() {
        let r = Resolvedor::novo([
            "src/main/java/com/eu/app/App.java",
            "src/main/java/com/eu/app/modelo/Usuario.java",
            "src/main/kotlin/com/eu/app/util/Datas.kt",
            "src/main/java/com/eu/app/servico/A.java",
            "src/main/java/com/eu/app/servico/B.java",
        ]);
        let fonte = "import com.eu.app.modelo.Usuario;\nimport static com.eu.app.util.Datas.hoje;\nimport com.eu.app.servico.*;\nimport java.util.List;";
        assert_eq!(
            r.dependencias("src/main/java/com/eu/app/App.java", fonte),
            [
                "src/main/java/com/eu/app/modelo/Usuario.java",
                "src/main/java/com/eu/app/servico/A.java",
                "src/main/java/com/eu/app/servico/B.java",
                "src/main/kotlin/com/eu/app/util/Datas.kt",
            ]
        );
    }

    #[test]
    fn resolve_php() {
        let r = Resolvedor::novo([
            "public/index.php",
            "config/app.php",
            "app/Models/User.php",
            "app/Http/Controller.php",
        ]);
        let fonte = "<?php\nrequire_once '../config/app.php';\nuse App\\Models\\User;\nuse Illuminate\\Support\\Str;";
        assert_eq!(
            r.dependencias("public/index.php", fonte),
            ["app/Models/User.php", "config/app.php"]
        );
    }

    #[test]
    fn resolve_csharp() {
        let r = Resolvedor::novo([
            "Api/Program.cs",
            "Api/Servicos/Pedidos.cs",
            "Api/Servicos/Clientes.cs",
            "Api/Dados/Contexto.cs",
        ]);
        let fonte = "using System;\nusing Loja.Api.Servicos;\nusing Dados = Loja.Api.Dados;";
        assert_eq!(
            r.dependencias("Api/Program.cs", fonte),
            ["Api/Servicos/Clientes.cs", "Api/Servicos/Pedidos.cs"]
        );
    }
}
// #endregion
