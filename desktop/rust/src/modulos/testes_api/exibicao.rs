//! O que a tela Testes de API mostra, sem a tela: a árvore das suítes (com o resultado da
//! última execução em cada caso), a árvore do resultado e o texto do detalhe.

use std::path::PathBuf;

use aylis::controls::TreeNode;

use super::assercoes::Verificacao;
use super::execucao::{Execucao, ResultadoCaso};
use super::suite::Suite;

// #region Tipos
/// Uma suíte carregada da pasta (ou o erro de leitura, mostrado na árvore).
pub struct Carregada {
    pub arquivo: PathBuf,
    pub suite: Result<Suite, String>,
}

/// O que um nó da árvore aponta: `s3` é a suíte 3; `s3/caso/Lista` é o caso Lista dela.
#[derive(Debug, Clone, PartialEq)]
pub enum Alvo {
    Suite(usize),
    Caso(usize, String),
}
// #endregion

// #region Árvore das suítes
// As suítes e os casos, com ✓/✗ da última execução (fases antes e depois marcadas)
pub fn arvore_suites(suites: &[Carregada], ultima: Option<&Execucao>) -> Vec<TreeNode> {
    suites
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let nome_arquivo = c
                .arquivo
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            match &c.suite {
                Err(_) => TreeNode {
                    text: format!("⚠ {nome_arquivo} (não li: abra para ver o erro)"),
                    icon: "material:error".into(),
                    data: format!("s{i}"),
                    ..Default::default()
                },
                Ok(s) => {
                    let resultado = ultima.and_then(|e| {
                        e.suites
                            .iter()
                            .find(|r| r.arquivo == c.arquivo.display().to_string())
                    });
                    let filhos = s
                        .antes
                        .iter()
                        .map(|x| ("antes", x))
                        .chain(s.casos.iter().map(|x| ("caso", x)))
                        .chain(s.depois.iter().map(|x| ("depois", x)))
                        .map(|(fase, caso)| {
                            let r = resultado
                                .and_then(|r| r.casos.iter().find(|x| x.nome == caso.nome));
                            let prefixo = match fase {
                                "antes" => "antes · ",
                                "depois" => "depois · ",
                                _ => "",
                            };
                            TreeNode {
                                text: format!("{}{prefixo}{}", marca(r), caso.nome),
                                data: format!("s{i}/caso/{}", caso.nome),
                                ..Default::default()
                            }
                        })
                        .collect();
                    // Só os casos ([antes]/[depois] não contam, como no resumo)
                    let resumo = resultado.map(|r| {
                        let casos = r.casos.iter().filter(|c| Execucao::e_caso(c));
                        let ok = casos.clone().filter(|c| c.passou).count();
                        format!(" · {ok}/{}", casos.count())
                    });
                    TreeNode {
                        text: format!("{}{}", s.nome, resumo.unwrap_or_default()),
                        icon: "material:description".into(),
                        data: format!("s{i}"),
                        expanded: true,
                        children: filhos,
                        ..Default::default()
                    }
                }
            }
        })
        .collect()
}

// O sinal do caso: ✓ passou, ✗ falhou, ○ pulado, nada se não rodou
fn marca(r: Option<&ResultadoCaso>) -> &'static str {
    match r {
        None => "",
        Some(c) if c.pulado.is_some() => "○ ",
        Some(c) if c.passou => "✓ ",
        Some(_) => "✗ ",
    }
}

// O caminho (índices) do nó com esse `data` na árvore
pub fn caminho_do_no(nos: &[TreeNode], data: &str) -> Option<Vec<usize>> {
    for (i, n) in nos.iter().enumerate() {
        if n.data == data {
            return Some(vec![i]);
        }
        if let Some(mut resto) = caminho_do_no(&n.children, data) {
            resto.insert(0, i);
            return Some(resto);
        }
    }
    None
}

// O alvo de um nó pelo `data`
pub fn alvo(data: &str) -> Option<Alvo> {
    let resto = data.strip_prefix('s')?;
    match resto.split_once("/caso/") {
        Some((i, nome)) => Some(Alvo::Caso(i.parse().ok()?, nome.to_string())),
        None => Some(Alvo::Suite(resto.parse().ok()?)),
    }
}
// #endregion

