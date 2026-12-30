//! Roteamento ortogonal das ligações: cada linha sai da porta (no lado de um card), anda só na
//! horizontal e na vertical, desvia de todos os retângulos (com folga) e evita as linhas já
//! traçadas. Implementação própria: um grafo de visibilidade ortogonal (as retas que passam
//! pelas bordas folgadas dos cards e pelos meios dos corredores) e A* com custo de comprimento,
//! de curva e de trecho já usado por outra linha.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

// #region Tipos
/// Um retângulo (x, y no canto de cima à esquerda).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Retangulo {
    pub x: f32,
    pub y: f32,
    pub largura: f32,
    pub altura: f32,
}

impl Retangulo {
    // Cresce a folga para todos os lados
    pub fn folgado(&self, folga: f32) -> Retangulo {
        Retangulo {
            x: self.x - folga,
            y: self.y - folga,
            largura: self.largura + 2.0 * folga,
            altura: self.altura + 2.0 * folga,
        }
    }

    // O ponto está estritamente dentro
    pub fn contem_dentro(&self, x: f32, y: f32) -> bool {
        x > self.x && x < self.x + self.largura && y > self.y && y < self.y + self.altura
    }

    // O segmento horizontal ou vertical passa pelo interior (encostar na borda não conta)
    pub fn cruza(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
        let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
        let (rx0, rx1, ry0, ry1) = (self.x, self.x + self.largura, self.y, self.y + self.altura);
        if (a.1 - b.1).abs() < f32::EPSILON {
            // Horizontal
            a.1 > ry0 && a.1 < ry1 && x1 > rx0 && x0 < rx1
        } else {
            // Vertical
            a.0 > rx0 && a.0 < rx1 && y1 > ry0 && y0 < ry1
        }
    }
}

/// O lado do card de onde a linha sai.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lado {
    Esquerda,
    Direita,
    Cima,
    Baixo,
}

impl Lado {
    // A direção em que a linha sai
    fn direcao(self) -> (f32, f32) {
        match self {
            Lado::Esquerda => (-1.0, 0.0),
            Lado::Direita => (1.0, 0.0),
            Lado::Cima => (0.0, -1.0),
            Lado::Baixo => (0.0, 1.0),
        }
    }
}

/// Uma ponta: o ponto na borda do card e o lado.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Porta {
    pub ponto: (f32, f32),
    pub lado: Lado,
}

/// Um pedido de rota: as duas pontas e os cards de cada uma (o próprio card não é obstáculo
/// para o toco que sai da porta).
#[derive(Clone, Copy, Debug)]
pub struct Pedido {
    pub de: Porta,
    pub para: Porta,
}

/// O quanto a linha fica longe dos cards.
pub const FOLGA: f32 = 14.0;
/// Penalidades do A* (em pixels equivalentes).
const CURVA: f32 = 40.0;
const SOBREPOSTA: f32 = 300.0;
// #endregion

// #region Grafo
/// O grafo de visibilidade de um conjunto de retângulos (montado uma vez para todas as rotas).
pub struct Roteador {
    obstaculos: Vec<Retangulo>,
    xs: Vec<f32>,
    ys: Vec<f32>,
    /// Os trechos já usados por outras linhas: (vertical?, coordenada fixa em meio pixel) →
    /// intervalos. Uma linha nova paga pelo comprimento que divide com eles.
    uso: HashMap<(bool, i32), Vec<(f32, f32)>>,
}

