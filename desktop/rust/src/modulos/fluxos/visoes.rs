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
/// A faixa do título de uma área (as linhas não passam por cima dela).
pub const AREA_TITULO: f32 = 30.0;
/// O respiro entre a borda da área e os cards de dentro.
pub const AREA_MARGEM: f32 = 22.0;
/// O tamanho mínimo de uma área.
pub const AREA_MIN: (f32, f32) = (180.0, 90.0);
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
    /// Uma área recolhida (pelo id): um card só com o nome e a contagem de tabelas.
    Area(i64),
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

/// Uma área aberta na cena: o retângulo translúcido com o título (as mães antes das filhas).
#[derive(Clone, Debug, PartialEq)]
pub struct AreaCena {
    /// A chave no layout (`r:<id>`).
    pub chave: String,
    pub id: i64,
    pub nome: String,
    /// A cor (#RRGGBB) já resolvida.
    pub cor: String,
    /// A chave da área-mãe aberta, se houver.
    pub mae: Option<String>,
    pub x: f32,
    pub y: f32,
    pub largura: f32,
    pub altura: f32,
    /// As tabelas dela e das filhas no projeto (não só as da visão).
    pub tabelas: usize,
    /// Quantas dessas estão nesta visão.
    pub na_visao: usize,
    /// A profundidade (0: sem mãe).
    pub nivel: usize,
}

impl AreaCena {
    // O retângulo inteiro
    pub fn retangulo(&self) -> Retangulo {
        Retangulo {
            x: self.x,
            y: self.y,
            largura: self.largura,
            altura: self.altura,
        }
    }

    // A faixa do título (as linhas não a cobrem)
    pub fn titulo(&self) -> Retangulo {
        Retangulo {
            x: self.x,
            y: self.y,
            largura: self.largura,
            altura: AREA_TITULO,
        }
    }
}

/// A cena de uma visão.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cena {
    pub nos: Vec<No>,
    pub ligacoes: Vec<Ligacao>,
    pub areas: Vec<AreaCena>,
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

    // A área aberta pela chave
    pub fn area(&self, chave: &str) -> Option<&AreaCena> {
        self.areas.iter().find(|a| a.chave == chave)
    }

    // A área aberta mais funda que contém o ponto (`fora`: uma chave a ignorar, com as filhas)
    pub fn area_em(&self, x: f32, y: f32, fora: Option<&str>) -> Option<&AreaCena> {
        self.areas
            .iter()
            .filter(|a| {
                a.retangulo().contem_dentro(x, y)
                    && fora.is_none_or(|f| a.chave != f && !self.dentro_de(&a.chave, f))
            })
            .max_by_key(|a| a.nivel)
    }

    // A área `chave` está (em algum nível) dentro de `mae`
    pub fn dentro_de(&self, chave: &str, mae: &str) -> bool {
        let mut atual = self.area(chave).and_then(|a| a.mae.clone());
        let mut passos = 0;
        while let Some(m) = atual {
            if m == mae {
                return true;
            }
            passos += 1;
            if passos > self.areas.len() {
                break;
            }
            atual = self.area(&m).and_then(|a| a.mae.clone());
        }
        false
    }

    // As posições atuais (para gravar o layout); a área leva o tamanho no estilo
    pub fn posicoes(&self) -> Posicoes {
        let mut p: Posicoes = self
            .nos
            .iter()
            .map(|n| (n.chave.clone(), (n.x, n.y, String::new())))
            .collect();
        for a in &self.areas {
            p.insert(
                a.chave.clone(),
                (a.x, a.y, format!("{:.0},{:.0}", a.largura, a.altura)),
            );
        }
        p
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
    montar_com(projeto, visao, posicoes, None)
}

