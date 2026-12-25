//! O que a tela tira do grafo além das visões: ciclos de dependência (componentes fortemente
//! conexos), quem mais é usado e quem mais usa (fan-in/fan-out), o filtro por nome e o
//! desenho em SVG para exportar.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use super::grafo::{Diagrama, Projeto, TipoNo};
use crate::compartilhado::arquivos::pasta_de;
use crate::compartilhado::desenho::escapar;

// #region Ciclos
// Os ciclos entre arquivos: cada grupo de 2+ arquivos que se importam em roda (Tarjan)
pub fn ciclos(projeto: &Projeto) -> Vec<Vec<usize>> {
    let n = projeto.arquivos.len();
    let mut vizinhos = vec![Vec::new(); n];
    for &(a, b) in &projeto.dependencias {
        if a != b {
            vizinhos[a].push(b);
        }
    }
    // Tarjan iterativo (sem recursão: projetos grandes não estouram a pilha)
    let mut indice = vec![usize::MAX; n];
    let mut baixo = vec![0; n];
    let mut na_pilha = vec![false; n];
    let mut pilha = Vec::new();
    let mut proximo = 0;
    let mut grupos = Vec::new();
    for inicio in 0..n {
        if indice[inicio] != usize::MAX {
            continue;
        }
        let mut chamadas: Vec<(usize, usize)> = vec![(inicio, 0)];
        while let Some(&mut (v, ref mut i)) = chamadas.last_mut() {
            if *i == 0 && indice[v] == usize::MAX {
                indice[v] = proximo;
                baixo[v] = proximo;
                proximo += 1;
                pilha.push(v);
                na_pilha[v] = true;
            }
            if let Some(&w) = vizinhos[v].get(*i) {
                *i += 1;
                if indice[w] == usize::MAX {
                    chamadas.push((w, 0));
                } else if na_pilha[w] {
                    baixo[v] = baixo[v].min(indice[w]);
                }
                continue;
            }
            chamadas.pop();
            if let Some(&(pai, _)) = chamadas.last() {
                baixo[pai] = baixo[pai].min(baixo[v]);
            }
            if baixo[v] == indice[v] {
                let mut grupo = Vec::new();
                while let Some(w) = pilha.pop() {
                    na_pilha[w] = false;
                    grupo.push(w);
                    if w == v {
                        break;
                    }
                }
                if grupo.len() > 1 {
                    grupo.sort_unstable();
                    grupos.push(grupo);
                }
            }
        }
    }
    grupos.sort_by_key(|g| std::cmp::Reverse(g.len()));
    grupos
}

// Os arquivos que estão em algum ciclo
pub fn em_ciclo(projeto: &Projeto) -> BTreeSet<String> {
    ciclos(projeto)
        .into_iter()
        .flatten()
        .map(|i| projeto.arquivos[i].clone())
        .collect()
}

// As pastas que estão em algum ciclo entre pastas
pub fn pastas_em_ciclo(projeto: &Projeto) -> BTreeSet<String> {
    let mut pastas: Vec<String> = projeto
        .arquivos
        .iter()
        .map(|a| pasta_de(a).to_string())
        .collect();
    pastas.sort();
    pastas.dedup();
    let indice: BTreeMap<&str, usize> = pastas
        .iter()
        .enumerate()
        .map(|(i, p)| (p.as_str(), i))
        .collect();
    let mut dependencias: Vec<(usize, usize)> = projeto
        .dependencias
        .iter()
        .map(|&(a, b)| {
            (
                indice[pasta_de(&projeto.arquivos[a])],
                indice[pasta_de(&projeto.arquivos[b])],
            )
        })
        .filter(|(a, b)| a != b)
        .collect();
    dependencias.sort_unstable();
    dependencias.dedup();
    let como_projeto = Projeto {
        nome: String::new(),
        arquivos: pastas.clone(),
        dependencias,
    };
    ciclos(&como_projeto)
        .into_iter()
        .flatten()
        .map(|i| pastas[i].clone())
        .collect()
}
// #endregion

// #region Métricas
/// Quantos usam o arquivo (fan-in) e quantos ele usa (fan-out).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Grau {
    pub entrada: usize,
    pub saida: usize,
}

