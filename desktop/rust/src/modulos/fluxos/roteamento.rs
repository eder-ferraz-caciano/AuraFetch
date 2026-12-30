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
    /// Pré-calculado para a grade fixa: ponto livre (i*ny+j), trecho livre para a direita e
    /// para baixo a partir do ponto (o A* não percorre os obstáculos a cada passo)
    ponto_livre: Vec<bool>,
    direita_livre: Vec<bool>,
    baixo_livre: Vec<bool>,
    /// Quantas linhas já usam o trecho da grade para a direita / para baixo do ponto
    uso_direita: Vec<u16>,
    uso_baixo: Vec<u16>,
}

// A ponta do toco que sai da porta (onde a linha entra na grade)
pub fn toco(p: &Porta) -> (f32, f32) {
    let (dx, dy) = p.lado.direcao();
    (p.ponto.0 + dx * FOLGA, p.ponto.1 + dy * FOLGA)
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
        let mut r = Roteador {
            obstaculos,
            xs,
            ys,
            uso: HashMap::new(),
            ponto_livre: Vec::new(),
            direita_livre: Vec::new(),
            baixo_livre: Vec::new(),
            uso_direita: Vec::new(),
            uso_baixo: Vec::new(),
        };
        r.preparar();
        r
    }

    // Marca, uma vez, os pontos e os trechos livres da grade (cada obstáculo só toca as
    // células da caixa dele)
    fn preparar(&mut self) {
        let (nx, ny) = (self.xs.len(), self.ys.len());
        self.ponto_livre = vec![true; nx * ny];
        self.direita_livre = vec![true; nx * ny];
        self.baixo_livre = vec![true; nx * ny];
        self.uso_direita = vec![0; nx * ny];
        self.uso_baixo = vec![0; nx * ny];
        let faixa = |v: &[f32], lo: f32, hi: f32| {
            let a = v.partition_point(|n| *n < lo - 1.0).saturating_sub(1);
            let b = v.partition_point(|n| *n <= hi + 1.0).min(v.len());
            (a, b)
        };
        for o in &self.obstaculos {
            let (i0, i1) = faixa(&self.xs, o.x, o.x + o.largura);
            let (j0, j1) = faixa(&self.ys, o.y, o.y + o.altura);
            for i in i0..i1 {
                for j in j0..j1 {
                    let k = i * ny + j;
                    let p = (self.xs[i], self.ys[j]);
                    if o.contem_dentro(p.0, p.1) {
                        self.ponto_livre[k] = false;
                    }
                    if i + 1 < nx && o.cruza(p, (self.xs[i + 1], p.1)) {
                        self.direita_livre[k] = false;
                    }
                    if j + 1 < ny && o.cruza(p, (p.0, self.ys[j + 1])) {
                        self.baixo_livre[k] = false;
                    }
                }
            }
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
        let achar = |v: f32, lista: &[f32]| {
            lista
                .binary_search_by(|n| n.partial_cmp(&v).unwrap_or(Ordering::Equal))
                .ok()
                .or_else(|| lista.iter().position(|n| (*n - v).abs() < 0.01))
        };
        // Com os tocos já na grade (vieram nos extras), usa o que foi pré-calculado; senão,
        // entram como retas próprias e o A* confere os obstáculos a cada passo
        let fixa = [a, b]
            .iter()
            .all(|p| achar(p.0, &self.xs).is_some() && achar(p.1, &self.ys).is_some());
        let (xs, ys) = if fixa {
            (self.xs.clone(), self.ys.clone())
        } else {
            let mut xs = self.xs.clone();
            let mut ys = self.ys.clone();
            for p in [a, b] {
                if let Err(i) =
                    xs.binary_search_by(|v| v.partial_cmp(&p.0).unwrap_or(Ordering::Equal))
                {
                    xs.insert(i, p.0);
                }
                if let Err(i) =
                    ys.binary_search_by(|v| v.partial_cmp(&p.1).unwrap_or(Ordering::Equal))
                {
                    ys.insert(i, p.1);
                }
            }
            (xs, ys)
        };
        let (ia, ja) = (achar(a.0, &xs)?, achar(a.1, &ys)?);
        let (ib, jb) = (achar(b.0, &xs)?, achar(b.1, &ys)?);
        let caminho = self.a_estrela(
            &xs,
            &ys,
            (ia, ja),
            (ib, jb),
            pedido.de.lado,
            pedido.para.lado,
            fixa,
        )?;
        // Marca o uso dos trechos (as próximas linhas evitam)
        if fixa {
            let ny = ys.len();
            for w in caminho.windows(2) {
                let (c, n) = (w[0], w[1]);
                let menor = (c.0.min(n.0), c.1.min(n.1));
                let k = menor.0 * ny + menor.1;
                if c.1 == n.1 && c.0.abs_diff(n.0) == 1 {
                    self.uso_direita[k] = self.uso_direita[k].saturating_add(1);
                } else if c.0 == n.0 && c.1.abs_diff(n.1) == 1 {
                    self.uso_baixo[k] = self.uso_baixo[k].saturating_add(1);
                }
            }
        }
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
        fixa: bool,
    ) -> Option<Vec<(usize, usize)>> {
        #[derive(PartialEq)]
        struct Item(f32, (usize, usize), u8, f32);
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
        let ny = ys.len();
        let estado = |c: (usize, usize), d: u8| (c.0 * ny + c.1) * 4 + d as usize;
        let total = xs.len() * ny * 4;
        let mut custo: Vec<f32> = vec![f32::MAX; total];
        let mut veio: Vec<u32> = vec![u32::MAX; total];
        let mut fila = BinaryHeap::new();
        let d0 = dir_de(lado_ini);
        custo[estado(inicio, d0)] = 0.0;
        fila.push(Item(h(inicio), inicio, d0, 0.0));
        // A chegada deve entrar pelo lado contrário ao da saída da porta de destino
        let chegada = (dir_de(lado_fim) + 2) % 4;
        let limite = xs.len() * ys.len() * 4 + 16;
        let mut abertos = 0;
        while let Some(Item(_, c, d, g_fila)) = fila.pop() {
            abertos += 1;
            if abertos > limite {
                break;
            }
            let g = custo[estado(c, d)];
            // Entrada velha (o estado já foi alcançado mais barato): não expande de novo
            if g_fila > g {
                continue;
            }
            if c == fim {
                let mut caminho = vec![c];
                let mut atual = estado(c, d);
                while veio[atual] != u32::MAX {
                    atual = veio[atual] as usize;
                    let celula = atual / 4;
                    caminho.push((celula / ny, celula % ny));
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
                let livre = if fixa {
                    let (k, kn) = (c.0 * ny + c.1, n.0 * ny + n.1);
                    self.ponto_livre[kn]
                        && match nd {
                            0 => self.direita_livre[k],
                            1 => self.baixo_livre[k],
                            2 => self.direita_livre[kn],
                            _ => self.baixo_livre[kn],
                        }
                } else {
                    self.livre(pb) && self.trecho_livre(pa, pb)
                };
                if !livre {
                    continue;
                }
                let mut passo = (pb.0 - pa.0).abs() + (pb.1 - pa.1).abs();
                if nd != d {
                    passo += CURVA;
                }
                if n == fim && nd != chegada {
                    passo += CURVA * 2.0;
                }
                let dividido = if fixa {
                    let (k, kn) = (c.0 * ny + c.1, n.0 * ny + n.1);
                    let usos = match nd {
                        0 => self.uso_direita[k],
                        1 => self.uso_baixo[k],
                        2 => self.uso_direita[kn],
                        _ => self.uso_baixo[kn],
                    };
                    usos as f32 * ((pb.0 - pa.0).abs() + (pb.1 - pa.1).abs())
                } else {
                    self.sobreposicao(pa, pb)
                };
                passo += SOBREPOSTA * dividido / 20.0;
                let ng = g + passo;
                if ng < custo[estado(n, nd)] {
                    custo[estado(n, nd)] = ng;
                    veio[estado(n, nd)] = estado(c, d) as u32;
                    fila.push(Item(ng + h(n), n, nd, ng));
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
