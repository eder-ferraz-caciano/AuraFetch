//! O grafo do projeto: arquivos e dependências, e as duas visões que a tela mostra
//! (as pastas do projeto e os arquivos de uma pasta).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::dependencias::Resolvedor;
use crate::compartilhado::arquivos::{Varredura, listar_arquivos_com, pasta_de};

// #region Tipos
/// O projeto analisado: os arquivos (relativos) e quem importa quem (índices em `arquivos`).
#[derive(Debug, Default, Clone)]
pub struct Projeto {
    pub nome: String,
    pub arquivos: Vec<String>,
    pub dependencias: Vec<(usize, usize)>,
}

/// O que a tela desenha: nós e ligações, já com a posição.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Diagrama {
    pub nos: Vec<No>,
    pub ligacoes: Vec<Ligacao>,
}

/// Um nó: uma pasta (`pasta:<caminho>`) ou um arquivo (`arquivo:<caminho>`).
#[derive(Debug, Clone, PartialEq)]
pub struct No {
    pub id: String,
    pub titulo: String,
    pub subtitulo: String,
    pub tipo: TipoNo,
    pub x: f64,
    pub y: f64,
}

/// O papel do nó na visão, que define a cor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoNo {
    Pasta,
    Arquivo,
    Externo,
}

/// Uma ligação "de importa para", com quantas importações ela soma.
#[derive(Debug, Clone, PartialEq)]
pub struct Ligacao {
    pub de: String,
    pub para: String,
    pub quantidade: usize,
}

/// O que um clique no nó pede à tela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Alvo {
    Pasta(String),
    Arquivo(String),
}

const LARGURA_COLUNA: f64 = 360.0;
const ALTURA_LINHA: f64 = 110.0;
/// Pelo menos tantas linhas por coluna antes de abrir outra ao lado.
const LINHAS_POR_COLUNA: usize = 12;

// Quantas linhas por coluna para `n` nós: o desenho sai deitado (como a tela), e não uma
// faixa larga demais que nem o zoom mínimo do grafo mostra inteira
fn linhas_para(n: usize) -> usize {
    ((n as f64 * LARGURA_COLUNA / ALTURA_LINHA / 1.7)
        .sqrt()
        .ceil() as usize)
        .max(LINHAS_POR_COLUNA)
}

/// O que cabe no zoom mínimo do grafo (0.3) numa área de 1100 x 700: 9 colunas e 18 linhas.
const COLUNAS_MAXIMAS: usize = 9;
const LINHAS_MAXIMAS: usize = 18;

// O lugar (x, y) de cada nó de cada grupo, em colunas da esquerda para a direita. Grupo alto
// quebra em subcolunas; com `juntar`, grupos pequenos seguidos dividem a coluna (um embaixo
// do outro, com uma linha de folga, e o resto segue na coluna ao lado). As linhas por coluna crescem até o desenho caber no zoom
// mínimo (o Enquadrar mostra tudo)
fn posicoes(grupos: &[usize], juntar: bool) -> Vec<Vec<(f64, f64)>> {
    let montar = |linhas: usize| -> (Vec<Vec<(f64, f64)>>, usize) {
        let mut saida = Vec::new();
        let (mut coluna, mut linha) = (0usize, 0usize);
        let mut usada = false;
        for &n in grupos {
            // Começa embaixo do grupo anterior (o que sobra segue na coluna ao lado); sem juntar,
            // ou sem espaço, na próxima coluna
            if usada && !(juntar && linha + 2 <= linhas) {
                coluna += 1;
                linha = 0;
            } else if usada {
                linha += 1;
            }
            let mut lugares = Vec::new();
            for _ in 0..n {
                if linha == linhas {
                    coluna += 1;
                    linha = 0;
                }
                lugares.push((coluna as f64 * LARGURA_COLUNA, linha as f64 * ALTURA_LINHA));
                linha += 1;
            }
            usada = true;
            saida.push(lugares);
        }
        (saida, if usada { coluna + 1 } else { 0 })
    };
    let inicio = linhas_para(grupos.iter().sum()).min(LINHAS_MAXIMAS);
    for linhas in inicio..=LINHAS_MAXIMAS {
        let (lugares, colunas) = montar(linhas);
        if colunas <= COLUNAS_MAXIMAS {
            return lugares;
        }
    }
    montar(LINHAS_MAXIMAS).0
}
// #endregion