impl Roteador {
    // Monta a grade com as retas das bordas folgadas e dos meios dos corredores
    pub fn novo(retangulos: &[Retangulo], extras: &[(f32, f32)]) -> Roteador {
        let obstaculos: Vec<Retangulo> = retangulos.iter().map(|r| r.folgado(FOLGA)).collect();
        let mut xs = Vec::new();
        let mut ys = Vec::new();
        for r in &obstaculos {
            xs.extend([r.x, r.x + r.largura]);
            ys.extend([r.y, r.y + r.altura]);
        }
        // A moldura em volta de tudo: sempre há um caminho por fora
        if let Some(m) = moldura(&obstaculos) {
            xs.extend([m.x, m.x + m.largura]);
            ys.extend([m.y, m.y + m.altura]);
        }
        for &(x, y) in extras {
            xs.push(x);
            ys.push(y);
        }
        let ordenar = |v: &mut Vec<f32>| {
            v.retain(|n| n.is_finite());
            v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
            v.dedup_by(|a, b| (*a - *b).abs() < 0.5);
        };
        ordenar(&mut xs);
        ordenar(&mut ys);
        // Os meios e os quartos dos corredores: as linhas correm pelo meio, não rente ao card
        let corredores = |v: &[f32]| {
            let mut novos = Vec::new();
            for w in v.windows(2) {
                let d = w[1] - w[0];
                if d > 2.0 * FOLGA {
                    novos.push(w[0] + d / 2.0);
                }
                if d > 6.0 * FOLGA {
                    novos.push(w[0] + d / 4.0);
                    novos.push(w[0] + 3.0 * d / 4.0);
                }
            }
            novos
        };
        let mx = corredores(&xs);
        let my = corredores(&ys);
        xs.extend(mx);
        ys.extend(my);
        ordenar(&mut xs);
        ordenar(&mut ys);
        Roteador {
            obstaculos,
            xs,
            ys,
            uso: HashMap::new(),
        }
    }

    // O ponto da grade está livre (fora de todo obstáculo)
    fn livre(&self, p: (f32, f32)) -> bool {
        !self.obstaculos.iter().any(|r| r.contem_dentro(p.0, p.1))
    }

    // O trecho entre dois pontos não corta nenhum obstáculo
    fn trecho_livre(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        !self.obstaculos.iter().any(|r| r.cruza(a, b))
    }

    // Traça a rota de um pedido: os pontos, da porta de origem à de destino
    pub fn rotear(&mut self, pedido: &Pedido) -> Option<Vec<(f32, f32)>> {
        let toco = |p: &Porta| {
            let (dx, dy) = p.lado.direcao();
            (p.ponto.0 + dx * FOLGA, p.ponto.1 + dy * FOLGA)
        };
        let a = toco(&pedido.de);
        let b = toco(&pedido.para);
        // A ponta do toco fica na borda folgada: livre, mas pode estar dentro da folga de outro
        if !self.livre(a) || !self.livre(b) {
            return None;
        }
        // Os tocos entram na grade como retas próprias
        let mut xs = self.xs.clone();
        let mut ys = self.ys.clone();
        for p in [a, b] {
            if let Err(i) = xs.binary_search_by(|v| v.partial_cmp(&p.0).unwrap_or(Ordering::Equal))
            {
                xs.insert(i, p.0);
            }
            if let Err(i) = ys.binary_search_by(|v| v.partial_cmp(&p.1).unwrap_or(Ordering::Equal))
            {
                ys.insert(i, p.1);
            }
        }
        let ix = |v: f32, lista: &[f32]| lista.iter().position(|n| (*n - v).abs() < 0.01);
        let (ia, ja) = (ix(a.0, &xs)?, ix(a.1, &ys)?);
        let (ib, jb) = (ix(b.0, &xs)?, ix(b.1, &ys)?);
        let caminho = self.a_estrela(
            &xs,
            &ys,
            (ia, ja),
            (ib, jb),
            pedido.de.lado,
            pedido.para.lado,
        )?;
        // Marca o uso dos trechos (as próximas linhas evitam)
        for w in caminho.windows(2) {
            let (pa, pb) = ((xs[w[0].0], ys[w[0].1]), (xs[w[1].0], ys[w[1].1]));
            let (k, lo, hi) = chave(pa, pb);
            self.uso.entry(k).or_default().push((lo, hi));
        }
        let mut pontos = vec![pedido.de.ponto];
        pontos.extend(caminho.iter().map(|&(i, j)| (xs[i], ys[j])));
        pontos.push(pedido.para.ponto);
        Some(simplificar(pontos))
    }