// O grau de cada arquivo
pub fn graus(projeto: &Projeto) -> Vec<Grau> {
    let mut graus = vec![Grau::default(); projeto.arquivos.len()];
    for &(a, b) in &projeto.dependencias {
        graus[a].saida += 1;
        graus[b].entrada += 1;
    }
    graus
}

// O resumo do projeto para o painel: linguagens, os mais usados, os que mais usam e os ciclos
pub fn resumo(projeto: &Projeto) -> String {
    let graus = graus(projeto);
    let mut texto = String::new();
    let mut linguagens: BTreeMap<&str, usize> = BTreeMap::new();
    for a in &projeto.arquivos {
        *linguagens.entry(linguagem(a)).or_default() += 1;
    }
    let _ = writeln!(texto, "Projeto: {}", projeto.nome);
    let _ = writeln!(
        texto,
        "{} arquivos, {} dependências internas",
        projeto.arquivos.len(),
        projeto.dependencias.len()
    );
    let mut lista: Vec<(&str, usize)> = linguagens
        .into_iter()
        .filter(|(l, _)| !l.is_empty())
        .collect();
    lista.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    if !lista.is_empty() {
        let partes: Vec<String> = lista
            .iter()
            .take(8)
            .map(|(l, n)| format!("{l} {n}"))
            .collect();
        let _ = writeln!(texto, "Linguagens: {}", partes.join(" · "));
    }
    let mut ordem: Vec<usize> = (0..projeto.arquivos.len()).collect();
    ordem.sort_by_key(|&i| {
        (
            std::cmp::Reverse(graus[i].entrada),
            projeto.arquivos[i].clone(),
        )
    });
    let _ = writeln!(texto, "\nMais usados (fan-in):");
    for &i in ordem.iter().filter(|&&i| graus[i].entrada > 0).take(10) {
        let _ = writeln!(texto, "  {:>3} ← {}", graus[i].entrada, projeto.arquivos[i]);
    }
    ordem.sort_by_key(|&i| {
        (
            std::cmp::Reverse(graus[i].saida),
            projeto.arquivos[i].clone(),
        )
    });
    let _ = writeln!(texto, "\nQue mais usam (fan-out):");
    for &i in ordem.iter().filter(|&&i| graus[i].saida > 0).take(10) {
        let _ = writeln!(texto, "  {:>3} → {}", graus[i].saida, projeto.arquivos[i]);
    }
    let soltos = graus
        .iter()
        .zip(&projeto.arquivos)
        .filter(|(g, a)| g.entrada == 0 && g.saida == 0 && !linguagem(a).is_empty())
        .count();
    if soltos > 0 {
        let _ = writeln!(texto, "\nFontes sem ligação com outro arquivo: {soltos}");
    }
    let grupos = ciclos(projeto);
    let _ = writeln!(texto, "\nCiclos de dependência: {}", grupos.len());
    for (n, grupo) in grupos.iter().take(10).enumerate() {
        let _ = writeln!(texto, "  {}. {} arquivos:", n + 1, grupo.len());
        for &i in grupo.iter().take(8) {
            let _ = writeln!(texto, "     {}", projeto.arquivos[i]);
        }
        if grupo.len() > 8 {
            let _ = writeln!(texto, "     … e mais {}", grupo.len() - 8);
        }
    }
    texto
}

// A linguagem pela extensão ("" para o que não é código)
pub fn linguagem(arquivo: &str) -> &'static str {
    match arquivo.rsplit_once('.').map_or("", |(_, e)| e) {
        "rs" => "Rust",
        "ts" | "tsx" => "TypeScript",
        "js" | "jsx" | "mjs" | "cjs" => "JavaScript",
        "vue" => "Vue",
        "svelte" => "Svelte",
        "py" => "Python",
        "go" => "Go",
        "java" => "Java",
        "kt" | "kts" => "Kotlin",
        "scala" => "Scala",
        "php" => "PHP",
        "cs" => "C#",
        "c" | "h" => "C",
        "cc" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" | "inl" => "C++",
        _ => "",
    }
}
// #endregion