// #region Análise
// Varre a pasta e monta o projeto com as dependências entre os arquivos
pub fn analisar(raiz: &Path) -> Result<Projeto, String> {
    analisar_com(raiz, &Varredura::default())
}

// Analisa com o controle da tela (progresso e cancelar)
pub fn analisar_com(raiz: &Path, controle: &Varredura) -> Result<Projeto, String> {
    let lista = listar_arquivos_com(raiz, controle)?;
    let arquivos: Vec<String> = lista.iter().map(|a| a.relativo.clone()).collect();
    let indices: BTreeMap<&str, usize> = arquivos
        .iter()
        .enumerate()
        .map(|(i, a)| (a.as_str(), i))
        .collect();
    let resolvedor = Resolvedor::novo(arquivos.iter().map(String::as_str));
    let mut dependencias = Vec::new();
    for (origem, arquivo) in lista.iter().enumerate() {
        if arquivo.bytes > 1_000_000 {
            continue;
        }
        let Ok(conteudo) = std::fs::read_to_string(&arquivo.absoluto) else {
            continue;
        };
        for alvo in resolvedor.dependencias(&arquivo.relativo, &conteudo) {
            if let Some(&destino) = indices.get(alvo.as_str()) {
                dependencias.push((origem, destino));
            }
        }
    }
    let nome = raiz.file_name().map_or_else(
        || raiz.display().to_string(),
        |n| n.to_string_lossy().to_string(),
    );
    Ok(Projeto {
        nome,
        arquivos,
        dependencias,
    })
}
// #endregion

// #region Visão das pastas
// Uma caixa por pasta, em colunas pela profundidade, e as ligações somadas entre pastas
pub fn visao_pastas(projeto: &Projeto) -> Diagrama {
    let mut contagem: BTreeMap<&str, usize> = BTreeMap::new();
    for arquivo in &projeto.arquivos {
        *contagem.entry(pasta_de(arquivo)).or_default() += 1;
    }
    // Colunas pela profundidade; coluna alta demais quebra em subcolunas (projetos grandes)
    let mut por_profundidade: BTreeMap<usize, Vec<(&str, usize)>> = BTreeMap::new();
    for (pasta, quantidade) in &contagem {
        let profundidade = if *pasta == "." {
            0
        } else {
            pasta.split('/').count()
        };
        por_profundidade
            .entry(profundidade)
            .or_default()
            .push((pasta, *quantidade));
    }
    let mut nos = Vec::new();
    let tamanhos: Vec<usize> = por_profundidade.values().map(Vec::len).collect();
    let lugares = posicoes(&tamanhos, true);
    for (pastas, lugares) in por_profundidade.values().zip(&lugares) {
        for ((pasta, quantidade), &(x, y)) in pastas.iter().zip(lugares) {
            nos.push(No {
                id: format!("pasta:{pasta}"),
                titulo: if *pasta == "." {
                    projeto.nome.clone()
                } else {
                    format!("{pasta}/")
                },
                subtitulo: plural(*quantidade, "arquivo", "arquivos"),
                tipo: TipoNo::Pasta,
                x,
                y,
            });
        }
    }
    let mut somas: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for &(origem, destino) in &projeto.dependencias {
        let (de, para) = (
            pasta_de(&projeto.arquivos[origem]),
            pasta_de(&projeto.arquivos[destino]),
        );
        if de != para {
            *somas.entry((de, para)).or_default() += 1;
        }
    }
    let ligacoes = somas
        .into_iter()
        .map(|((de, para), quantidade)| Ligacao {
            de: format!("pasta:{de}"),
            para: format!("pasta:{para}"),
            quantidade,
        })
        .collect();
    Diagrama { nos, ligacoes }
}
// #endregion