// Monta a cena com o filtro "mostrar só a área X" (e as filhas dela)
pub fn montar_com(
    projeto: &ProjetoCompleto,
    visao: Visao,
    posicoes: &Posicoes,
    filtro: Option<&str>,
) -> Result<Cena, String> {
    if let Some(f) = filtro
        && projeto.area(f).is_none()
    {
        return Err(format!("A área \"{f}\" não existe."));
    }
    // Filtrando por uma área, ela aparece aberta (recolhida, o filtro mostraria só um card)
    let aberta;
    let projeto = match filtro {
        Some(f) if projeto.area(f).is_some_and(|a| a.recolhida) => {
            let mut p = projeto.clone();
            if let Some(a) = p.areas.iter_mut().find(|a| a.nome.eq_ignore_ascii_case(f)) {
                a.recolhida = false;
            }
            aberta = p;
            &aberta
        }
        _ => projeto,
    };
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
                        // O primeiro passo de cada linha leva o nome do fluxo
                        if i == 0 {
                            format!("{} — 1 · {}", f.nome, nome)
                        } else {
                            format!("{} · {}", i + 1, nome)
                        },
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
    // Só a área escolhida (e as filhas): as outras tabelas e as ações sem tabela à vista saem
    let permitidas: Option<Vec<String>> = filtro.map(|f| projeto.area_e_filhas(f));
    if let Some(perm) = &permitidas {
        cena.nos.retain(|n| match &n.tipo {
            TipoNo::Tabela(t) => projeto.tabela(t).is_some_and(|t| perm.contains(&t.area)),
            _ => true,
        });
        let presentes: Vec<String> = cena
            .nos
            .iter()
            .filter_map(|n| match &n.tipo {
                TipoNo::Tabela(t) => Some(t.clone()),
                _ => None,
            })
            .collect();
        cena.nos.retain(|n| match n.tipo {
            TipoNo::Acao(id) => projeto
                .acao(id)
                .is_some_and(|a| a.tabelas().iter().any(|t| presentes.contains(t))),
            _ => true,
        });
    }
    // Áreas recolhidas: as tabelas delas viram um card só da área de fora
    let tem_tabelas = visao != Visao::Fluxos;
    let mut escondidas: BTreeMap<String, String> = BTreeMap::new();
    if tem_tabelas {
        for n in &cena.nos {
            if let TipoNo::Tabela(t) = &n.tipo
                && let Some(a) = projeto
                    .tabela(t)
                    .and_then(|t| recolhida_de_fora(projeto, &t.area))
            {
                escondidas.insert(n.chave.clone(), format!("r:{}", a.id));
            }
        }
        cena.nos.retain(|n| !escondidas.contains_key(&n.chave));
        let mut feitas: Vec<String> = Vec::new();
        for r in escondidas.values() {
            if !feitas.contains(r) {
                feitas.push(r.clone());
            }
        }
        for r in feitas {
            if let Some(a) = projeto.areas.iter().find(|a| format!("r:{}", a.id) == r) {
                cena.nos.push(no_area(a, contagem(projeto, &a.nome)));
            }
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
    if tem_tabelas {
        let vazias = filtro.is_none() && matches!(visao, Visao::Tabelas | Visao::Misto);
        montar_areas(&mut cena, projeto, posicoes, permitidas.as_deref(), vazias);
    }
    cena.ligacoes = ligacoes(&cena, projeto, visao, &escondidas);
    rotear(&mut cena);
    Ok(cena)
}

// #region Áreas
// As áreas da tabela, da dela até a de fora (a própria primeiro)
fn cadeia(projeto: &ProjetoCompleto, area: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut atual = area.to_string();
    while !atual.is_empty() && !v.contains(&atual) && v.len() <= projeto.areas.len() {
        v.push(atual.clone());
        atual = projeto
            .area(&atual)
            .map(|a| a.pai.clone())
            .unwrap_or_default();
    }
    v
}

impl AreaCena {
    // "nome · N tabela(s)" (ou "M de N" quando a visão mostra só parte)
    pub fn rotulo(&self) -> String {
        if self.na_visao < self.tabelas {
            format!(
                "{}  ·  {} de {} tabela(s)",
                self.nome, self.na_visao, self.tabelas
            )
        } else {
            format!("{}  ·  {} tabela(s)", self.nome, self.tabelas)
        }
    }
}

// A área recolhida mais de fora na cadeia (a tabela some dentro dela)
fn recolhida_de_fora<'a>(
    projeto: &'a ProjetoCompleto,
    area: &str,
) -> Option<&'a crate::modulos::fluxos::modelo::Area> {
    cadeia(projeto, area)
        .iter()
        .rev()
        .filter_map(|n| projeto.area(n))
        .find(|a| a.recolhida)
}