// #region Filtro
// Só os nós cujo título ou id contém o texto, mais as ligações entre eles
pub fn filtrar(diagrama: &Diagrama, texto: &str) -> Diagrama {
    let texto = texto.trim().to_lowercase();
    if texto.is_empty() {
        return diagrama.clone();
    }
    let nos: Vec<_> = diagrama
        .nos
        .iter()
        .filter(|n| {
            n.id.to_lowercase().contains(&texto) || n.titulo.to_lowercase().contains(&texto)
        })
        .cloned()
        .collect();
    let ids: BTreeSet<&str> = nos.iter().map(|n| n.id.as_str()).collect();
    let ligacoes = diagrama
        .ligacoes
        .iter()
        .filter(|l| ids.contains(l.de.as_str()) && ids.contains(l.para.as_str()))
        .cloned()
        .collect();
    Diagrama { nos, ligacoes }
}
// #endregion

// #region SVG
/// Largura e altura dos nós no desenho exportado.
const LARGURA_NO: f64 = 280.0;
const ALTURA_NO: f64 = 58.0;

// O diagrama em SVG (as mesmas posições e cores da tela; os nós em `destaque` em vermelho)
pub fn svg(diagrama: &Diagrama, titulo: &str, destaque: &BTreeSet<String>) -> String {
    let margem = 40.0;
    let x0 = diagrama
        .nos
        .iter()
        .map(|n| n.x)
        .fold(f64::MAX, f64::min)
        .min(0.0);
    let y0 = diagrama
        .nos
        .iter()
        .map(|n| n.y)
        .fold(f64::MAX, f64::min)
        .min(0.0);
    let x1 = diagrama
        .nos
        .iter()
        .map(|n| n.x + LARGURA_NO)
        .fold(400.0, f64::max);
    let y1 = diagrama
        .nos
        .iter()
        .map(|n| n.y + ALTURA_NO)
        .fold(200.0, f64::max);
    let (largura, altura) = (x1 - x0 + margem * 2.0, y1 - y0 + margem * 2.0 + 30.0);
    let (ox, oy) = (x0 - margem, y0 - margem - 30.0);
    let mut s = String::new();
    let _ = write!(
        s,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{largura:.0}" height="{altura:.0}" viewBox="{ox:.1} {oy:.1} {largura:.1} {altura:.1}" font-family="DejaVu Sans, Inter, Arial, sans-serif">"##
    );
    let _ = write!(
        s,
        r##"<defs><marker id="seta" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto"><path d="M0 0 L10 5 L0 10 z" fill="#64748B"/></marker></defs>"##
    );
    let _ = write!(
        s,
        r##"<rect x="{ox:.1}" y="{oy:.1}" width="{largura:.1}" height="{altura:.1}" fill="#F8FAFC"/>"##
    );
    let _ = write!(
        s,
        r##"<text x="{:.1}" y="{:.1}" font-size="16" font-weight="bold" fill="#0F172A">{}</text>"##,
        x0,
        y0 - 18.0,
        escapar(titulo)
    );
    let posicao: BTreeMap<&str, (f64, f64)> = diagrama
        .nos
        .iter()
        .map(|n| (n.id.as_str(), (n.x, n.y)))
        .collect();
    for l in &diagrama.ligacoes {
        let (Some(&(ax, ay)), Some(&(bx, by))) =
            (posicao.get(l.de.as_str()), posicao.get(l.para.as_str()))
        else {
            continue;
        };
        let (sx, sy) = (ax + LARGURA_NO, ay + ALTURA_NO / 2.0);
        let (ex, ey) = (bx, by + ALTURA_NO / 2.0);
        let (sx, ex) = if bx + LARGURA_NO < ax {
            (ax, bx + LARGURA_NO)
        } else {
            (sx, ex)
        };
        let curva = ((ex - sx).abs() / 2.0).max(40.0) * if ex >= sx { 1.0 } else { -1.0 };
        let largura_linha = 1.0 + (l.quantidade as f64).ln_1p().min(3.0);
        let _ = write!(
            s,
            r##"<path d="M{sx:.1} {sy:.1} C{:.1} {sy:.1} {:.1} {ey:.1} {ex:.1} {ey:.1}" fill="none" stroke="#94A3B8" stroke-width="{largura_linha:.1}" marker-end="url(#seta)"/>"##,
            sx + curva,
            ex - curva
        );
        if l.quantidade > 1 {
            let _ = write!(
                s,
                r##"<text x="{:.1}" y="{:.1}" font-size="10" text-anchor="middle" fill="#475569">{}</text>"##,
                (sx + ex) / 2.0,
                (sy + ey) / 2.0 - 4.0,
                l.quantidade
            );
        }
    }
    for n in &diagrama.nos {
        let cor = if destaque.contains(&n.id) {
            "#EF4444"
        } else {
            match n.tipo {
                TipoNo::Pasta => "#3B82F6",
                TipoNo::Arquivo => "#10B981",
                TipoNo::Externo => "#9CA3AF",
            }
        };
        let _ = write!(
            s,
            r##"<rect x="{:.1}" y="{:.1}" width="{LARGURA_NO}" height="{ALTURA_NO}" rx="10" fill="#FFFFFF" stroke="#CBD5E1"/>"##,
            n.x, n.y
        );
        let _ = write!(
            s,
            r##"<rect x="{:.1}" y="{:.1}" width="6" height="{ALTURA_NO}" rx="3" fill="{cor}"/>"##,
            n.x, n.y
        );
        let _ = write!(
            s,
            r##"<text x="{:.1}" y="{:.1}" font-size="13" font-weight="bold" fill="#0F172A">{}</text>"##,
            n.x + 16.0,
            n.y + 24.0,
            escapar(&abreviar(&n.titulo, 34))
        );
        if !n.subtitulo.is_empty() {
            let _ = write!(
                s,
                r##"<text x="{:.1}" y="{:.1}" font-size="11" fill="#64748B">{}</text>"##,
                n.x + 16.0,
                n.y + 43.0,
                escapar(&abreviar(&n.subtitulo, 40))
            );
        }
    }
    s.push_str("</svg>");
    s
}