    // A* na grade: estado = (célula, direção de chegada)
    fn a_estrela(
        &self,
        xs: &[f32],
        ys: &[f32],
        inicio: (usize, usize),
        fim: (usize, usize),
        lado_ini: Lado,
        lado_fim: Lado,
    ) -> Option<Vec<(usize, usize)>> {
        #[derive(PartialEq)]
        struct Item(f32, (usize, usize), u8);
        impl Eq for Item {}
        impl PartialOrd for Item {
            fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
                Some(self.cmp(o))
            }
        }
        impl Ord for Item {
            fn cmp(&self, o: &Self) -> Ordering {
                o.0.partial_cmp(&self.0).unwrap_or(Ordering::Equal)
            }
        }
        let dir_de = |l: Lado| match l {
            Lado::Esquerda => 2u8,
            Lado::Direita => 0,
            Lado::Cima => 3,
            Lado::Baixo => 1,
        };
        // 0 direita, 1 baixo, 2 esquerda, 3 cima
        let passos: [(i64, i64); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
        let h = |c: (usize, usize)| (xs[c.0] - xs[fim.0]).abs() + (ys[c.1] - ys[fim.1]).abs();
        let mut custo: HashMap<((usize, usize), u8), f32> = HashMap::new();
        let mut veio: HashMap<((usize, usize), u8), ((usize, usize), u8)> = HashMap::new();
        let mut fila = BinaryHeap::new();
        let d0 = dir_de(lado_ini);
        custo.insert((inicio, d0), 0.0);
        fila.push(Item(h(inicio), inicio, d0));
        // A chegada deve entrar pelo lado contrário ao da saída da porta de destino
        let chegada = (dir_de(lado_fim) + 2) % 4;
        let limite = xs.len() * ys.len() * 4 + 16;
        let mut abertos = 0;
        while let Some(Item(_, c, d)) = fila.pop() {
            abertos += 1;
            if abertos > limite {
                break;
            }
            let g = custo.get(&(c, d)).copied().unwrap_or(f32::MAX);
            if c == fim {
                let mut caminho = vec![c];
                let mut atual = (c, d);
                while let Some(&ant) = veio.get(&atual) {
                    caminho.push(ant.0);
                    atual = ant;
                }
                caminho.reverse();
                caminho.dedup();
                return Some(caminho);
            }
            for (nd, (dx, dy)) in passos.iter().enumerate() {
                let nd = nd as u8;
                // Não volta pelo mesmo caminho
                if (nd + 2) % 4 == d && c != inicio {
                    continue;
                }
                let ni = c.0 as i64 + dx;
                let nj = c.1 as i64 + dy;
                if ni < 0 || nj < 0 || ni as usize >= xs.len() || nj as usize >= ys.len() {
                    continue;
                }
                let n = (ni as usize, nj as usize);
                let pa = (xs[c.0], ys[c.1]);
                let pb = (xs[n.0], ys[n.1]);
                if !self.livre(pb) || !self.trecho_livre(pa, pb) {
                    continue;
                }
                let mut passo = (pb.0 - pa.0).abs() + (pb.1 - pa.1).abs();
                if nd != d {
                    passo += CURVA;
                }
                if n == fim && nd != chegada {
                    passo += CURVA * 2.0;
                }
                passo += SOBREPOSTA * self.sobreposicao(pa, pb) / 20.0;
                let ng = g + passo;
                if ng < custo.get(&(n, nd)).copied().unwrap_or(f32::MAX) {
                    custo.insert((n, nd), ng);
                    veio.insert((n, nd), (c, d));
                    fila.push(Item(ng + h(n), n, nd));
                }
            }
        }
        None
    }
}

