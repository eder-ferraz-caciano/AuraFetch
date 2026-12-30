//! As visões de um projeto viram uma cena: os nós (cards de tabela, de ação e de passo), o
//! tamanho de cada um, a posição (a gravada ou a automática) e as ligações já roteadas.

use std::collections::BTreeMap;

use crate::modulos::fluxos::dados::layout::Posicoes;
use crate::modulos::fluxos::modelo::{Operacao, ProjetoCompleto, Tabela, Visao};
use crate::modulos::fluxos::roteamento::{Lado, Pedido, Porta, Retangulo, Roteador};

// #region Medidas
/// A altura do título do card.
pub const TITULO: f32 = 34.0;
/// A altura de uma linha de campo.
pub const LINHA: f32 = 22.0;
/// A margem de baixo do card.
pub const RODAPE: f32 = 8.0;
/// A largura média de um caractere (fonte de 12 px) para medir sem a tela.
pub const CARACTERE: f32 = 7.0;
/// Espaços do layout automático.
const ESPACO_X: f32 = 120.0;
const ESPACO_Y: f32 = 60.0;
// #endregion

// #region Tipos
/// O tipo de nó.
#[derive(Clone, Debug, PartialEq)]
pub enum TipoNo {
    /// Uma tabela (pelo nome).
    Tabela(String),
    /// Uma ação (pelo id).
    Acao(i64),
    /// Um passo de fluxo: o id do passo, a ordem e a ação dele.
    Passo {
        id: i64,
        fluxo: i64,
        ordem: usize,
        acao: Option<i64>,
    },
}

/// Uma linha dentro do card (um campo da tabela; no card de ação, a tabela tocada).
#[derive(Clone, Debug, PartialEq)]
pub struct LinhaNo {
    pub texto: String,
    pub tipo: String,
    pub pk: bool,
    pub fk: bool,
    pub nulo: bool,
}

/// Um nó da cena.
#[derive(Clone, Debug, PartialEq)]
pub struct No {
    /// A chave do nó no layout (`t:animal`, `a:3`, `p:7`).
    pub chave: String,
    pub tipo: TipoNo,
    pub titulo: String,
    pub subtitulo: String,
    pub linhas: Vec<LinhaNo>,
    pub x: f32,
    pub y: f32,
    pub largura: f32,
    pub altura: f32,
}

impl No {
    // O retângulo do card
    pub fn retangulo(&self) -> Retangulo {
        Retangulo {
            x: self.x,
            y: self.y,
            largura: self.largura,
            altura: self.altura,
        }
    }

    // O y do meio da linha `i`
    pub fn y_linha(&self, i: usize) -> f32 {
        self.y + TITULO + LINHA * i as f32 + LINHA / 2.0
    }

    // A linha do campo pelo nome
    pub fn linha(&self, campo: &str) -> Option<usize> {
        self.linhas.iter().position(|l| l.texto == campo)
    }
}

/// O tipo de ligação.
#[derive(Clone, Debug, PartialEq)]
pub enum TipoLigacao {
    /// A FK de `de.campo` para `para.campo`.
    Fk { campo: String, ref_campo: String },
    /// A ação (ou o passo) faz operações na tabela.
    Operacao(Vec<Operacao>),
    /// Um passo leva ao próximo.
    Sequencia,
}

/// Uma ligação já roteada (pontos vazios: não houve rota livre).
#[derive(Clone, Debug, PartialEq)]
pub struct Ligacao {
    pub de: String,
    pub para: String,
    pub tipo: TipoLigacao,
    /// A cor da relação (o índice na paleta).
    pub cor: usize,
    pub pontos: Vec<(f32, f32)>,
}

/// A cena de uma visão.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cena {
    pub nos: Vec<No>,
    pub ligacoes: Vec<Ligacao>,
}

impl Cena {
    // O nó pela chave
    pub fn no(&self, chave: &str) -> Option<&No> {
        self.nos.iter().find(|n| n.chave == chave)
    }

    // O nó pela chave, para mudar
    pub fn no_mut(&mut self, chave: &str) -> Option<&mut No> {
        self.nos.iter_mut().find(|n| n.chave == chave)
    }

    // As posições atuais (para gravar o layout)
    pub fn posicoes(&self) -> Posicoes {
        self.nos
            .iter()
            .map(|n| (n.chave.clone(), (n.x, n.y, String::new())))
            .collect()
    }
}
// #endregion