// #region Visão de uma pasta
// Os arquivos da pasta no meio, quem os usa à esquerda e o que eles usam de fora à direita
pub fn visao_arquivos(projeto: &Projeto, pasta: &str) -> Diagrama {
    let de_dentro = |i: usize| pasta_de(&projeto.arquivos[i]) == pasta;
    let mut usados_por: BTreeSet<usize> = BTreeSet::new();
    let mut usam: BTreeSet<usize> = BTreeSet::new();
    let mut ligacoes = Vec::new();
    for &(origem, destino) in &projeto.dependencias {
        match (de_dentro(origem), de_dentro(destino)) {
            (true, false) => {
                usam.insert(destino);
            }
            (false, true) => {
                usados_por.insert(origem);
            }
            (false, false) => continue,
            (true, true) => {}
        }
        ligacoes.push(Ligacao {
            de: id_arquivo(&projeto.arquivos[origem]),
            para: id_arquivo(&projeto.arquivos[destino]),
            quantidade: 1,
        });
    }
    // Quem usa a pasta e é usado por ela (um ciclo com fora) aparece uma vez só, à esquerda:
    // dois nós com o mesmo id quebravam o clique e a seleção
    usam.retain(|i| !usados_por.contains(i));
    let internos: Vec<usize> = (0..projeto.arquivos.len())
        .filter(|&i| de_dentro(i))
        .collect();
    let mut nos = Vec::new();
    let usados_por: Vec<usize> = usados_por.into_iter().collect();
    let usam: Vec<usize> = usam.into_iter().collect();
    // Cada lado na sua coluna (quem usa, os da pasta, o que usam), quebrando em subcolunas
    let grupos = [
        (&usados_por, TipoNo::Externo),
        (&internos, TipoNo::Arquivo),
        (&usam, TipoNo::Externo),
    ];
    let tamanhos: Vec<usize> = grupos.iter().map(|(g, _)| g.len().max(1)).collect();
    let lugares = posicoes(&tamanhos, false);
    for ((grupo, tipo), lugares) in grupos.into_iter().zip(&lugares) {
        for (&indice, &(x, y)) in grupo.iter().zip(lugares) {
            let caminho = &projeto.arquivos[indice];
            nos.push(No {
                id: id_arquivo(caminho),
                titulo: caminho.rsplit('/').next().unwrap_or(caminho).to_string(),
                subtitulo: if tipo == TipoNo::Externo {
                    format!("{}/", pasta_de(caminho))
                } else {
                    String::new()
                },
                tipo,
                x,
                y,
            });
        }
    }
    Diagrama { nos, ligacoes }
}
// #endregion

// #region Visão de um arquivo
// O arquivo no meio, quem o importa à esquerda e o que ele importa à direita
pub fn visao_arquivo(projeto: &Projeto, arquivo: &str) -> Diagrama {
    let Some(indice) = projeto.arquivos.iter().position(|a| a == arquivo) else {
        return Diagrama::default();
    };
    let mut antes: BTreeSet<usize> = BTreeSet::new();
    let mut depois: BTreeSet<usize> = BTreeSet::new();
    let mut ligacoes = Vec::new();
    for &(origem, destino) in &projeto.dependencias {
        if origem == indice && destino != indice {
            depois.insert(destino);
        } else if destino == indice && origem != indice {
            antes.insert(origem);
        } else {
            continue;
        }
        ligacoes.push(Ligacao {
            de: id_arquivo(&projeto.arquivos[origem]),
            para: id_arquivo(&projeto.arquivos[destino]),
            quantidade: 1,
        });
    }
    let mut nos = Vec::new();
    let meio = antes.len().max(depois.len()).saturating_sub(1) as f64 / 2.0;
    for (coluna, grupo) in [
        (0.0, antes.into_iter().collect::<Vec<_>>()),
        (1.0, vec![indice]),
        (2.0, depois.into_iter().collect()),
    ] {
        for (linha, &i) in grupo.iter().enumerate() {
            let caminho = &projeto.arquivos[i];
            let central = i == indice;
            nos.push(No {
                id: id_arquivo(caminho),
                titulo: caminho.rsplit('/').next().unwrap_or(caminho).to_string(),
                subtitulo: format!("{}/", pasta_de(caminho)),
                tipo: if central {
                    TipoNo::Arquivo
                } else {
                    TipoNo::Externo
                },
                x: coluna * LARGURA_COLUNA,
                y: if central {
                    meio * ALTURA_LINHA
                } else {
                    linha as f64 * ALTURA_LINHA
                },
            });
        }
    }
    Diagrama { nos, ligacoes }
}
// #endregion

// #region Detalhes e clique
// Traduz o id de um nó no que a tela deve abrir
pub fn alvo_do_no(id: &str) -> Option<Alvo> {
    if let Some(pasta) = id.strip_prefix("pasta:") {
        return Some(Alvo::Pasta(pasta.to_string()));
    }
    id.strip_prefix("arquivo:")
        .map(|a| Alvo::Arquivo(a.to_string()))
}