// #region Árvore do resultado
// Suíte → caso → asserção; os casos que falharam vêm abertos
pub fn arvore_resultado(e: &Execucao) -> Vec<TreeNode> {
    e.suites
        .iter()
        .enumerate()
        .map(|(si, s)| {
            let mut filhos: Vec<TreeNode> = Vec::new();
            if let Some(erro) = &s.erro {
                filhos.push(TreeNode {
                    text: format!(
                        "✗ a suíte não rodou: {}",
                        crate::compartilhado::texto::encurtar(erro, 120)
                    ),
                    data: format!("{si}/erro"),
                    ..Default::default()
                });
            }
            for (ci, c) in s.casos.iter().enumerate() {
                let verificacoes = c
                    .verificacoes
                    .iter()
                    .enumerate()
                    .map(|(vi, v)| TreeNode {
                        text: format!("{} {}", if v.passou { "✓" } else { "✗" }, v.descricao),
                        data: format!("{si}/{ci}/{vi}"),
                        ..Default::default()
                    })
                    .collect::<Vec<_>>();
                let fase = match c.fase.as_str() {
                    "antes" => "antes · ",
                    "depois" => "depois · ",
                    _ => "",
                };
                filhos.push(TreeNode {
                    text: format!("{}{fase}{} · {} ms", marca(Some(c)), c.nome, c.duracao_ms),
                    data: format!("{si}/{ci}"),
                    expanded: !c.passou && c.pulado.is_none(),
                    children: verificacoes,
                    ..Default::default()
                });
            }
            let casos = s.casos.iter().filter(|c| Execucao::e_caso(c));
            let ok = casos.clone().filter(|c| c.passou).count();
            TreeNode {
                text: format!("{} · {ok}/{} · {} ms", s.nome, casos.count(), s.duracao_ms),
                icon: "material:description".into(),
                data: format!("{si}"),
                expanded: true,
                children: filhos,
                ..Default::default()
            }
        })
        .collect()
}

// O texto do detalhe de um nó do resultado ("0", "0/2", "0/2/1" ou "0/erro")
pub fn detalhe(e: &Execucao, data: &str) -> String {
    let partes: Vec<&str> = data.split('/').collect();
    let Some(s) = partes
        .first()
        .and_then(|p| p.parse::<usize>().ok())
        .and_then(|i| e.suites.get(i))
    else {
        return String::new();
    };
    if partes.get(1) == Some(&"erro") {
        return format!(
            "A suíte \"{}\" não rodou.\n\n{}",
            s.nome,
            s.erro.clone().unwrap_or_default()
        );
    }
    let caso = partes
        .get(1)
        .and_then(|p| p.parse::<usize>().ok())
        .and_then(|i| s.casos.get(i));
    let Some(c) = caso else {
        let t = s.casos.iter();
        let (ok, pulados) = (
            t.clone().filter(|c| c.passou).count(),
            t.filter(|c| c.pulado.is_some()).count(),
        );
        return format!(
            "{}\n{}\n\n{ok} de {} casos passaram{} · {} ms",
            s.nome,
            s.arquivo,
            s.casos.len(),
            if pulados > 0 {
                format!(" · {pulados} pulados")
            } else {
                String::new()
            },
            s.duracao_ms
        );
    };
    match partes
        .get(2)
        .and_then(|p| p.parse::<usize>().ok())
        .and_then(|i| c.verificacoes.get(i))
    {
        Some(v) => detalhe_verificacao(v) + "\n\n" + &detalhe_caso(c),
        None => detalhe_caso(c),
    }
}

// Uma asserção: o esperado, o obtido e o diff
fn detalhe_verificacao(v: &Verificacao) -> String {
    let mut s = format!(
        "{} {}\n  esperado: {}\n  obtido:   {}",
        if v.passou { "✓" } else { "✗" },
        v.descricao,
        v.esperado,
        v.obtido
    );
    if !v.diff.is_empty() {
        s.push_str("\n\n  diff (- esperado, + obtido):\n");
        for l in &v.diff {
            s.push_str("  ");
            s.push_str(l);
            s.push('\n');
        }
    }
    s
}