// #region Paleta
/// A paleta das relações: cores distinguíveis por quem tem daltonismo (base Okabe-Ito e
/// Paul Tol), legíveis no fundo claro e no escuro. Passou de 10, o traço muda (tracejado).
pub const PALETA: [&str; 10] = [
    "#0072B2", "#E69F00", "#009E73", "#CC79A7", "#D55E00", "#56B4E9", "#AA4499", "#44AA99",
    "#999933", "#882255",
];

// A cor de cada operação (e a letra no selo, para não depender só da cor)
pub fn cor_operacao(o: Operacao) -> &'static str {
    match o {
        Operacao::Insert => "#16A34A",
        Operacao::Update => "#D97706",
        Operacao::Select => "#2563EB",
        Operacao::Delete => "#DC2626",
    }
}
// #endregion

// #region Montar
// Os nós de tabela
fn no_tabela(t: &Tabela) -> No {
    let linhas: Vec<LinhaNo> = t
        .campos
        .iter()
        .map(|c| LinhaNo {
            texto: c.nome.clone(),
            tipo: c.tipo.clone(),
            pk: c.pk,
            fk: c.e_fk(),
            nulo: c.nulo,
        })
        .collect();
    let maior = linhas
        .iter()
        .map(|l| l.texto.chars().count() + l.tipo.chars().count() + 6)
        .max()
        .unwrap_or(0)
        .max(t.nome.chars().count() + 4);
    let largura = (maior as f32 * CARACTERE + 36.0).clamp(190.0, 380.0);
    let altura = TITULO + LINHA * linhas.len().max(1) as f32 + RODAPE;
    No {
        chave: format!("t:{}", t.nome),
        tipo: TipoNo::Tabela(t.nome.clone()),
        titulo: t.nome.clone(),
        subtitulo: t.descricao.clone(),
        linhas,
        x: 0.0,
        y: 0.0,
        largura,
        altura,
    }
}