// A chave de um trecho (vertical?, coordenada fixa) e o intervalo que ele cobre
fn chave(a: (f32, f32), b: (f32, f32)) -> ((bool, i32), f32, f32) {
    if (a.0 - b.0).abs() < 0.01 {
        (
            (true, (a.0 * 2.0).round() as i32),
            a.1.min(b.1),
            a.1.max(b.1),
        )
    } else {
        (
            (false, (a.1 * 2.0).round() as i32),
            a.0.min(b.0),
            a.0.max(b.0),
        )
    }
}

impl Roteador {
    // Quanto o trecho divide com as linhas já traçadas (em pixels)
    fn sobreposicao(&self, a: (f32, f32), b: (f32, f32)) -> f32 {
        let (k, lo, hi) = chave(a, b);
        self.uso
            .get(&k)
            .map(|v| {
                v.iter()
                    .map(|&(l, h)| (hi.min(h) - lo.max(l)).max(0.0))
                    .sum()
            })
            .unwrap_or(0.0)
    }
}

// #region Afastamento
/// A distância entre linhas paralelas que dividiam o mesmo trecho.
pub const PISTA: f32 = 6.0;

// Afasta as linhas que ainda correm juntas: cada trecho do meio (os da porta ficam) que divide
// a mesma reta com outro ganha uma pista própria, a `PISTA` px, se continuar sem cortar card
pub fn afastar(rotas: &mut [Vec<(f32, f32)>], cards: &[Retangulo]) {
    let obstaculos: Vec<Retangulo> = cards.to_vec();
    for _ in 0..3 {
        // (rota, índice do trecho) agrupados pela reta
        let mut retas: HashMap<(bool, i32), Vec<(usize, usize, f32, f32)>> = HashMap::new();
        for (r, pts) in rotas.iter().enumerate() {
            for i in 1..pts.len().saturating_sub(2) {
                let (k, lo, hi) = chave(pts[i], pts[i + 1]);
                if hi - lo > 1.0 {
                    retas.entry(k).or_default().push((r, i, lo, hi));
                }
            }
        }
        let mut mudou = false;
        let mut chaves: Vec<(bool, i32)> = retas.keys().copied().collect();
        chaves.sort();
        for k in chaves {
            let trechos = &retas[&k];
            // Os grupos de trechos que se sobrepõem (de rotas diferentes)
            let mut grupo: Vec<(usize, usize)> = Vec::new();
            for (a, &(ra, ia, la, ha)) in trechos.iter().enumerate() {
                let divide = trechos.iter().enumerate().any(|(b, &(rb, _, lb, hb))| {
                    a != b && ra != rb && ha.min(hb) - la.max(lb) > 1.0
                });
                if divide && !grupo.iter().any(|g| g.0 == ra) {
                    grupo.push((ra, ia));
                }
            }
            if grupo.len() < 2 {
                continue;
            }
            let n = grupo.len() as f32;
            for (j, &(r, i)) in grupo.iter().enumerate() {
                let desvio = (j as f32 - (n - 1.0) / 2.0) * PISTA;
                if desvio.abs() < 0.01 {
                    continue;
                }
                for d in [
                    desvio,
                    -desvio,
                    desvio * 2.0,
                    -desvio * 2.0,
                    desvio * 3.0,
                    -desvio * 3.0,
                ] {
                    if mover_trecho(&mut rotas[r], i, k.0, d, &obstaculos) {
                        mudou = true;
                        break;
                    }
                }
            }
        }
        if !mudou {
            break;
        }
    }
}

// Move o trecho `i` (e as pontas dos vizinhos) `d` px na perpendicular, se nada cortar card
fn mover_trecho(
    pts: &mut [(f32, f32)],
    i: usize,
    vertical: bool,
    d: f32,
    obstaculos: &[Retangulo],
) -> bool {
    let mut novo = pts.to_vec();
    for p in [i, i + 1] {
        if vertical {
            novo[p].0 += d;
        } else {
            novo[p].1 += d;
        }
    }
    let ini = i.saturating_sub(1);
    let fim = (i + 2).min(novo.len() - 1);
    let livre = (ini..fim).all(|s| !obstaculos.iter().any(|o| o.cruza(novo[s], novo[s + 1])));
    if livre {
        pts.copy_from_slice(&novo);
    }
    livre
}
// #endregion