// Quantas tabelas do projeto estão na área (ou nas filhas)
pub fn contagem(projeto: &ProjetoCompleto, area: &str) -> usize {
    projeto
        .tabelas
        .iter()
        .filter(|t| cadeia(projeto, &t.area).iter().any(|a| a == area))
        .count()
}

// A cor da área: a dela (#RRGGBB) ou a da paleta pelo id
pub fn cor_area(a: &crate::modulos::fluxos::modelo::Area) -> String {
    let valida = a.cor.len() == 7
        && a.cor.starts_with('#')
        && a.cor[1..].chars().all(|c| c.is_ascii_hexdigit());
    if valida {
        a.cor.clone()
    } else {
        PALETA[a.id.unsigned_abs() as usize % PALETA.len()].to_string()
    }
}

// O card de uma área recolhida
fn no_area(a: &crate::modulos::fluxos::modelo::Area, tabelas: usize) -> No {
    let largura = ((a.nome.chars().count() + 14) as f32 * CARACTERE + 36.0).clamp(200.0, 360.0);
    No {
        chave: format!("r:{}", a.id),
        tipo: TipoNo::Area(a.id),
        titulo: a.nome.clone(),
        subtitulo: format!("{tabelas} tabela(s) · área recolhida"),
        linhas: Vec::new(),
        x: 0.0,
        y: 0.0,
        largura,
        altura: TITULO + LINHA + RODAPE,
    }
}

// O tamanho gravado no estilo ("largura,altura")
fn tamanho(estilo: &str) -> Option<(f32, f32)> {
    let (l, a) = estilo.split_once(',')?;
    let l: f32 = l.trim().parse().ok()?;
    let a: f32 = a.trim().parse().ok()?;
    (l.is_finite() && a.is_finite() && l > 0.0 && a > 0.0)
        .then_some((l.max(AREA_MIN.0), a.max(AREA_MIN.1)))
}