// O card de uma ação (ou passo): o título e uma linha por tabela tocada, com as operações
fn no_acao(
    chave: String,
    tipo: TipoNo,
    titulo: String,
    subtitulo: String,
    acao: Option<&crate::modulos::fluxos::modelo::Acao>,
) -> No {
    let linhas: Vec<LinhaNo> = acao
        .map(|a| {
            a.grupos()
                .into_iter()
                .map(|(t, ops)| {
                    let mut letras: Vec<&str> = Vec::new();
                    for o in &ops {
                        if !letras.contains(&o.operacao.letra()) {
                            letras.push(o.operacao.letra());
                        }
                    }
                    LinhaNo {
                        texto: t,
                        tipo: letras.join(""),
                        pk: false,
                        fk: false,
                        nulo: false,
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let maior = linhas
        .iter()
        .map(|l| l.texto.chars().count() + 6)
        .max()
        .unwrap_or(0)
        .max(titulo.chars().count() + 4);
    let largura = (maior as f32 * CARACTERE + 40.0).clamp(200.0, 340.0);
    let altura =
        TITULO + LINHA * linhas.len() as f32 + RODAPE + if linhas.is_empty() { 4.0 } else { 0.0 };
    No {
        chave,
        tipo,
        titulo,
        subtitulo,
        linhas,
        x: 0.0,
        y: 0.0,
        largura,
        altura,
    }
}

// Monta a cena da visão: nós, layout (gravado ou automático) e as ligações roteadas
pub fn montar(
    projeto: &ProjetoCompleto,
    visao: Visao,
    posicoes: &Posicoes,
) -> Result<Cena, String> {
    let mut cena = Cena::default();
    let mut fluxo_nos: Vec<String> = Vec::new();
    match visao {
        Visao::Tabelas => {
            cena.nos.extend(projeto.tabelas.iter().map(no_tabela));
        }
        Visao::Misto => {
            for a in &projeto.acoes {
                cena.nos.push(no_acao(
                    format!("a:{}", a.id),
                    TipoNo::Acao(a.id),
                    a.nome.clone(),
                    a.descricao.clone(),
                    Some(a),
                ));
            }
            cena.nos.extend(projeto.tabelas.iter().map(no_tabela));
        }
        Visao::Fluxos => {
            for f in &projeto.fluxos {
                for (i, p) in f.passos.iter().enumerate() {
                    let acao = p.acao_id.and_then(|id| projeto.acao(id));
                    let nome = if p.nome.is_empty() {
                        acao.map(|a| a.nome.clone())
                            .unwrap_or_else(|| "(sem ação)".into())
                    } else {
                        p.nome.clone()
                    };
                    cena.nos.push(no_acao(
                        format!("p:{}", p.id),
                        TipoNo::Passo {
                            id: p.id,
                            fluxo: f.id,
                            ordem: i,
                            acao: p.acao_id,
                        },
                        format!("{} · {}", i + 1, nome),
                        f.nome.clone(),
                        acao,
                    ));
                }
            }
        }
        Visao::Fluxo(id) => {
            let f = projeto
                .fluxo(id)
                .ok_or_else(|| format!("O fluxo {id} não existe."))?;
            for (i, p) in f.passos.iter().enumerate() {
                let acao = p.acao_id.and_then(|id| projeto.acao(id));
                let nome = if p.nome.is_empty() {
                    acao.map(|a| a.nome.clone())
                        .unwrap_or_else(|| "(sem ação)".into())
                } else {
                    p.nome.clone()
                };
                let chave = format!("p:{}", p.id);
                fluxo_nos.push(chave.clone());
                cena.nos.push(no_acao(
                    chave,
                    TipoNo::Passo {
                        id: p.id,
                        fluxo: f.id,
                        ordem: i,
                        acao: p.acao_id,
                    },
                    format!("{} · {}", i + 1, nome),
                    f.nome.clone(),
                    acao,
                ));
            }
            let usadas = projeto.tabelas_do_fluxo(f);
            cena.nos.extend(
                projeto
                    .tabelas
                    .iter()
                    .filter(|t| usadas.contains(&t.nome))
                    .map(no_tabela),
            );
        }
    }
    organizar(&mut cena, projeto, visao);
    let mut soltos = Vec::new();
    for (i, n) in cena.nos.iter_mut().enumerate() {
        match posicoes.get(&n.chave) {
            Some((x, y, _)) if x.is_finite() && y.is_finite() => {
                n.x = *x;
                n.y = *y;
            }
            _ => soltos.push(i),
        }
    }
    // Com layout gravado, os nós novos (sem posição) vão numa coluna à direita de tudo
    if !soltos.is_empty() && soltos.len() < cena.nos.len() {
        let x = cena
            .nos
            .iter()
            .enumerate()
            .filter(|(i, _)| !soltos.contains(i))
            .map(|(_, n)| n.x + n.largura)
            .fold(f32::MIN, f32::max)
            + ESPACO_X;
        let mut y = cena
            .nos
            .iter()
            .enumerate()
            .filter(|(i, _)| !soltos.contains(i))
            .map(|(_, n)| n.y)
            .fold(f32::MAX, f32::min);
        for i in soltos {
            let n = &mut cena.nos[i];
            n.x = x;
            n.y = y;
            y += n.altura + ESPACO_Y;
        }
    }
    cena.ligacoes = ligacoes(&cena, projeto, visao);
    rotear(&mut cena);
    Ok(cena)
}

// As ligações da visão (ainda sem pontos)
fn ligacoes(cena: &Cena, projeto: &ProjetoCompleto, visao: Visao) -> Vec<Ligacao> {
    let tem = |chave: &str| cena.no(chave).is_some();
    let mut v = Vec::new();
    // FKs entre as tabelas presentes
    if visao != Visao::Fluxos {
        for t in &projeto.tabelas {
            for c in t.campos.iter().filter(|c| c.e_fk()) {
                let (de, para) = (format!("t:{}", t.nome), format!("t:{}", c.fk_tabela));
                if tem(&de) && tem(&para) {
                    let ref_campo = if c.fk_campo.is_empty() {
                        projeto
                            .tabela(&c.fk_tabela)
                            .and_then(|r| r.campos.iter().find(|x| x.pk))
                            .map(|x| x.nome.clone())
                            .unwrap_or_default()
                    } else {
                        c.fk_campo.clone()
                    };
                    v.push(Ligacao {
                        de,
                        para,
                        tipo: TipoLigacao::Fk {
                            campo: c.nome.clone(),
                            ref_campo,
                        },
                        cor: 0,
                        pontos: Vec::new(),
                    });
                }
            }
        }
    }
    // Operações: ação/passo → tabela
    for n in &cena.nos {
        let acao = match n.tipo {
            TipoNo::Acao(id) => projeto.acao(id),
            TipoNo::Passo { acao: Some(id), .. } => projeto.acao(id),
            _ => None,
        };
        let Some(a) = acao else { continue };
        for (t, ops) in a.grupos() {
            let para = format!("t:{t}");
            if tem(&para) {
                let mut tipos: Vec<Operacao> = Vec::new();
                for o in ops {
                    if !tipos.contains(&o.operacao) {
                        tipos.push(o.operacao);
                    }
                }
                v.push(Ligacao {
                    de: n.chave.clone(),
                    para,
                    tipo: TipoLigacao::Operacao(tipos),
                    cor: 0,
                    pontos: Vec::new(),
                });
            }
        }
    }
    // Sequência dos passos de cada fluxo
    let mut por_fluxo: BTreeMap<i64, Vec<(usize, String)>> = BTreeMap::new();
    for n in &cena.nos {
        if let TipoNo::Passo { fluxo, ordem, .. } = n.tipo {
            por_fluxo
                .entry(fluxo)
                .or_default()
                .push((ordem, n.chave.clone()));
        }
    }
    for passos in por_fluxo.values_mut() {
        passos.sort();
        for w in passos.windows(2) {
            v.push(Ligacao {
                de: w[0].1.clone(),
                para: w[1].1.clone(),
                tipo: TipoLigacao::Sequencia,
                cor: 0,
                pontos: Vec::new(),
            });
        }
    }
    for (i, l) in v.iter_mut().enumerate() {
        l.cor = i;
    }
    v
}

// Layout automático: passos numa linha em cima (um fluxo por linha), ações numa coluna à
// esquerda, tabelas em camadas pelas FKs (as referenciadas à esquerda)
fn organizar(cena: &mut Cena, projeto: &ProjetoCompleto, visao: Visao) {
    let mut y_topo = 0.0f32;
    // Passos por fluxo, em linhas
    let mut linha_atual: Option<i64> = None;
    let mut x = 0.0f32;
    let mut altura_linha = 0.0f32;
    for n in cena
        .nos
        .iter_mut()
        .filter(|n| matches!(n.tipo, TipoNo::Passo { .. }))
    {
        let TipoNo::Passo { fluxo, .. } = n.tipo else {
            continue;
        };
        if linha_atual != Some(fluxo) {
            if linha_atual.is_some() {
                y_topo += altura_linha + ESPACO_Y * 1.5;
            }
            linha_atual = Some(fluxo);
            x = 0.0;
            altura_linha = 0.0;
        }
        n.x = x;
        n.y = y_topo;
        x += n.largura + ESPACO_X * 0.8;
        altura_linha = altura_linha.max(n.altura);
    }
    if linha_atual.is_some() {
        y_topo += altura_linha + ESPACO_Y * 2.0;
    }
    // Ações numa coluna
    let mut x_tabelas = 0.0f32;
    let mut y = y_topo;
    let mut largura_acoes = 0.0f32;
    for n in cena
        .nos
        .iter_mut()
        .filter(|n| matches!(n.tipo, TipoNo::Acao(_)))
    {
        n.x = 0.0;
        n.y = y;
        y += n.altura + ESPACO_Y * 0.7;
        largura_acoes = largura_acoes.max(n.largura);
    }
    if largura_acoes > 0.0 {
        x_tabelas = largura_acoes + ESPACO_X * 1.6;
    }
    // Tabelas: a camada é a profundidade pelas FKs (sem ciclos infinitos)
    let nomes: Vec<String> = cena
        .nos
        .iter()
        .filter_map(|n| {
            if let TipoNo::Tabela(t) = &n.tipo {
                Some(t.clone())
            } else {
                None
            }
        })
        .collect();
    let mut camada: BTreeMap<String, usize> = nomes.iter().map(|n| (n.clone(), 0)).collect();
    for _ in 0..nomes.len().min(30) {
        let mut mudou = false;
        let presentes: Vec<&Tabela> = projeto
            .tabelas
            .iter()
            .filter(|t| camada.contains_key(&t.nome))
            .collect();
        for t in presentes {
            for c in t
                .campos
                .iter()
                .filter(|c| c.e_fk() && c.fk_tabela != t.nome)
            {
                if let Some(&cr) = camada.get(&c.fk_tabela) {
                    let atual = camada[&t.nome];
                    if atual < cr + 1 && cr + 1 < nomes.len() {
                        camada.insert(t.nome.clone(), cr + 1);
                        mudou = true;
                    }
                }
            }
        }
        if !mudou {
            break;
        }
    }
    let max_camada = camada.values().copied().max().unwrap_or(0);
    let mut x = x_tabelas;
    let limite_coluna = 1400.0f32;
    for c in 0..=max_camada {
        let mut y = y_topo;
        let mut largura = 0.0f32;
        let mut x_col = x;
        for n in cena.nos.iter_mut() {
            let TipoNo::Tabela(t) = &n.tipo else { continue };
            if camada.get(t) != Some(&c) {
                continue;
            }
            if y > y_topo && y + n.altura > y_topo + limite_coluna {
                x_col += largura + ESPACO_X * 0.6;
                y = y_topo;
                largura = 0.0;
            }
            n.x = x_col;
            n.y = y;
            y += n.altura + ESPACO_Y;
            largura = largura.max(n.largura);
        }
        if largura > 0.0 {
            x = x_col + largura + ESPACO_X;
        }
    }
    // Na visão de um fluxo, os passos ficam centralizados em cima das tabelas
    let _ = visao;
}

// As portas de uma ligação: o lado de cada card virado para o outro
fn portas(cena: &Cena, l: &Ligacao) -> Option<(Porta, Porta)> {
    let a = cena.no(&l.de)?;
    let b = cena.no(&l.para)?;
    let (ya, yb) = match &l.tipo {
        TipoLigacao::Fk { campo, ref_campo } => (
            a.linha(campo)
                .map(|i| a.y_linha(i))
                .unwrap_or(a.y + TITULO / 2.0),
            b.linha(ref_campo)
                .map(|i| b.y_linha(i))
                .unwrap_or(b.y + TITULO / 2.0),
        ),
        TipoLigacao::Operacao(_) => {
            let t = if let TipoNo::Tabela(t) = &b.tipo {
                t.clone()
            } else {
                String::new()
            };
            (
                a.linha(&t)
                    .map(|i| a.y_linha(i))
                    .unwrap_or(a.y + TITULO / 2.0),
                b.y + TITULO / 2.0,
            )
        }
        TipoLigacao::Sequencia => (a.y + TITULO / 2.0, b.y + TITULO / 2.0),
    };
    // Laço na mesma tabela: sai e volta pela direita
    if l.de == l.para {
        let x = a.x + a.largura;
        return Some((
            Porta {
                ponto: (x, ya),
                lado: Lado::Direita,
            },
            Porta {
                ponto: (x, a.y + TITULO / 2.0),
                lado: Lado::Direita,
            },
        ));
    }
    let centro_a = a.x + a.largura / 2.0;
    let centro_b = b.x + b.largura / 2.0;
    let sobrepoe_x = a.x < b.x + b.largura && b.x < a.x + a.largura;
    if sobrepoe_x {
        // Um em cima do outro: mesma lateral, a do lado mais livre (direita)
        let x_a = a.x + a.largura;
        let x_b = b.x + b.largura;
        return Some((
            Porta {
                ponto: (x_a, ya),
                lado: Lado::Direita,
            },
            Porta {
                ponto: (x_b, yb),
                lado: Lado::Direita,
            },
        ));
    }
    if centro_a < centro_b {
        Some((
            Porta {
                ponto: (a.x + a.largura, ya),
                lado: Lado::Direita,
            },
            Porta {
                ponto: (b.x, yb),
                lado: Lado::Esquerda,
            },
        ))
    } else {
        Some((
            Porta {
                ponto: (a.x, ya),
                lado: Lado::Esquerda,
            },
            Porta {
                ponto: (b.x + b.largura, yb),
                lado: Lado::Direita,
            },
        ))
    }
}

// Roteia todas as ligações (as FKs primeiro, as mais curtas antes)
pub fn rotear(cena: &mut Cena) {
    let retangulos: Vec<Retangulo> = cena.nos.iter().map(No::retangulo).collect();
    let mut roteador = Roteador::novo(&retangulos, &[]);
    let mut ordem: Vec<(usize, f32)> = cena
        .ligacoes
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let d = portas(cena, l)
                .map(|(a, b)| (a.ponto.0 - b.ponto.0).abs() + (a.ponto.1 - b.ponto.1).abs())
                .unwrap_or(f32::MAX);
            (i, d)
        })
        .collect();
    ordem.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    for (i, _) in ordem {
        let pontos = portas(cena, &cena.ligacoes[i])
            .and_then(|(de, para)| roteador.rotear(&Pedido { de, para }))
            .unwrap_or_default();
        cena.ligacoes[i].pontos = pontos;
    }
    // As que ainda correm juntas ganham pistas próprias
    let mut rotas: Vec<Vec<(f32, f32)>> = cena.ligacoes.iter().map(|l| l.pontos.clone()).collect();
    crate::modulos::fluxos::roteamento::afastar(&mut rotas, &retangulos);
    for (l, r) in cena.ligacoes.iter_mut().zip(rotas) {
        l.pontos = r;
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::fluxos::seed;

    #[test]
    fn as_quatro_visoes_do_exemplo_tem_rotas_que_nao_passam_por_baixo_de_card() {
        let p = seed::exemplo();
        let mut visoes = vec![Visao::Misto, Visao::Tabelas, Visao::Fluxos];
        visoes.extend(p.fluxos.iter().map(|f| Visao::Fluxo(f.id)));
        for v in visoes {
            let cena = montar(&p, v, &Posicoes::new()).unwrap();
            assert!(!cena.nos.is_empty(), "{v:?} vazia");
            for l in &cena.ligacoes {
                assert!(l.pontos.len() >= 2, "{v:?}: sem rota {} → {}", l.de, l.para);
                for w in l.pontos.windows(2) {
                    for n in &cena.nos {
                        assert!(
                            !n.retangulo().cruza(w[0], w[1]),
                            "{v:?}: {} → {} passa por baixo de {}",
                            l.de,
                            l.para,
                            n.chave
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn linhas_diferentes_nao_correm_juntas_no_meio_do_caminho() {
        let p = seed::exemplo();
        let mut visoes = vec![Visao::Misto, Visao::Tabelas, Visao::Fluxos];
        visoes.extend(p.fluxos.iter().map(|f| Visao::Fluxo(f.id)));
        for v in visoes {
            let cena = montar(&p, v, &Posicoes::new()).unwrap();
            // Os trechos do meio de cada rota (os das portas podem convergir no card)
            let meio = |l: &Ligacao| -> Vec<((f32, f32), (f32, f32))> {
                let n = l.pontos.len();
                (1..n.saturating_sub(2))
                    .map(|i| (l.pontos[i], l.pontos[i + 1]))
                    .collect()
            };
            let mut juntas = 0;
            for (i, a) in cena.ligacoes.iter().enumerate() {
                for b in cena.ligacoes.iter().skip(i + 1) {
                    for (a0, a1) in meio(a) {
                        for (b0, b1) in meio(b) {
                            let va = (a0.0 - a1.0).abs() < 0.01;
                            let vb = (b0.0 - b1.0).abs() < 0.01;
                            if va != vb {
                                continue;
                            }
                            let (fa, fb, la, ha, lb, hb) = if va {
                                (
                                    a0.0,
                                    b0.0,
                                    a0.1.min(a1.1),
                                    a0.1.max(a1.1),
                                    b0.1.min(b1.1),
                                    b0.1.max(b1.1),
                                )
                            } else {
                                (
                                    a0.1,
                                    b0.1,
                                    a0.0.min(a1.0),
                                    a0.0.max(a1.0),
                                    b0.0.min(b1.0),
                                    b0.0.max(b1.0),
                                )
                            };
                            if (fa - fb).abs() < 0.5 && ha.min(hb) - la.max(lb) > 20.0 {
                                juntas += 1;
                            }
                        }
                    }
                }
            }
            assert!(
                juntas == 0,
                "{v:?}: {juntas} trechos de linhas diferentes correm juntos"
            );
        }
    }

    #[test]
    fn a_visao_de_um_fluxo_so_tem_as_tabelas_dele() {
        let p = seed::exemplo();
        let f = &p.fluxos[0];
        let cena = montar(&p, Visao::Fluxo(f.id), &Posicoes::new()).unwrap();
        let usadas = p.tabelas_do_fluxo(f);
        for n in &cena.nos {
            if let TipoNo::Tabela(t) = &n.tipo {
                assert!(usadas.contains(t), "{t} não é do fluxo");
            }
        }
        assert!(
            cena.nos
                .iter()
                .any(|n| matches!(n.tipo, TipoNo::Passo { .. }))
        );
    }
}
// #endregion