// Um caso inteiro: as falhas, as extrações, o pedido e a resposta
pub fn detalhe_caso(c: &ResultadoCaso) -> String {
    let mut s = format!("{}{} · {} ms\n", marca(Some(c)), c.nome, c.duracao_ms);
    if let Some(m) = &c.pulado {
        s.push_str(&format!("Pulado: {m}\n"));
    }
    if let Some(erro) = &c.erro {
        s.push_str(&format!("\n✗ {erro}\n"));
    }
    if !c.verificacoes.is_empty() {
        s.push('\n');
        for v in &c.verificacoes {
            s.push_str(&detalhe_verificacao(v));
            s.push('\n');
        }
    }
    if !c.extraidas.is_empty() {
        s.push_str("\nExtraído:\n");
        for (k, v) in &c.extraidas {
            s.push_str(&format!("  {k} = {v}\n"));
        }
    }
    if !c.pedido.url.is_empty() {
        s.push_str(&format!(
            "\n── Pedido ──\n{} {}\n",
            c.pedido.metodo, c.pedido.url
        ));
        for (k, v) in &c.pedido.headers {
            s.push_str(&format!("{k}: {v}\n"));
        }
        if !c.pedido.corpo.is_empty() {
            s.push('\n');
            s.push_str(&c.pedido.corpo);
            s.push('\n');
        }
    }
    if let Some(r) = &c.resposta {
        s.push_str(&format!(
            "\n── Resposta ── {} · {} ms{}\n",
            r.status,
            r.tempo_ms,
            if r.cortado { " · corpo cortado" } else { "" }
        ));
        for (k, v) in &r.headers {
            s.push_str(&format!("{k}: {v}\n"));
        }
        if !r.corpo.is_empty() {
            s.push('\n');
            s.push_str(&r.corpo);
            s.push('\n');
        }
    }
    s
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::testes_api::execucao::ResultadoSuite;

    // A árvore das suítes marca o resultado; o alvo volta do data; o detalhe tem o diff
    #[test]
    fn arvores_e_detalhe() {
        let s = super::super::suite::ler_texto(
            "nome: A\nantes:\n  - { nome: Login, pedido: { url: x } }\ncasos:\n  - { nome: Lista, pedido: { url: x } }\n  - { nome: Cria, pedido: { url: x } }",
            "a",
        )
        .unwrap();
        let carregadas = vec![
            Carregada {
                arquivo: "/p/a.yaml".into(),
                suite: Ok(s),
            },
            Carregada {
                arquivo: "/p/b.yaml".into(),
                suite: Err("linha 3".into()),
            },
        ];
        let falha = Verificacao {
            descricao: "status".into(),
            passou: false,
            esperado: "201".into(),
            obtido: "409".into(),
            diff: vec!["- 1".into(), "+ 2".into()],
        };
        let e = Execucao {
            suites: vec![ResultadoSuite {
                nome: "A".into(),
                arquivo: "/p/a.yaml".into(),
                casos: vec![
                    ResultadoCaso {
                        nome: "Login".into(),
                        fase: "antes".into(),
                        passou: true,
                        ..Default::default()
                    },
                    ResultadoCaso {
                        nome: "Lista".into(),
                        fase: "caso".into(),
                        passou: true,
                        ..Default::default()
                    },
                    ResultadoCaso {
                        nome: "Cria".into(),
                        fase: "caso".into(),
                        verificacoes: vec![falha],
                        ..Default::default()
                    },
                ],
                ..Default::default()
            }],
            ..Default::default()
        };
        let a = arvore_suites(&carregadas, Some(&e));
        // QA r4: [antes]/[depois] fora da conta, como no resumo
        assert_eq!(a[0].text, "A · 1/2");
        let textos: Vec<&str> = a[0].children.iter().map(|n| n.text.as_str()).collect();
        assert_eq!(textos, ["✓ antes · Login", "✓ Lista", "✗ Cria"]);
        assert!(a[1].text.starts_with("⚠ b.yaml"));
        assert_eq!(
            alvo(&a[0].children[2].data),
            Some(Alvo::Caso(0, "Cria".into()))
        );
        assert_eq!(alvo("s1"), Some(Alvo::Suite(1)));
        let r = arvore_resultado(&e);
        assert!(r[0].text.starts_with("A · 1/2 ·"), "{}", r[0].text);
        assert!(r[0].children[2].expanded && !r[0].children[1].expanded);
        let d = detalhe(&e, &r[0].children[2].children[0].data);
        assert!(
            d.contains("esperado: 201") && d.contains("obtido:   409") && d.contains("  - 1"),
            "{d}"
        );
    }
}
// #endregion