// Os retângulos das áreas abertas: o gravado, ou o que abraça os cards (e as filhas) dela
fn montar_areas(
    cena: &mut Cena,
    projeto: &ProjetoCompleto,
    posicoes: &Posicoes,
    permitidas: Option<&[String]>,
    vazias: bool,
) {
    // As abertas: sem recolhida na cadeia e dentro do filtro
    let abertas: Vec<&crate::modulos::fluxos::modelo::Area> = projeto
        .areas
        .iter()
        .filter(|a| recolhida_de_fora(projeto, &a.nome).is_none())
        .filter(|a| permitidas.is_none_or(|p| p.contains(&a.nome)))
        .collect();
    let nivel = |a: &crate::modulos::fluxos::modelo::Area| cadeia(projeto, &a.nome).len() - 1;
    let mut ordem = abertas.clone();
    ordem.sort_by_key(|a| std::cmp::Reverse(nivel(a)));
    let mut feitas: Vec<AreaCena> = Vec::new();
    let mut sem_lugar: Vec<AreaCena> = Vec::new();
    for a in ordem {
        // Os retângulos de dentro: cards da área e áreas filhas já feitas
        let mut dentro: Vec<Retangulo> = cena
            .nos
            .iter()
            .filter(|n| match &n.tipo {
                TipoNo::Tabela(t) => projeto.tabela(t).is_some_and(|t| t.area == a.nome),
                TipoNo::Area(id) => projeto.areas.iter().any(|x| x.id == *id && x.pai == a.nome),
                _ => false,
            })
            .map(No::retangulo)
            .collect();
        dentro.extend(
            feitas
                .iter()
                .filter(|f| {
                    projeto
                        .areas
                        .iter()
                        .any(|x| x.id == f.id && x.pai == a.nome)
                })
                .map(AreaCena::retangulo),
        );
        let chave = format!("r:{}", a.id);
        let mut area = AreaCena {
            chave: chave.clone(),
            id: a.id,
            nome: a.nome.clone(),
            cor: cor_area(a),
            mae: None,
            x: 0.0,
            y: 0.0,
            largura: AREA_MIN.0 + 60.0,
            altura: AREA_MIN.1 + 30.0,
            tabelas: contagem(projeto, &a.nome),
            na_visao: cena
                .nos
                .iter()
                .filter(|n| match &n.tipo {
                    TipoNo::Tabela(t) => projeto
                        .tabela(t)
                        .is_some_and(|t| cadeia(projeto, &t.area).contains(&a.nome)),
                    _ => false,
                })
                .count(),
            nivel: nivel(a),
        };
        let gravada = posicoes
            .get(&chave)
            .filter(|(x, y, _)| x.is_finite() && y.is_finite())
            .and_then(|(x, y, e)| tamanho(e).map(|t| (*x, *y, t)));
        if let Some((x, y, (l, h))) = gravada {
            area.x = x;
            area.y = y;
            area.largura = l;
            area.altura = h;
        } else if !dentro.is_empty() {
            let x0 = dentro.iter().map(|r| r.x).fold(f32::MAX, f32::min);
            let y0 = dentro.iter().map(|r| r.y).fold(f32::MAX, f32::min);
            let x1 = dentro
                .iter()
                .map(|r| r.x + r.largura)
                .fold(f32::MIN, f32::max);
            let y1 = dentro
                .iter()
                .map(|r| r.y + r.altura)
                .fold(f32::MIN, f32::max);
            area.x = x0 - AREA_MARGEM;
            area.y = y0 - AREA_MARGEM - AREA_TITULO;
            area.largura = (x1 - x0 + 2.0 * AREA_MARGEM).max(AREA_MIN.0);
            area.altura = (y1 - y0 + 2.0 * AREA_MARGEM + AREA_TITULO).max(AREA_MIN.1);
        } else if vazias {
            sem_lugar.push(area);
            continue;
        } else {
            continue;
        }
        feitas.push(area);
    }
    // As vazias sem lugar gravado vão numa linha embaixo de tudo
    if !sem_lugar.is_empty() {
        let tudo: Vec<Retangulo> = cena
            .nos
            .iter()
            .map(No::retangulo)
            .chain(feitas.iter().map(AreaCena::retangulo))
            .collect();
        let mut x = tudo.iter().map(|r| r.x).fold(f32::MAX, f32::min);
        if !x.is_finite() || x == f32::MAX {
            x = 0.0;
        }
        let y = tudo
            .iter()
            .map(|r| r.y + r.altura)
            .fold(f32::MIN, f32::max)
            .max(0.0)
            + ESPACO_Y;
        for mut a in sem_lugar {
            a.x = x;
            a.y = y;
            x += a.largura + ESPACO_X / 2.0;
            feitas.push(a);
        }
    }
    // As mães abertas e a ordem de desenho (mães antes)
    let chaves: Vec<(i64, String)> = feitas.iter().map(|a| (a.id, a.chave.clone())).collect();
    for a in &mut feitas {
        let pai = projeto
            .areas
            .iter()
            .find(|x| x.id == a.id)
            .map(|x| x.pai.clone())
            .unwrap_or_default();
        a.mae = projeto
            .area(&pai)
            .and_then(|m| chaves.iter().find(|(id, _)| *id == m.id))
            .map(|(_, c)| c.clone());
    }
    feitas.sort_by_key(|a| (a.nivel, a.id));
    cena.areas = feitas;
}
// #endregion