// Corta um texto longo com reticências
fn abreviar(texto: &str, maximo: usize) -> String {
    if texto.chars().count() <= maximo {
        return texto.to_string();
    }
    format!("{}…", texto.chars().take(maximo - 1).collect::<String>())
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::diagram::grafo;

    // a → b → c → a (ciclo), c → d, e solto
    fn exemplo() -> Projeto {
        Projeto {
            nome: "x".into(),
            arquivos: ["src/a.rs", "src/b.rs", "lib/c.rs", "lib/d.rs", "e.md"]
                .map(String::from)
                .to_vec(),
            dependencias: vec![(0, 1), (1, 2), (2, 0), (2, 3)],
        }
    }

    #[test]
    fn acha_ciclos_de_arquivos_e_pastas() {
        let p = exemplo();
        assert_eq!(ciclos(&p), vec![vec![0, 1, 2]]);
        assert!(em_ciclo(&p).contains("lib/c.rs") && !em_ciclo(&p).contains("lib/d.rs"));
        assert_eq!(
            pastas_em_ciclo(&p),
            ["lib", "src"].iter().map(|s| s.to_string()).collect()
        );
        let sem = Projeto {
            dependencias: vec![(0, 1), (1, 2)],
            ..exemplo()
        };
        assert!(ciclos(&sem).is_empty());
    }

    #[test]
    fn ciclo_grande_sem_estourar_a_pilha() {
        let n = 50_000;
        let p = Projeto {
            nome: "g".into(),
            arquivos: (0..n).map(|i| format!("f{i}.rs")).collect(),
            dependencias: (0..n).map(|i| (i, (i + 1) % n)).collect(),
        };
        assert_eq!(ciclos(&p)[0].len(), n);
    }

    #[test]
    fn graus_e_resumo() {
        let p = exemplo();
        let g = graus(&p);
        assert_eq!(
            g[2],
            Grau {
                entrada: 1,
                saida: 2
            }
        );
        let r = resumo(&p);
        assert!(r.contains("Ciclos de dependência: 1"), "{r}");
        assert!(r.contains("Rust 4"));
    }

    #[test]
    fn filtro_e_svg() {
        let p = exemplo();
        let d = grafo::visao_arquivos(&p, "src");
        let f = filtrar(&d, "a.rs");
        assert_eq!(f.nos.len(), 1);
        let destaque: BTreeSet<String> = ["arquivo:src/a.rs".to_string()].into();
        let s = svg(&d, "x <y>", &destaque);
        assert!(s.contains("#EF4444") && s.contains("x &lt;y&gt;"));
        assert!(crate::compartilhado::desenho::svg_para_png(&s, 1.0).is_ok());
    }
}
// #endregion