// Texto do painel de detalhes de uma pasta: arquivos e pastas ligadas
pub fn detalhes_pasta(projeto: &Projeto, pasta: &str) -> String {
    let arquivos: Vec<&str> = projeto
        .arquivos
        .iter()
        .filter(|a| pasta_de(a) == pasta)
        .map(String::as_str)
        .collect();
    let mut usa: BTreeSet<&str> = BTreeSet::new();
    let mut usada_por: BTreeSet<&str> = BTreeSet::new();
    for &(origem, destino) in &projeto.dependencias {
        let (de, para) = (
            pasta_de(&projeto.arquivos[origem]),
            pasta_de(&projeto.arquivos[destino]),
        );
        if de == pasta && para != pasta {
            usa.insert(para);
        } else if para == pasta && de != pasta {
            usada_por.insert(de);
        }
    }
    let mut texto = format!(
        "Pasta: {pasta}\n{}\n",
        plural(arquivos.len(), "arquivo", "arquivos")
    );
    secao(&mut texto, "Usa as pastas", usa);
    secao(&mut texto, "É usada por", usada_por);
    secao(&mut texto, "Arquivos", arquivos);
    texto
}

// Texto do painel de detalhes de um arquivo: o que importa e quem o importa
pub fn detalhes_arquivo(projeto: &Projeto, arquivo: &str) -> String {
    let Some(indice) = projeto.arquivos.iter().position(|a| a == arquivo) else {
        return format!("{arquivo}: não está mais no projeto");
    };
    let importa = projeto
        .dependencias
        .iter()
        .filter(|d| d.0 == indice)
        .map(|d| projeto.arquivos[d.1].as_str());
    let importado = projeto
        .dependencias
        .iter()
        .filter(|d| d.1 == indice)
        .map(|d| projeto.arquivos[d.0].as_str());
    let mut texto = format!("Arquivo: {arquivo}\n");
    secao(&mut texto, "Importa", importa);
    secao(&mut texto, "É importado por", importado);
    texto
}
// #endregion

// #region Auxiliares
// Id do nó de um arquivo
fn id_arquivo(caminho: &str) -> String {
    format!("arquivo:{caminho}")
}

// "1 arquivo" / "3 arquivos"
fn plural(n: usize, um: &str, varios: &str) -> String {
    format!("{n} {}", if n == 1 { um } else { varios })
}