// As ligações da visão (ainda sem pontos)
fn ligacoes(
    cena: &Cena,
    projeto: &ProjetoCompleto,
    visao: Visao,
    escondidas: &BTreeMap<String, String>,
) -> Vec<Ligacao> {
    // A chave à vista: a do card, ou a da área recolhida que o esconde
    let resolver = |chave: &str| -> Option<String> {
        escondidas
            .get(chave)
            .cloned()
            .or_else(|| cena.no(chave).map(|n| n.chave.clone()))
    };
    let mut v: Vec<Ligacao> = Vec::new();
    // FKs entre as tabelas presentes
    if visao != Visao::Fluxos {
        for t in &projeto.tabelas {
            for c in t.campos.iter().filter(|c| c.e_fk()) {
                let (de, para) = (format!("t:{}", t.nome), format!("t:{}", c.fk_tabela));
                if let (Some(de), Some(para)) = (resolver(&de), resolver(&para)) {
                    let recolhida = de.starts_with("r:") || para.starts_with("r:");
                    // Dentro da mesma área recolhida não aparece; para ela, uma ligação só
                    if recolhida
                        && (de == para
                            || v.iter().any(|l| {
                                l.de == de
                                    && l.para == para
                                    && matches!(l.tipo, TipoLigacao::Fk { .. })
                            }))
                    {
                        continue;
                    }
                    let ref_campo = if c.fk_campo.is_empty() {
                        projeto
                            .tabela(&c.fk_tabela)
                            .and_then(|r| r.campos.iter().find(|x| x.pk))
                            .map(|x| x.nome.clone())
                            .unwrap_or_default()
                    } else {
                        c.fk_campo.clone()
                    };
                    let (campo, ref_campo) = if recolhida {
                        (String::new(), String::new())
                    } else {
                        (c.nome.clone(), ref_campo)
                    };
                    v.push(Ligacao {
                        de,
                        para,
                        tipo: TipoLigacao::Fk { campo, ref_campo },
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
            if let Some(para) = resolver(&format!("t:{t}")) {
                let mut tipos: Vec<Operacao> = Vec::new();
                for o in ops {
                    if !tipos.contains(&o.operacao) {
                        tipos.push(o.operacao);
                    }
                }
                // Para uma área recolhida, as operações das tabelas dela somam numa ligação
                if let Some(l) = v.iter_mut().find(|l| l.de == n.chave && l.para == para) {
                    if let TipoLigacao::Operacao(ja) = &mut l.tipo {
                        for o in tipos {
                            if !ja.contains(&o) {
                                ja.push(o);
                            }
                        }
                    }
                    continue;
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
    // Ações em colunas (muitas ações numa coluna só deixariam o desenho comprido demais)
    let mut x_tabelas = 0.0f32;
    let acoes: Vec<usize> = cena
        .nos
        .iter()
        .enumerate()
        .filter(|(_, n)| matches!(n.tipo, TipoNo::Acao(_)))
        .map(|(i, _)| i)
        .collect();
    if !acoes.is_empty() {
        let colunas = ((acoes.len() as f32 / 3.0).sqrt().ceil() as usize).max(1);
        let por_coluna = acoes.len().div_ceil(colunas);
        let mut x = 0.0f32;
        for bloco in acoes.chunks(por_coluna) {
            let mut y = y_topo;
            let mut largura = 0.0f32;
            for &i in bloco {
                let n = &mut cena.nos[i];
                n.x = x;
                n.y = y;
                y += n.altura + ESPACO_Y * 0.7;
                largura = largura.max(n.largura);
            }
            x += largura + ESPACO_X * 0.8;
        }
        x_tabelas = x - ESPACO_X * 0.8 + ESPACO_X * 1.6;
    }
    // Tabelas (e áreas recolhidas) por grupo de área: cada grupo em camadas pelas FKs, os
    // grupos lado a lado (quebrando a linha), com espaço para a moldura e o título da área
    let grupo_de = |n: &No| -> Option<String> {
        match &n.tipo {
            TipoNo::Tabela(t) => Some(
                projeto
                    .tabela(t)
                    .map(|t| t.area.clone())
                    .unwrap_or_default(),
            ),
            TipoNo::Area(id) => Some(
                projeto
                    .areas
                    .iter()
                    .find(|a| a.id == *id)
                    .map(|a| a.pai.clone())
                    .unwrap_or_default(),
            ),
            _ => None,
        }
    };
    let mut grupos: BTreeMap<(String, usize, String), Vec<usize>> = BTreeMap::new();
    for (i, n) in cena.nos.iter().enumerate() {
        if let Some(g) = grupo_de(n) {
            let cad = cadeia(projeto, &g);
            // Ordem: pela área de fora (as filhas junto da mãe); sem área por último
            let fora = cad.last().cloned().unwrap_or_else(|| "\u{10FFFF}".into());
            grupos.entry((fora, cad.len(), g)).or_default().push(i);
        }
    }
    // A linha de grupos tem a largura que deixa o desenho perto de 16:10: mede cada grupo
    // numa primeira passada (cada grupo já sai perto de quadrado) e soma as áreas
    let mut total = 0.0f32;
    let mut mais_largo = 0.0f32;
    for ((_, nivel, g), idx) in &grupos {
        let n = if g.is_empty() { 0.0 } else { *nivel as f32 };
        let (l, h) = camadas(cena, projeto, idx, 0.0, 0.0);
        let (l, h) = (
            l + 2.0 * AREA_MARGEM * n,
            h + (2.0 * AREA_MARGEM + AREA_TITULO) * n,
        );
        total += (l + ESPACO_X) * (h + ESPACO_Y * 1.5);
        mais_largo = mais_largo.max(l);
    }
    let limite_linha = x_tabelas + ((total * 1.6).sqrt() * 1.1).max(mais_largo).max(1600.0);
    let (mut gx, mut gy, mut altura_linha) = (x_tabelas, y_topo, 0.0f32);
    for ((_, nivel, g), idx) in grupos {
        let moldura = if g.is_empty() {
            0.0
        } else {
            AREA_MARGEM * nivel as f32
        };
        let titulo = if g.is_empty() {
            0.0
        } else {
            (AREA_MARGEM + AREA_TITULO) * nivel as f32
        };
        let (l, h) = camadas(cena, projeto, &idx, gx + moldura, gy + titulo);
        let (l, h) = (l + 2.0 * moldura, h + titulo + moldura);
        if gx > x_tabelas && gx + l > limite_linha {
            // Não coube: desce para a próxima linha e refaz o grupo lá
            gx = x_tabelas;
            gy += altura_linha + ESPACO_Y * 1.5;
            altura_linha = 0.0;
            camadas(cena, projeto, &idx, gx + moldura, gy + titulo);
        }
        gx += l + ESPACO_X;
        altura_linha = altura_linha.max(h);
    }
    // Na visão de um fluxo, os passos ficam centralizados em cima das tabelas
    let _ = visao;
}

// As tabelas de um grupo em camadas pelas FKs (as referenciadas à esquerda), a partir de
// (x0, y0); devolve a largura e a altura ocupadas
fn camadas(
    cena: &mut Cena,
    projeto: &ProjetoCompleto,
    idx: &[usize],
    x0: f32,
    y0: f32,
) -> (f32, f32) {
    let nomes: Vec<String> = idx
        .iter()
        .filter_map(|&i| match &cena.nos[i].tipo {
            TipoNo::Tabela(t) => Some(t.clone()),
            _ => None,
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
    let camada_de = |n: &No| match &n.tipo {
        TipoNo::Tabela(t) => camada.get(t).copied().unwrap_or(0),
        _ => 0,
    };
    let max_camada = idx
        .iter()
        .map(|&i| camada_de(&cena.nos[i]))
        .max()
        .unwrap_or(0);
    // Colunas que deixam o grupo perto de quadrado (no mínimo uma tabela alta por coluna)
    let alturas: f32 = idx.iter().map(|&i| cena.nos[i].altura + ESPACO_Y).sum();
    let largura_media = idx
        .iter()
        .map(|&i| cena.nos[i].largura + ESPACO_X * 0.6)
        .sum::<f32>()
        / idx.len().max(1) as f32;
    let colunas = (1.2 * alturas / largura_media.max(1.0))
        .sqrt()
        .ceil()
        .max(1.0);
    let maior = idx
        .iter()
        .map(|&i| cena.nos[i].altura)
        .fold(0.0f32, f32::max);
    let limite_coluna = (alturas / colunas * 1.15).max(maior + 1.0).min(2400.0);
    let mut x = x0;
    let mut fundo = y0;
    for c in 0..=max_camada {
        let mut y = y0;
        let mut largura = 0.0f32;
        let mut x_col = x;
        for &i in idx {
            if camada_de(&cena.nos[i]) != c {
                continue;
            }
            let n = &mut cena.nos[i];
            if y > y0 && y + n.altura > y0 + limite_coluna {
                x_col += largura + ESPACO_X * 0.6;
                y = y0;
                largura = 0.0;
            }
            n.x = x_col;
            n.y = y;
            y += n.altura + ESPACO_Y;
            fundo = fundo.max(n.y + n.altura);
            largura = largura.max(n.largura);
        }
        if largura > 0.0 {
            x = x_col + largura + ESPACO_X;
        }
    }
    ((x - ESPACO_X - x0).max(0.0), fundo - y0)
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
    rotear_filtro(cena, None);
}

// Roteia só as ligações que tocam estes nós (no arrasto: as outras ficam como estão até soltar)
pub fn rotear_so(cena: &mut Cena, nos: &[String]) {
    rotear_filtro(cena, Some(nos));
}

fn rotear_filtro(cena: &mut Cena, nos: Option<&[String]>) {
    let mut retangulos: Vec<Retangulo> = cena.nos.iter().map(No::retangulo).collect();
    // As faixas de título das áreas também são obstáculo (o título nunca fica coberto), menos
    // as que um card já cobre (senão o card ficaria sem saída)
    let cards = retangulos.clone();
    for a in &cena.areas {
        let t = a.titulo();
        let livre = !cards.iter().any(|c| {
            c.x < t.x + t.largura
                && t.x < c.x + c.largura
                && c.y < t.y + t.altura
                && t.y < c.y + c.altura
        });
        if livre {
            retangulos.push(t);
        }
    }
    // As pontas dos tocos de todas as portas entram na grade de uma vez (o roteador pré-calcula
    // o que está livre e não refaz a grade a cada linha)
    let escolhida = |l: &Ligacao| nos.is_none_or(|n| n.contains(&l.de) || n.contains(&l.para));
    let extras: Vec<(f32, f32)> = cena
        .ligacoes
        .iter()
        .filter(|l| escolhida(l))
        .filter_map(|l| portas(cena, l))
        .flat_map(|(a, b)| {
            [
                crate::modulos::fluxos::roteamento::toco(&a),
                crate::modulos::fluxos::roteamento::toco(&b),
            ]
        })
        .collect();
    let mut roteador = Roteador::novo(&retangulos, &extras);
    let mut ordem: Vec<(usize, f32)> = cena
        .ligacoes
        .iter()
        .enumerate()
        .filter(|(_, l)| escolhida(l))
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
    // No arrasto, as pistas ficam para quando soltar
    if nos.is_some() {
        return;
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

    // Confere que nenhuma rota corta card nem faixa de título de área
    fn sem_cruzar(cena: &Cena, onde: &str) {
        for l in &cena.ligacoes {
            for w in l.pontos.windows(2) {
                for n in &cena.nos {
                    assert!(
                        !n.retangulo().cruza(w[0], w[1]),
                        "{onde}: {} → {} passa por baixo de {}",
                        l.de,
                        l.para,
                        n.chave
                    );
                }
                for a in &cena.areas {
                    let livre = !cena.nos.iter().any(|n| {
                        let (c, t) = (n.retangulo(), a.titulo());
                        c.x < t.x + t.largura
                            && t.x < c.x + c.largura
                            && c.y < t.y + t.altura
                            && t.y < c.y + c.altura
                    });
                    if livre {
                        assert!(
                            !a.titulo().cruza(w[0], w[1]),
                            "{onde}: {} → {} cobre o título da área {}",
                            l.de,
                            l.para,
                            a.nome
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn cada_tabela_fica_dentro_da_area_dela_e_as_linhas_nao_cobrem_titulos() {
        let p = seed::exemplo();
        for v in [Visao::Tabelas, Visao::Misto] {
            let cena = montar(&p, v, &Posicoes::new()).unwrap();
            assert_eq!(cena.areas.len(), 3, "{v:?}");
            for n in &cena.nos {
                let TipoNo::Tabela(t) = &n.tipo else { continue };
                let area = &p.tabela(t).unwrap().area;
                let (cx, cy) = (n.x + n.largura / 2.0, n.y + n.altura / 2.0);
                let dentro = cena
                    .area_em(cx, cy, None)
                    .map(|a| a.nome.clone())
                    .unwrap_or_default();
                assert_eq!(&dentro, area, "{v:?}: {t} deveria estar em {area}");
            }
            sem_cruzar(&cena, &format!("{v:?}"));
            // As áreas não se cobrem no layout automático
            for (i, a) in cena.areas.iter().enumerate() {
                for b in cena.areas.iter().skip(i + 1) {
                    let (ra, rb) = (a.retangulo(), b.retangulo());
                    let cobre = ra.x < rb.x + rb.largura
                        && rb.x < ra.x + ra.largura
                        && ra.y < rb.y + rb.altura
                        && rb.y < ra.y + ra.altura;
                    assert!(!cobre, "{v:?}: {} cobre {}", a.nome, b.nome);
                }
            }
        }
    }

    #[test]
    fn area_recolhida_vira_um_card_e_as_ligacoes_vao_para_ele() {
        let mut p = seed::exemplo();
        p.areas
            .iter_mut()
            .find(|a| a.nome == "Movimentação")
            .unwrap()
            .recolhida = true;
        let id = p.area("Movimentação").unwrap().id;
        let cena = montar(&p, Visao::Misto, &Posicoes::new()).unwrap();
        let chave = format!("r:{id}");
        assert!(cena.no(&chave).is_some_and(|n| n.tipo == TipoNo::Area(id)));
        assert!(cena.no("t:animal").is_none() && cena.no("t:pesagem").is_none());
        assert!(
            cena.ligacoes
                .iter()
                .any(|l| l.para == chave || l.de == chave)
        );
        assert!(
            !cena
                .ligacoes
                .iter()
                .any(|l| l.de == chave && l.para == chave)
        );
        assert!(cena.areas.iter().all(|a| a.nome != "Movimentação"));
        sem_cruzar(&cena, "recolhida");
    }

    #[test]
    fn o_filtro_mostra_so_a_area_escolhida() {
        let p = seed::exemplo();
        let cena = montar_com(&p, Visao::Misto, &Posicoes::new(), Some("Cadastros")).unwrap();
        for n in &cena.nos {
            if let TipoNo::Tabela(t) = &n.tipo {
                assert_eq!(p.tabela(t).unwrap().area, "Cadastros", "{t}");
            }
        }
        assert_eq!(cena.areas.len(), 1);
        assert!(montar_com(&p, Visao::Misto, &Posicoes::new(), Some("Nada")).is_err());
    }

    #[test]
    fn com_areas_em_layouts_aleatorios_nenhuma_linha_passa_por_baixo_de_tabela() {
        let p = seed::exemplo();
        let mut rotas = 0;
        for semente in 0..25u64 {
            // Um gerador simples (determinístico) para espalhar os cards numa grade com folga
            let mut estado = semente
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let mut proximo = move || {
                estado = estado
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                ((estado >> 33) % 1000) as f32 / 1000.0
            };
            let mut posicoes = Posicoes::new();
            let mut celulas: Vec<(i32, i32)> =
                (0..5).flat_map(|i| (0..4).map(move |j| (i, j))).collect();
            for t in &p.tabelas {
                let k = (proximo() * celulas.len() as f32) as usize % celulas.len();
                let (i, j) = celulas.remove(k);
                posicoes.insert(
                    format!("t:{}", t.nome),
                    (
                        i as f32 * 480.0 + proximo() * 60.0,
                        j as f32 * 420.0 + proximo() * 60.0,
                        String::new(),
                    ),
                );
            }
            let cena = montar(&p, Visao::Tabelas, &posicoes).unwrap();
            rotas += cena.ligacoes.iter().filter(|l| l.pontos.len() >= 2).count();
            sem_cruzar(&cena, &format!("semente {semente}"));
        }
        assert!(rotas > 200, "poucas rotas: {rotas}");
    }
}
// #endregion