// A moldura em volta de todos os obstáculos (com mais folga)
fn moldura(obstaculos: &[Retangulo]) -> Option<Retangulo> {
    let x0 = obstaculos.iter().map(|r| r.x).reduce(f32::min)?;
    let y0 = obstaculos.iter().map(|r| r.y).reduce(f32::min)?;
    let x1 = obstaculos
        .iter()
        .map(|r| r.x + r.largura)
        .reduce(f32::max)?;
    let y1 = obstaculos.iter().map(|r| r.y + r.altura).reduce(f32::max)?;
    let f = FOLGA * 2.0;
    Some(Retangulo {
        x: x0 - f,
        y: y0 - f,
        largura: x1 - x0 + 2.0 * f,
        altura: y1 - y0 + 2.0 * f,
    })
}

// Tira os pontos do meio de trechos retos (só ficam as curvas)
pub fn simplificar(pontos: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
    let mut v: Vec<(f32, f32)> = Vec::with_capacity(pontos.len());
    for p in pontos {
        if v.last()
            .is_some_and(|u| (u.0 - p.0).abs() < 0.01 && (u.1 - p.1).abs() < 0.01)
        {
            continue;
        }
        if v.len() >= 2 {
            let a = v[v.len() - 2];
            let b = v[v.len() - 1];
            let reto = ((a.0 - b.0).abs() < 0.01 && (b.0 - p.0).abs() < 0.01)
                || ((a.1 - b.1).abs() < 0.01 && (b.1 - p.1).abs() < 0.01);
            if reto {
                v.pop();
            }
        }
        v.push(p);
    }
    v
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use rand::{Rng, SeedableRng};

    // Os cards de um layout aleatório, sem sobreposição (com um espaço mínimo entre eles)
    fn layout_aleatorio(rng: &mut rand::rngs::StdRng, quantos: usize) -> Vec<Retangulo> {
        let mut v: Vec<Retangulo> = Vec::new();
        let mut tentativas = 0;
        while v.len() < quantos && tentativas < 5000 {
            tentativas += 1;
            let r = Retangulo {
                x: rng.random_range(0.0..2400.0f32).round(),
                y: rng.random_range(0.0..1600.0f32).round(),
                largura: rng.random_range(120.0..300.0f32).round(),
                altura: rng.random_range(60.0..260.0f32).round(),
            };
            if v.iter()
                .all(|o| !o.folgado(2.0 * FOLGA + 4.0).cruza_ret(&r))
            {
                v.push(r);
            }
        }
        v
    }

    impl Retangulo {
        fn cruza_ret(&self, o: &Retangulo) -> bool {
            self.x < o.x + o.largura
                && o.x < self.x + self.largura
                && self.y < o.y + o.altura
                && o.y < self.y + self.altura
        }
    }

    // Uma porta num lado aleatório do card
    fn porta(rng: &mut rand::rngs::StdRng, r: &Retangulo) -> Porta {
        let lado = [Lado::Esquerda, Lado::Direita, Lado::Cima, Lado::Baixo][rng.random_range(0..4)];
        let t = rng.random_range(0.2..0.8f32);
        let ponto = match lado {
            Lado::Esquerda => (r.x, r.y + r.altura * t),
            Lado::Direita => (r.x + r.largura, r.y + r.altura * t),
            Lado::Cima => (r.x + r.largura * t, r.y),
            Lado::Baixo => (r.x + r.largura * t, r.y + r.altura),
        };
        Porta { ponto, lado }
    }

    // Confere uma rota: ortogonal e sem passar por dentro de nenhum card
    fn conferir(rota: &[(f32, f32)], cards: &[Retangulo]) {
        assert!(rota.len() >= 2);
        for w in rota.windows(2) {
            let (a, b) = (w[0], w[1]);
            assert!(
                (a.0 - b.0).abs() < 0.01 || (a.1 - b.1).abs() < 0.01,
                "trecho diagonal {a:?} → {b:?}"
            );
            for c in cards {
                assert!(
                    !c.cruza(a, b),
                    "o trecho {a:?} → {b:?} passa por baixo do card {c:?}"
                );
            }
        }
    }

    #[test]
    fn nenhuma_linha_passa_por_baixo_de_um_card_em_layouts_aleatorios() {
        let mut rotas = 0;
        for semente in 0..60u64 {
            let mut rng = rand::rngs::StdRng::seed_from_u64(semente);
            let quantos = rng.random_range(3..22);
            let cards = layout_aleatorio(&mut rng, quantos);
            let mut roteador = Roteador::novo(&cards, &[]);
            for _ in 0..(cards.len() * 2) {
                let i = rng.random_range(0..cards.len());
                let j = rng.random_range(0..cards.len());
                let pedido = Pedido {
                    de: porta(&mut rng, &cards[i]),
                    para: porta(&mut rng, &cards[j]),
                };
                if let Some(rota) = roteador.rotear(&pedido) {
                    conferir(&rota, &cards);
                    rotas += 1;
                }
            }
        }
        assert!(rotas > 500, "poucas rotas traçadas: {rotas}");
    }

    #[test]
    fn com_cards_bem_espacados_toda_rota_existe() {
        for semente in 100..140u64 {
            let mut rng = rand::rngs::StdRng::seed_from_u64(semente);
            let cards = layout_aleatorio(&mut rng, 12);
            let mut roteador = Roteador::novo(&cards, &[]);
            for i in 0..cards.len() {
                let j = (i + 1) % cards.len();
                let pedido = Pedido {
                    de: porta(&mut rng, &cards[i]),
                    para: porta(&mut rng, &cards[j]),
                };
                let rota = roteador
                    .rotear(&pedido)
                    .unwrap_or_else(|| panic!("sem rota na semente {semente}: {i} → {j}"));
                conferir(&rota, &cards);
            }
        }
    }

    #[test]
    fn linhas_paralelas_nao_dividem_o_mesmo_trecho_quando_ha_espaco() {
        let cards = [
            Retangulo {
                x: 0.0,
                y: 0.0,
                largura: 200.0,
                altura: 300.0,
            },
            Retangulo {
                x: 600.0,
                y: 0.0,
                largura: 200.0,
                altura: 300.0,
            },
        ];
        let mut r = Roteador::novo(&cards, &[]);
        let a = r
            .rotear(&Pedido {
                de: Porta {
                    ponto: (200.0, 100.0),
                    lado: Lado::Direita,
                },
                para: Porta {
                    ponto: (600.0, 200.0),
                    lado: Lado::Esquerda,
                },
            })
            .unwrap();
        let b = r
            .rotear(&Pedido {
                de: Porta {
                    ponto: (200.0, 120.0),
                    lado: Lado::Direita,
                },
                para: Porta {
                    ponto: (600.0, 220.0),
                    lado: Lado::Esquerda,
                },
            })
            .unwrap();
        let verticais = |v: &[(f32, f32)]| {
            v.windows(2)
                .filter(|w| (w[0].0 - w[1].0).abs() < 0.01)
                .map(|w| w[0].0)
                .collect::<Vec<_>>()
        };
        let (va, vb) = (verticais(&a), verticais(&b));
        assert!(
            va.iter().all(|x| !vb.contains(x)),
            "as duas verticais no mesmo x: {va:?} {vb:?}"
        );
    }

    #[test]
    fn simplificar_tira_pontos_colineares() {
        let v = simplificar(vec![
            (0.0, 0.0),
            (5.0, 0.0),
            (10.0, 0.0),
            (10.0, 5.0),
            (10.0, 5.0),
            (10.0, 9.0),
        ]);
        assert_eq!(v, vec![(0.0, 0.0), (10.0, 0.0), (10.0, 9.0)]);
    }
}
// #endregion