// Acrescenta uma seção com título e itens (ou "nenhum")
fn secao<'a>(texto: &mut String, titulo: &str, itens: impl IntoIterator<Item = &'a str>) {
    let itens: Vec<&str> = itens.into_iter().collect();
    texto.push_str(&format!("\n{titulo} ({}):\n", itens.len()));
    if itens.is_empty() {
        texto.push_str("  (nenhum)\n");
    }
    for item in itens {
        texto.push_str(&format!("  {item}\n"));
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // Projeto de exemplo: src/App importa src/util/data, que importa src/tipos
    fn exemplo() -> Projeto {
        Projeto {
            nome: "demo".into(),
            arquivos: vec![
                "README.md".into(),
                "src/App.tsx".into(),
                "src/tipos.ts".into(),
                "src/util/data.ts".into(),
            ],
            dependencias: vec![(1, 3), (3, 2)],
        }
    }

    #[test]
    fn pastas_somam_ligacoes() {
        let d = visao_pastas(&exemplo());
        assert_eq!(d.nos.len(), 3);
        assert_eq!(d.ligacoes.len(), 2);
        assert!(
            d.ligacoes
                .iter()
                .any(|l| l.de == "pasta:src" && l.para == "pasta:src/util")
        );
    }

    #[test]
    fn projeto_grande_cabe_no_zoom_minimo() {
        // 160 pastas e uma pasta com 120 arquivos: no zoom mínimo (0.3) de uma área de
        // 1100 x 700, o desenho inteiro aparece
        let mut arquivos: Vec<String> = (0..160).map(|i| format!("p{i}/a.rs")).collect();
        arquivos.extend((0..120).map(|i| format!("grande/f{i}.rs")));
        let p = Projeto {
            nome: "x".into(),
            arquivos,
            dependencias: vec![],
        };
        for d in [visao_pastas(&p), visao_arquivos(&p, "grande")] {
            let largura = d.nos.iter().map(|n| n.x + 300.0).fold(0.0, f64::max);
            let altura = d.nos.iter().map(|n| n.y + 72.0).fold(0.0, f64::max);
            assert!(
                largura * 0.3 <= 1100.0 - 80.0 && altura * 0.3 <= 700.0 - 80.0,
                "{largura} x {altura}"
            );
            let mut ids: Vec<&str> = d.nos.iter().map(|n| n.id.as_str()).collect();
            ids.sort();
            ids.dedup();
            assert_eq!(ids.len(), d.nos.len());
        }
    }

    #[test]
    fn muitas_profundidades_cabem_no_zoom_minimo() {
        // Como o projeto do QA: 106 pastas espalhadas em 11 níveis, a raiz à esquerda
        let mut arquivos = vec!["main.rs".to_string()];
        for i in 0..105 {
            let nivel = 1 + i % 11;
            let caminho: Vec<String> = (0..nivel)
                .map(|k| format!("n{k}_{}", i % (3 + k)))
                .collect();
            arquivos.push(format!("{}/f.rs", caminho.join("/")));
        }
        let p = Projeto {
            nome: "x".into(),
            arquivos,
            dependencias: vec![],
        };
        let d = visao_pastas(&p);
        let largura = d.nos.iter().map(|n| n.x + 300.0).fold(0.0, f64::max);
        let altura = d.nos.iter().map(|n| n.y + 84.0).fold(0.0, f64::max);
        assert!(
            largura * 0.3 <= 1100.0 - 40.0 && altura * 0.3 <= 700.0 - 40.0,
            "{largura} x {altura}"
        );
        let raiz = d.nos.iter().find(|n| n.id == "pasta:.").unwrap();
        assert_eq!((raiz.x, raiz.y), (0.0, 0.0), "a raiz na primeira coluna");
        // Da esquerda para a direita pela profundidade
        let x_de = |prof: usize| {
            d.nos
                .iter()
                .filter(|n| n.id != "pasta:." && n.id.matches('/').count() + 1 == prof)
                .map(|n| n.x)
                .fold(f64::NAN, f64::min)
        };
        assert!(x_de(1) <= x_de(5) && x_de(5) <= x_de(11));
    }

    #[test]
    fn arquivo_que_usa_e_e_usado_aparece_uma_vez() {
        let mut p = exemplo();
        p.dependencias.push((3, 1));
        let d = visao_arquivos(&p, "src/util");
        let mut ids: Vec<&str> = d.nos.iter().map(|n| n.id.as_str()).collect();
        let total = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), total, "sem id repetido: {ids:?}");
        assert_eq!(
            d.nos
                .iter()
                .filter(|n| n.id == "arquivo:src/App.tsx")
                .count(),
            1
        );
    }

    #[test]
    fn visao_de_pasta_traz_vizinhos() {
        let d = visao_arquivos(&exemplo(), "src/util");
        let ids: Vec<&str> = d.nos.iter().map(|n| n.id.as_str()).collect();
        assert_eq!(
            ids,
            vec![
                "arquivo:src/App.tsx",
                "arquivo:src/util/data.ts",
                "arquivo:src/tipos.ts"
            ]
        );
        assert_eq!(d.ligacoes.len(), 2);
    }

    #[test]
    fn analisa_pasta_real() {
        let raiz = std::env::temp_dir().join(format!("aurafetch-diagram-{}", std::process::id()));
        std::fs::create_dir_all(raiz.join("src")).unwrap();
        std::fs::write(raiz.join(".gitignore"), "gerado/\n").unwrap();
        std::fs::create_dir_all(raiz.join("gerado")).unwrap();
        std::fs::write(raiz.join("gerado/x.ts"), "").unwrap();
        std::fs::write(raiz.join("src/a.ts"), "import b from './b'").unwrap();
        std::fs::write(raiz.join("src/b.ts"), "export default 1").unwrap();
        std::fs::write(raiz.join("src/foto.png"), [0u8, 1, 2]).unwrap();
        let projeto = analisar(&raiz).unwrap();
        std::fs::remove_dir_all(&raiz).ok();
        // O .gitignore (oculto), a pasta ignorada e o binário ficam de fora
        assert_eq!(
            projeto.arquivos,
            vec!["src/a.ts".to_string(), "src/b.ts".into()]
        );
        assert_eq!(projeto.dependencias, vec![(0, 1)]);
    }
}
// #endregion
