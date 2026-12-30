//! O componente do Fluxos na tela: cards de tabela, de ação e de passo, as ligações roteadas
//! (cor por relação), zoom na roda, arrastar fundo e cards, hover num campo FK destaca a
//! ligação e as tabelas ligadas (o resto esmaece), e as marcas do passo a passo e da
//! comparação de propostas (novo verde, sai riscado vermelho, alterado amarelo).

use std::collections::HashMap;
use std::time::Instant;

use aylis::core::properties;
use aylis::prelude::*;

use crate::modulos::fluxos::comparar::Estado;
use crate::modulos::fluxos::modelo::Operacao;
use crate::modulos::fluxos::roteamento::Retangulo;
use crate::modulos::fluxos::visoes::{
    self, AREA_TITULO, Cena, LINHA, No, TITULO, TipoLigacao, TipoNo,
};

// #region Tipos
/// O que o arrasto em andamento move.
#[derive(Clone, Debug, Default)]
enum Arrasto {
    #[default]
    Nenhum,
    Card {
        chave: String,
        origem: (f32, f32),
        aperto: (f32, f32),
        moveu: bool,
    },
    Vista {
        aperto: (f32, f32),
        desloc: (f32, f32),
    },
    /// A área pelo título: leva junto os cards e as áreas de dentro.
    Area {
        chave: String,
        origem: (f32, f32),
        aperto: (f32, f32),
        cards: Vec<(String, (f32, f32))>,
        filhas: Vec<(String, (f32, f32))>,
        moveu: bool,
    },
    /// O canto de baixo à direita da área: muda o tamanho.
    Tamanho {
        chave: String,
        origem: (f32, f32),
        aperto: (f32, f32),
        moveu: bool,
    },
}

/// A parte da área sob o ponteiro.
#[derive(Clone, Copy, Debug, PartialEq)]
enum ParteArea {
    Titulo,
    Alternar,
    Canto,
}

/// O que o passo atual destaca: tabela → (campo → operações); campo "" vale a linha toda.
pub type Destaque = HashMap<String, HashMap<String, Vec<Operacao>>>;

/// As marcas da comparação: tabela → (estado da tabela, campo → estado).
pub type Marcas = HashMap<String, (Estado, HashMap<String, Estado>)>;

/// O diagrama do Fluxos.
pub struct CanvasFluxos {
    pub base: ControlBase,
    cena: Cena,
    zoom: f32,
    desloc: (f32, f32),
    /// A vista está enquadrada e ninguém mexeu nela desde então (redimensionar reenquadra)
    pub enquadrado: bool,
    /// A última área solta foi para outro lugar (o de soltar cobria algo)
    pub ajustou: bool,
    /// De quem era cada card no fim da última mudança (crescer não "engole" cards alheios)
    donos_antes: std::collections::HashMap<String, Option<String>>,
    selecionado: Option<String>,
    /// O campo sob o ponteiro: (chave do nó, campo).
    hover: Option<(String, String)>,
    busca: String,
    destaque: Destaque,
    /// O nó do passo atual (ganha o contorno pulsante).
    no_passo: Option<String>,
    /// Quando o passo começou (a animação dura ~0,6 s).
    inicio_passo: Option<Instant>,
    marcas: Marcas,
    /// As áreas que a proposta cria (pelo nome): contorno verde.
    marcas_areas: Vec<String>,
    /// Um rótulo no canto (Como está / Como vai ficar).
    pub rotulo: String,
    arrasto: Arrasto,
}

impl Default for CanvasFluxos {
    fn default() -> Self {
        let mut base = ControlBase::new(600.0, 400.0);
        base.set_can_focus(true)
            .set_captures_wheel(true)
            .set_clip_children(true);
        Self {
            base,
            cena: Cena::default(),
            zoom: 1.0,
            desloc: (40.0, 40.0),
            enquadrado: false,
            ajustou: false,
            donos_antes: Default::default(),
            selecionado: None,
            hover: None,
            busca: String::new(),
            destaque: Destaque::new(),
            no_passo: None,
            inicio_passo: None,
            marcas: Marcas::new(),
            marcas_areas: Vec::new(),
            rotulo: String::new(),
            arrasto: Arrasto::Nenhum,
        }
    }
}
// #endregion

// #region API para a tela
impl CanvasFluxos {
    const ZOOM_MIN: f32 = 0.1;
    const ZOOM_MAX: f32 = 3.0;
    /// A duração da animação do passo.
    pub const ANIMACAO: f32 = 0.6;

    // A cena mostrada
    pub fn cena(&self) -> &Cena {
        &self.cena
    }

    // Troca a cena (mantém zoom e seleção se o nó ainda existe)
    pub fn definir(&mut self, cena: Cena) {
        self.cena = cena;
        self.donos_antes = self.donos();
        if self
            .selecionado
            .as_ref()
            .is_some_and(|s| self.cena.no(s).is_none())
        {
            self.selecionado = None;
        }
        self.hover = None;
    }

    // O nó selecionado
    pub fn selecionado(&self) -> Option<&str> {
        self.selecionado.as_deref()
    }

    // Seleciona um nó (e centraliza nele, se pedido)
    pub fn selecionar(&mut self, chave: Option<String>, centralizar: bool) {
        self.selecionado = chave;
        if centralizar && let Some(n) = self.selecionado.as_ref().and_then(|s| self.cena.no(s)) {
            self.centralizar_em(n.x + n.largura / 2.0, n.y + n.altura / 2.0);
        }
    }

    // Põe o ponto do diagrama no meio da vista
    fn centralizar_em(&mut self, x: f32, y: f32) {
        if self.zoom < 0.6 {
            self.zoom = 0.85;
            self.enquadrado = false;
        }
        let b = self.base.bounds();
        self.desloc = (
            b.width / 2.0 - x * self.zoom,
            b.height / 2.0 - y * self.zoom,
        );
    }

    // O texto da busca
    pub fn buscar(&mut self, texto: &str) {
        self.busca = texto.trim().to_lowercase();
    }

    // Os nós que casam com a busca
    pub fn encontrados(&self) -> Vec<String> {
        if self.busca.is_empty() {
            return Vec::new();
        }
        // Ordem: nome igual, tabela cujo nome contém, card com campo que contém, o resto
        let mut v: Vec<(u8, String)> = self
            .cena
            .nos
            .iter()
            .filter_map(|n| {
                let titulo = n.titulo.to_lowercase();
                let tabela = matches!(n.tipo, TipoNo::Tabela(_));
                let peso = if titulo == self.busca {
                    0
                } else if tabela && titulo.contains(&self.busca) {
                    1
                } else if titulo.contains(&self.busca) {
                    2
                } else if n
                    .linhas
                    .iter()
                    .any(|l| l.texto.to_lowercase().contains(&self.busca))
                {
                    if tabela { 3 } else { 4 }
                } else {
                    return None;
                };
                Some((peso, n.chave.clone()))
            })
            .collect();
        v.sort_by_key(|(p, _)| *p);
        v.into_iter().map(|(_, c)| c).collect()
    }

    // O destaque de um passo (vazio: nenhum) e o nó do passo; reinicia a animação
    pub fn destacar(&mut self, destaque: Destaque, no: Option<String>) {
        // A vista vai até a tabela do passo (ou o card do passo), se ela estiver fora
        let alvo = if destaque.len() == 1 {
            destaque.keys().next().map(|t| format!("t:{t}"))
        } else {
            no.clone()
        };
        let centro = alvo
            .as_ref()
            .and_then(|c| self.cena.no(c))
            .or_else(|| no.as_ref().and_then(|c| self.cena.no(c)))
            .map(|n| (n.x + n.largura / 2.0, n.y + n.altura / 2.0));
        self.destaque = destaque;
        self.no_passo = no;
        self.inicio_passo = Some(Instant::now());
        // As tabelas do passo cabem na vista com zoom de leitura (até 90%): a vista se ajusta
        let rects: Vec<Retangulo> = self
            .destaque
            .keys()
            .filter_map(|t| self.cena.no(&format!("t:{t}")).map(|n| n.retangulo()))
            .collect();
        let b = self.base.bounds();
        if !rects.is_empty() && b.width > 10.0 && b.height > 10.0 {
            let x0 = rects.iter().map(|r| r.x).fold(f32::MAX, f32::min);
            let y0 = rects.iter().map(|r| r.y).fold(f32::MAX, f32::min);
            let x1 = rects
                .iter()
                .map(|r| r.x + r.largura)
                .fold(f32::MIN, f32::max);
            let y1 = rects
                .iter()
                .map(|r| r.y + r.altura)
                .fold(f32::MIN, f32::max);
            let (w, h) = (x1 - x0 + 80.0, y1 - y0 + 80.0);
            let zoom = (b.width / w).min(b.height / h).clamp(Self::ZOOM_MIN, 0.9);
            self.zoom = zoom;
            self.enquadrado = false;
            self.desloc = (
                b.width / 2.0 - (x0 + x1) / 2.0 * zoom,
                b.height / 2.0 - (y0 + y1) / 2.0 * zoom,
            );
            return;
        }
        // O passo fora da vista: a vista vai até ele
        if let Some((x, y)) = centro {
            let b = self.base.bounds();
            let (sx, sy) = (x * self.zoom + self.desloc.0, y * self.zoom + self.desloc.1);
            if sx < 0.0 || sy < 0.0 || sx > b.width || sy > b.height {
                // Só leva a vista até o passo, sem mudar o zoom
                self.desloc = (
                    b.width / 2.0 - x * self.zoom,
                    b.height / 2.0 - y * self.zoom,
                );
                self.enquadrado = false;
            }
        }
    }

    // A animação do passo ainda está correndo
    pub fn animando(&self) -> bool {
        self.inicio_passo
            .is_some_and(|t| t.elapsed().as_secs_f32() < Self::ANIMACAO)
    }

    // As áreas novas da comparação
    pub fn marcar_areas(&mut self, nomes: Vec<String>) {
        self.marcas_areas = nomes;
    }

    // A área aberta mais funda onde está o meio do card (a que ele pertence ao ser solto)
    pub fn area_do_no(&self, chave: &str) -> Option<String> {
        let n = self.cena.no(chave)?;
        let fora = chave.starts_with("r:").then_some(chave);
        self.cena
            .area_em(n.x + n.largura / 2.0, n.y + n.altura / 2.0, fora)
            .map(|a| a.chave.clone())
    }

    // A área mais funda que contém a área `chave` inteira (a mãe dela ao ser solta); só
    // encostar ou cobrir em parte não aninha
    pub fn mae_da_area(&self, chave: &str) -> Option<String> {
        let a = self.cena.area(chave)?;
        let r = a.retangulo();
        self.cena
            .areas
            .iter()
            .filter(|m| {
                let q = m.retangulo();
                m.chave != chave
                    && !self.cena.dentro_de(&m.chave, chave)
                    && r.x >= q.x
                    && r.y >= q.y + AREA_TITULO
                    && r.x + r.largura <= q.x + q.largura
                    && r.y + r.altura <= q.y + q.altura
            })
            .max_by_key(|m| m.nivel)
            .map(|m| m.chave.clone())
    }

    // Depois de soltar uma área: se ela cobre em parte outra área (que não é mãe, filha nem a
    // que passa a contê-la) ou um card de fora, vai com o conteúdo para o lugar livre mais perto
    // (`cards` e `filhas`: o conteúdo de antes de mover, com a posição de origem)
    pub fn acomodar_area(
        &mut self,
        chave: &str,
        cards: &[(String, (f32, f32))],
        filhas: &[(String, (f32, f32))],
    ) {
        let Some(a) = self.cena.area(chave).cloned() else {
            return;
        };
        let mae = self.mae_da_area(chave);
        // As posições de agora (o deslocamento parte delas)
        let cards: Vec<(String, (f32, f32))> = cards
            .iter()
            .filter_map(|(c, _)| self.cena.no(c).map(|n| (c.clone(), (n.x, n.y))))
            .collect();
        let filhas: Vec<(String, (f32, f32))> = filhas
            .iter()
            .filter_map(|(c, _)| self.cena.area(c).map(|f| (c.clone(), (f.x, f.y))))
            .collect();
        let mut ancestrais: Vec<String> = Vec::new();
        let mut atual = a.mae.clone();
        while let Some(m) = atual {
            if ancestrais.contains(&m) {
                break;
            }
            atual = self.cena.area(&m).and_then(|x| x.mae.clone());
            ancestrais.push(m);
        }
        const VAO: f32 = 2.0 * crate::modulos::fluxos::roteamento::FOLGA + 12.0;
        let areas_fora: Vec<Retangulo> = self
            .cena
            .areas
            .iter()
            .filter(|o| {
                o.chave != chave
                    && Some(&o.chave) != mae.as_ref()
                    && !ancestrais.contains(&o.chave)
                    && !filhas.iter().any(|(f, _)| f == &o.chave)
            })
            .map(|o| o.retangulo().folgado(VAO))
            .collect();
        let cards_fora: Vec<Retangulo> = self
            .cena
            .nos
            .iter()
            .filter(|n| !cards.iter().any(|(c, _)| c == &n.chave))
            .map(|n| n.retangulo().folgado(VAO))
            .collect();
        let cruza = |o: &Retangulo, x: f32, y: f32| {
            x < o.x + o.largura && o.x < x + a.largura && y < o.y + o.altura && o.y < y + a.altura
        };
        // Uma área que contém a nossa inteira (vira a mãe) não é obstáculo; card de fora nunca
        // pode ficar embaixo; área de fora coberta em parte ou "engolida" também não
        let livre = |x: f32, y: f32| {
            !cards_fora.iter().any(|o| cruza(o, x, y))
                && !areas_fora.iter().any(|o| {
                    let contem = o.x <= x
                        && o.y <= y
                        && x + a.largura <= o.x + o.largura
                        && y + a.altura <= o.y + o.altura;
                    !contem && cruza(o, x, y)
                })
        };
        if livre(a.x, a.y) {
            return;
        }
        // Solta dentro da mãe, mas em cima de algo: vai para o fundo dela (a mãe cresce), em vez
        // de ser empurrada para fora
        if let Some(m) = mae {
            self.colocar_dentro(chave, &m, &cards, &filhas);
            return;
        }
        for anel in 1..400 {
            let d = anel as f32 * 16.0;
            let mut candidatos = Vec::new();
            for k in 0..=anel * 2 {
                let t = -d + k as f32 * 16.0;
                candidatos.extend([
                    (a.x + t, a.y - d),
                    (a.x + t, a.y + d),
                    (a.x - d, a.y + t),
                    (a.x + d, a.y + t),
                ]);
            }
            // Perto primeiro, preferindo descer e ir para a direita (subir e ir para a esquerda
            // empurram o desenho para longe do resto)
            let custo = |p: &(f32, f32)| {
                (p.0 - a.x).hypot(p.1 - a.y)
                    + 3.0 * (a.x - p.0).max(0.0)
                    + 3.0 * (a.y - p.1).max(0.0)
            };
            candidatos.sort_by(|p, q| {
                custo(p)
                    .partial_cmp(&custo(q))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            // Nunca sobe: a área que cresceu (ou a mãe dela) desce ou vai para o lado, e o
            // topo fica onde o usuário pôs
            if let Some(c) = candidatos
                .into_iter()
                .find(|c| c.1 >= a.y && livre(c.0, c.1))
            {
                self.ajustou = true;
                self.deslocar_area(chave, (a.x, a.y), &cards, &filhas, c.0 - a.x, c.1 - a.y);
                return;
            }
        }
    }

    // Põe a área (com o conteúdo) dentro da `mae`, embaixo do que já está nela, crescendo a mãe
    pub fn por_dentro(&mut self, chave: &str, mae: &str) -> bool {
        if self.mae_da_area(chave).as_deref() == Some(mae) {
            return false;
        }
        let (cards, filhas) = self.conteudo_da_area(chave);
        self.colocar_dentro(chave, mae, &cards, &filhas)
    }

    // A área volta ao tamanho do conteúdo (cards e filhas, com a margem e o título); vazia,
    // fica no tamanho mínimo; o canto de cima fica onde está
    pub fn encolher_area(&mut self, chave: &str) -> bool {
        let Some(a) = self.cena.area(chave).cloned() else {
            return false;
        };
        let (cards, filhas) = self.conteudo_da_area(chave);
        let mut fim = (a.x + visoes::AREA_MIN.0, a.y + visoes::AREA_MIN.1);
        for (c, _) in &cards {
            if let Some(n) = self.cena.no(c) {
                fim.0 = fim.0.max(n.x + n.largura + visoes::AREA_MARGEM);
                fim.1 = fim.1.max(n.y + n.altura + visoes::AREA_MARGEM);
            }
        }
        for (f, _) in &filhas {
            if let Some(r) = self.cena.area(f) {
                fim.0 = fim.0.max(r.x + r.largura + visoes::AREA_MARGEM);
                fim.1 = fim.1.max(r.y + r.altura + visoes::AREA_MARGEM);
            }
        }
        if let Some(r) = self.cena.areas.iter_mut().find(|r| r.chave == chave) {
            r.largura = fim.0 - r.x;
            r.altura = fim.1 - r.y;
        }
        self.rotear();
        true
    }

    // A filha cresceu: a mãe (e as de cima) crescem para contê-la e saem de cima do que cobrirem
    pub fn conter_filha(&mut self, chave: &str) {
        let mut atual = chave.to_string();
        for _ in 0..self.cena.areas.len() {
            let Some(a) = self.cena.area(&atual).cloned() else {
                return;
            };
            let Some(m) = a.mae.clone() else {
                return;
            };
            // O conteúdo antes de crescer
            let (cards, filhas) = self.conteudo_da_area(&m);
            let donos = self.donos_antes.clone();
            let Some(mm) = self.cena.areas.iter_mut().find(|z| z.chave == m) else {
                return;
            };
            let margem = visoes::AREA_MARGEM;
            let antes = (mm.largura, mm.altura);
            mm.largura = mm.largura.max(a.x + a.largura + margem - mm.x);
            mm.altura = mm.altura.max(a.y + a.altura + margem - mm.y);
            if (mm.largura, mm.altura) != antes {
                self.abrir_espaco(&m, &cards, &filhas, &donos, 0);
            }
            atual = m;
        }
    }

    // Refaz as linhas e guarda de quem é cada card (o fim de uma mudança)
    fn rotear(&mut self) {
        visoes::rotear(&mut self.cena);
        self.donos_antes = self.donos();
    }

    // De quem é cada card agora (antes de algo crescer por cima)
    fn donos(&self) -> std::collections::HashMap<String, Option<String>> {
        self.cena
            .nos
            .iter()
            .map(|n| (n.chave.clone(), self.area_do_no(&n.chave)))
            .collect()
    }

    // A área (ou card) cresceu e passou a cobrir vizinhos do mesmo nível: quem está embaixo
    // desce (com o conteúdo), em cadeia, e ela fica onde está. Se o vizinho começa acima dela,
    // não dá para empurrar: ela mesma procura um lugar livre (sem subir).
    fn abrir_espaco(
        &mut self,
        chave: &str,
        cards: &[(String, (f32, f32))],
        filhas: &[(String, (f32, f32))],
        donos: &std::collections::HashMap<String, Option<String>>,
        prof: usize,
    ) {
        const VAO: f32 = 2.0 * crate::modulos::fluxos::roteamento::FOLGA + 12.0;
        let e_area = self.cena.area(chave).is_some();
        let nivel = if e_area {
            self.cena.area(chave).and_then(|a| a.mae.clone())
        } else {
            donos.get(chave).cloned().flatten()
        };
        for _ in 0..200 {
            let r = match self.cena.area(chave) {
                Some(a) => a.retangulo(),
                None => match self.cena.no(chave) {
                    Some(n) => n.retangulo(),
                    None => return,
                },
            }
            .folgado(VAO);
            let cruza = |o: &Retangulo| {
                o.x < r.x + r.largura
                    && r.x < o.x + o.largura
                    && o.y < r.y + r.altura
                    && r.y < o.y + o.altura
            };
            // Vizinhos: áreas irmãs e cards soltos no mesmo nível, fora do conteúdo
            let mut obstaculos: Vec<(String, Retangulo, bool)> = self
                .cena
                .areas
                .iter()
                .filter(|o| {
                    o.chave != chave
                        && o.mae == nivel
                        && !filhas.iter().any(|(f, _)| f == &o.chave)
                        && !self.cena.dentro_de(chave, &o.chave)
                })
                .map(|o| (o.chave.clone(), o.retangulo(), true))
                .filter(|(_, o, _)| cruza(o))
                .collect();
            obstaculos.extend(
                self.cena
                    .nos
                    .iter()
                    .filter(|n| {
                        n.chave != chave
                            && !cards.iter().any(|(c, _)| c == &n.chave)
                            // Card de outro nível também não pode ficar encostado
                            && (donos.get(&n.chave).cloned().flatten() == nivel
                                || !e_area)
                    })
                    .map(|n| (n.chave.clone(), n.retangulo(), false))
                    .filter(|(_, o, _)| cruza(o)),
            );
            obstaculos.sort_by(|a, b| {
                a.1.y
                    .partial_cmp(&b.1.y)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            let Some((o, ro, o_area)) = obstaculos.into_iter().next() else {
                break;
            };
            if ro.y < r.y + VAO || prof > 30 {
                // Vem de cima ou do lado: quem cresceu procura lugar
                if e_area {
                    self.acomodar_area(chave, cards, filhas);
                    break;
                }
                // Card: desce para baixo do vizinho, com o vão que a linha precisa
                if let Some(n) = self.cena.nos.iter_mut().find(|n| n.chave == chave) {
                    n.y = ((ro.y + ro.altura + VAO) / 8.0).ceil() * 8.0;
                }
                if prof > 30 {
                    break;
                }
                continue;
            }
            let dy = ((r.y + r.altura - ro.y) / 8.0).ceil() * 8.0;
            if o_area {
                // O conteúdo pelo dono de antes (crescida, a vizinha "engoliria" cards alheios)
                let oc: Vec<(String, (f32, f32))> = self
                    .cena
                    .nos
                    .iter()
                    .filter(|n| {
                        donos
                            .get(&n.chave)
                            .cloned()
                            .flatten()
                            .is_some_and(|d| d == o || self.cena.dentro_de(&d, &o))
                    })
                    .map(|n| (n.chave.clone(), (n.x, n.y)))
                    .collect();
                let of: Vec<(String, (f32, f32))> = self
                    .cena
                    .areas
                    .iter()
                    .filter(|f| self.cena.dentro_de(&f.chave, &o))
                    .map(|f| (f.chave.clone(), (f.x, f.y)))
                    .collect();
                self.deslocar_area(&o, (ro.x, ro.y), &oc, &of, 0.0, dy);
                self.abrir_espaco(&o, &oc, &of, donos, prof + 1);
            } else {
                if let Some(n) = self.cena.nos.iter_mut().find(|n| n.chave == o) {
                    n.y += dy;
                }
                self.abrir_espaco(&o, &[], &[], donos, prof + 1);
            }
        }
    }

    // Leva a área para o fundo da mãe (mesmo que já esteja dentro), crescendo a mãe
    // (`cards` e `filhas`: o conteúdo da área, não o que está por acaso embaixo dela agora)
    fn colocar_dentro(
        &mut self,
        chave: &str,
        mae: &str,
        cards: &[(String, (f32, f32))],
        filhas: &[(String, (f32, f32))],
    ) -> bool {
        let (Some(a), Some(m)) = (self.cena.area(chave).cloned(), self.cena.area(mae).cloned())
        else {
            return false;
        };
        let cards: Vec<(String, (f32, f32))> = cards
            .iter()
            .filter_map(|(c, _)| self.cena.no(c).map(|n| (c.clone(), (n.x, n.y))))
            .collect();
        let filhas: Vec<(String, (f32, f32))> = filhas
            .iter()
            .filter_map(|(c, _)| self.cena.area(c).map(|f| (c.clone(), (f.x, f.y))))
            .collect();
        // O conteúdo da mãe antes de crescer (crescida, ela cobriria cards de outras áreas)
        let (mut m_cards, mut m_filhas) = self.conteudo_da_area(mae);
        let donos = self.donos_antes.clone();
        m_cards.retain(|(c, _)| !cards.iter().any(|(x, _)| x == c));
        m_filhas.retain(|(c, _)| c != chave && !filhas.iter().any(|(x, _)| x == c));
        let r = m.retangulo();
        let fundo = self
            .cena
            .nos
            .iter()
            .filter(|o| {
                !cards.iter().any(|(c, _)| c == &o.chave)
                    && r.contem_dentro(o.x + o.largura / 2.0, o.y + o.altura / 2.0)
            })
            .map(|o| o.y + o.altura)
            .chain(
                self.cena
                    .areas
                    .iter()
                    .filter(|f| {
                        f.chave != chave
                            && self.cena.dentro_de(&f.chave, mae)
                            && !filhas.iter().any(|(c, _)| c == &f.chave)
                    })
                    .map(|f| f.y + f.altura),
            )
            .fold(m.y + AREA_TITULO, f32::max);
        let (x, y) = (m.x + visoes::AREA_MARGEM, fundo + visoes::AREA_MARGEM);
        self.deslocar_area(chave, (a.x, a.y), &cards, &filhas, x - a.x, y - a.y);
        if let Some(mm) = self.cena.areas.iter_mut().find(|z| z.chave == mae) {
            mm.largura = mm.largura.max(a.largura + 2.0 * visoes::AREA_MARGEM);
            mm.altura = mm.altura.max(y + a.altura + visoes::AREA_MARGEM - mm.y);
        }
        if let Some(f) = self.cena.areas.iter_mut().find(|z| z.chave == chave) {
            f.mae = Some(mae.to_string());
        }
        // A mãe cresceu: se passou a cobrir outra área ou card, sai de cima (com o conteúdo:
        // o dela de antes, a filha e o que a filha leva)
        m_cards.extend(cards.iter().cloned());
        m_filhas.push((chave.to_string(), (0.0, 0.0)));
        m_filhas.extend(filhas.iter().cloned());
        self.abrir_espaco(mae, &m_cards, &m_filhas, &donos, 0);
        self.conter_filha(mae);
        self.rotear();
        true
    }

    // Move a área (com o que está dentro) para (x, y) — o mesmo que arrastar pelo título
    pub fn mover_area(&mut self, chave: &str, x: f32, y: f32) -> bool {
        let Some(a) = self.cena.area(chave).cloned() else {
            return false;
        };
        let (cards, filhas) = self.conteudo_da_area(chave);
        self.ajustou = false;
        let pedido = (x, y);
        // Longe de tudo, a área fica a no máximo 1200 do resto
        let (bx0, by0, bx1, by1) = self.caixa_sem(chave);
        let x = x.clamp(bx0 - 1200.0 - a.largura, bx1 + 1200.0);
        let y = y.clamp(by0 - 1200.0 - a.altura, by1 + 1200.0);
        let dx = ((x - a.x) / 8.0).round() * 8.0;
        let dy = ((y - a.y) / 8.0).round() * 8.0;
        self.deslocar_area(chave, (a.x, a.y), &cards, &filhas, dx, dy);
        self.acomodar_area(chave, &cards, &filhas);
        // Não ficou onde foi pedida (longe demais ou lugar ocupado): a tela avisa
        if let Some(f) = self.cena.area(chave)
            && ((f.x - pedido.0).abs() > 8.0 || (f.y - pedido.1).abs() > 8.0)
        {
            self.ajustou = true;
        }
        self.rotear();
        true
    }

    // Na comparação: cada tabela (nome) vai para a área (nome; vazio = sem área) da proposta
    pub fn levar_tabelas_para(&mut self, movidas: &[(String, String)]) {
        for (tabela, area) in movidas {
            let chave = format!("t:{tabela}");
            if self.cena.no(&chave).is_none() {
                continue;
            }
            let destino = self
                .cena
                .areas
                .iter()
                .find(|a| a.nome == *area)
                .map(|a| a.chave.clone());
            if area.is_empty() || destino.is_some() {
                self.levar_para_area(&[chave], destino.as_deref());
            }
        }
    }

    // Leva os cards para dentro da área `destino` (embaixo do que já está nela, crescendo a
    // área) ou, sem destino, para fora da área onde estão; devolve se mexeu em algo
    pub fn levar_para_area(&mut self, chaves: &[String], destino: Option<&str>) -> bool {
        let mut mexeu = false;
        // O conteúdo do destino antes de crescer
        let antes = destino.map(|d| self.conteudo_da_area(d));
        for chave in chaves {
            let Some(n) = self.cena.no(chave).cloned() else {
                continue;
            };
            let (cx, cy) = (n.x + n.largura / 2.0, n.y + n.altura / 2.0);
            match destino.and_then(|d| self.cena.area(d).cloned()) {
                Some(a) => {
                    if self.cena.area_em(cx, cy, None).map(|x| x.chave.as_str())
                        == Some(a.chave.as_str())
                    {
                        continue;
                    }
                    let r = a.retangulo();
                    let fundo = self
                        .cena
                        .nos
                        .iter()
                        .filter(|o| {
                            o.chave != *chave
                                && r.contem_dentro(o.x + o.largura / 2.0, o.y + o.altura / 2.0)
                        })
                        .map(|o| o.y + o.altura)
                        .fold(a.y + AREA_TITULO, f32::max);
                    let (x, y) = (a.x + visoes::AREA_MARGEM, fundo + visoes::AREA_MARGEM);
                    if let Some(m) = self.cena.no_mut(chave) {
                        m.x = x;
                        m.y = y;
                    }
                    if let Some(ar) = self.cena.areas.iter_mut().find(|x| x.chave == a.chave) {
                        ar.altura = ar.altura.max(y + n.altura + visoes::AREA_MARGEM - ar.y);
                        ar.largura = ar.largura.max(n.largura + 2.0 * visoes::AREA_MARGEM);
                    }
                    mexeu = true;
                }
                None if destino.is_none() => {
                    // A área de fora que contém o card: o card vai para a direita dela
                    let fora = self
                        .cena
                        .areas
                        .iter()
                        .filter(|a| a.retangulo().contem_dentro(cx, cy))
                        .min_by_key(|a| a.nivel)
                        .cloned();
                    if let Some(a) = fora {
                        if let Some(m) = self.cena.no_mut(chave) {
                            m.x = a.x + a.largura + 40.0;
                            m.y = a.y;
                        }
                        self.acomodar(chave);
                        mexeu = true;
                    }
                }
                None => {}
            }
        }
        if mexeu {
            // A área que cresceu sai de cima do que passou a cobrir
            if let (Some(d), Some((mut cards, filhas))) = (destino, antes) {
                for c in chaves {
                    if !cards.iter().any(|(x, _)| x == c) {
                        cards.push((c.clone(), (0.0, 0.0)));
                    }
                }
                self.acomodar_area(d, &cards, &filhas);
            }
            self.rotear();
        }
        mexeu
    }

    // Muda o tamanho da área (com o mínimo)
    pub fn redimensionar_area(&mut self, chave: &str, largura: f32, altura: f32) -> bool {
        let Some(a) = self.cena.areas.iter_mut().find(|a| a.chave == chave) else {
            return false;
        };
        a.largura = largura.max(visoes::AREA_MIN.0).min(6000.0);
        a.altura = altura.max(visoes::AREA_MIN.1).min(6000.0);
        self.conter_filha(chave);
        self.rotear();
        true
    }

    // Os cards (pelo meio) e as áreas filhas que estão dentro da área, com a posição atual
    fn conteudo_da_area(
        &self,
        chave: &str,
    ) -> (Vec<(String, (f32, f32))>, Vec<(String, (f32, f32))>) {
        let Some(a) = self.cena.area(chave) else {
            return (Vec::new(), Vec::new());
        };
        let r = a.retangulo();
        let cards = self
            .cena
            .nos
            .iter()
            .filter(|n| r.contem_dentro(n.x + n.largura / 2.0, n.y + n.altura / 2.0))
            .map(|n| (n.chave.clone(), (n.x, n.y)))
            .collect();
        let filhas = self
            .cena
            .areas
            .iter()
            .filter(|f| self.cena.dentro_de(&f.chave, chave))
            .map(|f| (f.chave.clone(), (f.x, f.y)))
            .collect();
        (cards, filhas)
    }

    // Desloca a área e o conteúdo a partir das posições de origem
    fn deslocar_area(
        &mut self,
        chave: &str,
        origem: (f32, f32),
        cards: &[(String, (f32, f32))],
        filhas: &[(String, (f32, f32))],
        dx: f32,
        dy: f32,
    ) {
        const LIMITE: f32 = 6000.0;
        let dx = (origem.0 + dx).clamp(-LIMITE, LIMITE) - origem.0;
        let dy = (origem.1 + dy).clamp(-LIMITE, LIMITE) - origem.1;
        if let Some(a) = self.cena.areas.iter_mut().find(|a| a.chave == chave) {
            a.x = origem.0 + dx;
            a.y = origem.1 + dy;
        }
        for (c, (x, y)) in cards {
            if let Some(n) = self.cena.no_mut(c) {
                n.x = x + dx;
                n.y = y + dy;
            }
        }
        for (c, (x, y)) in filhas {
            if let Some(f) = self.cena.areas.iter_mut().find(|a| &a.chave == c) {
                f.x = x + dx;
                f.y = y + dy;
            }
        }
    }

    // A área (a de cima, a mais funda) e a parte dela sob o ponto
    fn area_alvo(&self, x: f32, y: f32) -> Option<(String, ParteArea)> {
        let mut areas: Vec<&visoes::AreaCena> = self.cena.areas.iter().collect();
        areas.sort_by_key(|a| std::cmp::Reverse(a.nivel));
        for a in areas {
            let canto = 16.0 / self.zoom.max(0.4);
            if x >= a.x + a.largura - canto
                && x <= a.x + a.largura + 2.0
                && y >= a.y + a.altura - canto
                && y <= a.y + a.altura + 2.0
            {
                return Some((a.chave.clone(), ParteArea::Canto));
            }
            if a.titulo().contem_dentro(x, y) {
                let parte = if x >= a.x + a.largura - 30.0 {
                    ParteArea::Alternar
                } else {
                    ParteArea::Titulo
                };
                return Some((a.chave.clone(), parte));
            }
        }
        None
    }

    // As marcas da comparação
    pub fn marcar(&mut self, marcas: Marcas) {
        self.marcas = marcas;
    }

    // Mostra a cena inteira na vista
    pub fn enquadrar(&mut self) {
        let b = self.base.bounds();
        if self.cena.nos.is_empty() || b.width < 10.0 || b.height < 10.0 {
            return;
        }
        let x0 = self.cena.nos.iter().map(|n| n.x).fold(f32::MAX, f32::min);
        let y0 = self.cena.nos.iter().map(|n| n.y).fold(f32::MAX, f32::min);
        let x1 = self
            .cena
            .nos
            .iter()
            .map(|n| n.x + n.largura)
            .fold(f32::MIN, f32::max);
        let y1 = self
            .cena
            .nos
            .iter()
            .map(|n| n.y + n.altura)
            .fold(f32::MIN, f32::max);
        // As áreas também entram (o título da mãe que cresceu não fica cortado)
        let x0 = self.cena.areas.iter().map(|a| a.x).fold(x0, f32::min);
        let y0 = self.cena.areas.iter().map(|a| a.y).fold(y0, f32::min);
        let x1 = self
            .cena
            .areas
            .iter()
            .map(|a| a.x + a.largura)
            .fold(x1, f32::max);
        let y1 = self
            .cena
            .areas
            .iter()
            .map(|a| a.y + a.altura)
            .fold(y1, f32::max);
        let (w, h) = ((x1 - x0).max(1.0) + 80.0, (y1 - y0).max(1.0) + 80.0);
        self.zoom = (b.width / w).min(b.height / h).clamp(Self::ZOOM_MIN, 1.2);
        self.desloc = (
            b.width / 2.0 - (x0 + x1) / 2.0 * self.zoom,
            b.height / 2.0 - (y0 + y1) / 2.0 * self.zoom,
        );
        self.enquadrado = true;
    }

    // Aproxima ou afasta pelo centro
    pub fn aproximar(&mut self, fator: f32) {
        let b = self.base.bounds();
        self.zoom_em(fator, (b.width / 2.0, b.height / 2.0));
    }

    // O zoom atual
    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    // A vista (zoom e deslocamento), para o outro lado da comparação acompanhar
    pub fn vista(&self) -> (f32, (f32, f32)) {
        (self.zoom, self.desloc)
    }

    // O hover de um campo, como o mouse faria (QA)
    pub fn definir_hover(&mut self, hover: Option<(String, String)>) {
        self.hover = hover;
    }

    // Move um card e roteia de novo (QA)
    pub fn mover(&mut self, chave: &str, x: f32, y: f32) -> bool {
        let Some(n) = self.cena.no_mut(chave) else {
            return false;
        };
        n.x = (x / 8.0).round() * 8.0;
        n.y = (y / 8.0).round() * 8.0;
        self.acomodar(chave);
        self.rotear();
        true
    }

    // Depois de soltar: limita a posição e, se o card caiu em cima de outro, leva-o ao lugar
    // livre mais perto (um card nunca cobre outro, senão as linhas somem por baixo)
    // A caixa de tudo (cards e áreas) menos o `chave` e o conteúdo dele; sem nada, não limita
    fn caixa_sem(&self, chave: &str) -> (f32, f32, f32, f32) {
        let (cards, filhas) = self.conteudo_da_area(chave);
        let fora_card = |k: &str| k != chave && !cards.iter().any(|(c, _)| c == k);
        let mut caixa = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        let mut juntar = |x: f32, y: f32, w: f32, h: f32| {
            caixa = (
                caixa.0.min(x),
                caixa.1.min(y),
                caixa.2.max(x + w),
                caixa.3.max(y + h),
            );
        };
        for n in self.cena.nos.iter().filter(|n| fora_card(&n.chave)) {
            juntar(n.x, n.y, n.largura, n.altura);
        }
        for a in self.cena.areas.iter().filter(|a| {
            a.chave != chave
                && !filhas.iter().any(|(f, _)| f == &a.chave)
                && !self.cena.dentro_de(chave, &a.chave)
        }) {
            juntar(a.x, a.y, a.largura, a.altura);
        }
        if caixa.0 > caixa.2 {
            return (-1e7, -1e7, 1e7, 1e7);
        }
        caixa
    }

    fn acomodar(&mut self, chave: &str) {
        const LIMITE: f32 = 6000.0;
        // Solto longe de tudo, o card fica a no máximo isso do resto (o Enquadrar cabe)
        const PERTO: f32 = 1200.0;
        const VAO: f32 = 16.0;
        let Some(i) = self.cena.nos.iter().position(|n| n.chave == chave) else {
            return;
        };
        let (w, h) = (self.cena.nos[i].largura, self.cena.nos[i].altura);
        let (bx0, by0, bx1, by1) = self.caixa_sem(chave);
        let x0 = self.cena.nos[i]
            .x
            .clamp(-LIMITE, LIMITE)
            .clamp(bx0 - PERTO - w, bx1 + PERTO);
        let y0 = self.cena.nos[i]
            .y
            .clamp(-LIMITE, LIMITE)
            .clamp(by0 - PERTO - h, by1 + PERTO);
        let outros: Vec<Retangulo> = self
            .cena
            .nos
            .iter()
            .filter(|n| n.chave != chave)
            .map(|n| n.retangulo().folgado(VAO))
            .collect();
        let livre = |x: f32, y: f32| {
            !outros
                .iter()
                .any(|o| x < o.x + o.largura && o.x < x + w && y < o.y + o.altura && o.y < y + h)
        };
        let mut melhor = (x0, y0);
        if !livre(x0, y0) {
            let mut achou = None;
            'aneis: for anel in 1..200 {
                let d = anel as f32 * 8.0;
                let mut candidatos = Vec::new();
                let passos = anel * 2;
                for k in 0..=passos {
                    let t = -d + k as f32 * 8.0;
                    candidatos.extend([
                        (x0 + t, y0 - d),
                        (x0 + t, y0 + d),
                        (x0 - d, y0 + t),
                        (x0 + d, y0 + t),
                    ]);
                }
                candidatos.sort_by(|a, b| {
                    let da = (a.0 - x0).hypot(a.1 - y0);
                    let db = (b.0 - x0).hypot(b.1 - y0);
                    da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                });
                for c in candidatos {
                    if livre(c.0, c.1) {
                        achou = Some(c);
                        break 'aneis;
                    }
                }
            }
            if let Some(c) = achou {
                melhor = c;
            }
        }
        let n = &mut self.cena.nos[i];
        n.x = melhor.0;
        n.y = melhor.1;
    }

    // O estado para o QA: hover, seleção, nós em foco, destaque e marcas
    pub fn estado_qa(&self) -> serde_json::Value {
        let foco: Vec<usize> = self.ligacoes_em_foco().unwrap_or_default();
        let mut nos_foco: Vec<String> = Vec::new();
        for &i in &foco {
            let l = &self.cena.ligacoes[i];
            for c in [&l.de, &l.para] {
                if !nos_foco.contains(c) {
                    nos_foco.push(c.clone());
                }
            }
        }
        serde_json::json!({
            "zoom": self.zoom,
            "selecionado": self.selecionado,
            "hover": self.hover,
            "ligacoes_em_foco": foco,
            "nos_em_foco": nos_foco,
            "no_do_passo": self.no_passo,
            "destaque": self.destaque.iter().map(|(t, c)| (t.clone(), c.iter().map(|(k, v)| (k.clone(), v.iter().map(|o| o.sigla()).collect::<Vec<_>>())).collect::<std::collections::BTreeMap<_, _>>())).collect::<std::collections::BTreeMap<_, _>>(),
            "areas": self.cena.areas.iter().map(|a| serde_json::json!({"chave": a.chave, "nome": a.nome, "x": a.x, "y": a.y, "largura": a.largura, "altura": a.altura, "tabelas": a.tabelas, "mae": a.mae, "nivel": a.nivel})).collect::<Vec<_>>(),
            "marcas_areas": self.marcas_areas,
            "marcas": self.marcas.iter().map(|(t, (e, c))| (t.clone(), serde_json::json!({"tabela": format!("{e:?}"), "campos": c.iter().map(|(k, v)| (k.clone(), format!("{v:?}"))).collect::<std::collections::BTreeMap<_, _>>()}))).collect::<std::collections::BTreeMap<_, _>>(),
            "rotulo": self.rotulo,
        })
    }

    // Troca a vista
    pub fn definir_vista(&mut self, vista: (f32, (f32, f32))) {
        self.zoom = vista.0;
        self.desloc = vista.1;
    }
}
// #endregion

// #region Auxiliares
impl CanvasFluxos {
    // Da tela para o diagrama
    fn no_diagrama(&self, x: f32, y: f32) -> (f32, f32) {
        (
            (x - self.desloc.0) / self.zoom,
            (y - self.desloc.1) / self.zoom,
        )
    }

    // Zoom mantendo o ponto parado
    fn zoom_em(&mut self, fator: f32, ponto: (f32, f32)) {
        let antes = self.no_diagrama(ponto.0, ponto.1);
        self.zoom = (self.zoom * fator).clamp(Self::ZOOM_MIN, Self::ZOOM_MAX);
        self.enquadrado = false;
        self.desloc = (ponto.0 - antes.0 * self.zoom, ponto.1 - antes.1 * self.zoom);
    }

    // O nó no ponto (o de cima)
    fn no_em(&self, x: f32, y: f32) -> Option<&No> {
        self.cena
            .nos
            .iter()
            .rev()
            .find(|n| x >= n.x && x <= n.x + n.largura && y >= n.y && y <= n.y + n.altura)
    }

    // O campo no ponto (só tabelas): (chave, campo)
    fn campo_em(&self, x: f32, y: f32) -> Option<(String, String)> {
        let n = self.no_em(x, y)?;
        if !matches!(n.tipo, TipoNo::Tabela(_)) || y < n.y + TITULO {
            return None;
        }
        let i = ((y - n.y - TITULO) / LINHA) as usize;
        n.linhas.get(i).map(|l| (n.chave.clone(), l.texto.clone()))
    }

    // As ligações em foco (hover de campo; senão o nó selecionado)
    fn ligacoes_em_foco(&self) -> Option<Vec<usize>> {
        if let Some((chave, campo)) = &self.hover {
            let v: Vec<usize> = self
                .cena
                .ligacoes
                .iter()
                .enumerate()
                .filter(|(_, l)| match &l.tipo {
                    TipoLigacao::Fk {
                        campo: c,
                        ref_campo,
                    } => (&l.de == chave && c == campo) || (&l.para == chave && ref_campo == campo),
                    _ => false,
                })
                .map(|(i, _)| i)
                .collect();
            if !v.is_empty() {
                return Some(v);
            }
        }
        let s = self.selecionado.as_ref()?;
        Some(
            self.cena
                .ligacoes
                .iter()
                .enumerate()
                .filter(|(_, l)| &l.de == s || &l.para == s)
                .map(|(i, _)| i)
                .collect(),
        )
    }

    // O progresso da animação do passo (0 a 1)
    fn progresso(&self) -> f32 {
        self.inicio_passo
            .map(|t| (t.elapsed().as_secs_f32() / Self::ANIMACAO).min(1.0))
            .unwrap_or(1.0)
    }
}

// A cor de texto (#RRGGBB)
fn hex(texto: &str) -> Color {
    Color::from_hex(texto).unwrap_or(Color::BLACK)
}

// A cor com outra opacidade
fn com_alfa(cor: Color, alfa: f32) -> Color {
    Color {
        a: (cor.a as f32 * alfa).round().clamp(0.0, 255.0) as u8,
        ..cor
    }
}

// A cor de cada estado da comparação
fn cor_estado(e: Estado) -> Option<Color> {
    match e {
        Estado::Novo => Some(hex("#16A34A")),
        Estado::Removido => Some(hex("#DC2626")),
        Estado::Alterado => Some(hex("#EAB308")),
        Estado::Igual => None,
    }
}

// O sinal de um número com zero valendo zero (o `signum` do Rust dá 1 para 0.0 e entortava
// os cantos)
fn sinal(v: f32) -> f32 {
    if v.abs() < 0.01 { 0.0 } else { v.signum() }
}

// O caminho de uma polilinha ortogonal com cantos arredondados
fn caminho(pontos: &[(f32, f32)]) -> Path {
    let mut p = Path::new();
    let Some(&(x0, y0)) = pontos.first() else {
        return p;
    };
    p.move_to(x0, y0);
    for i in 1..pontos.len() {
        let (x, y) = pontos[i];
        if i + 1 < pontos.len() {
            let (ax, ay) = pontos[i - 1];
            let (bx, by) = pontos[i + 1];
            let r = 8.0f32
                .min(((x - ax).abs() + (y - ay).abs()) / 2.0)
                .min(((bx - x).abs() + (by - y).abs()) / 2.0);
            let antes = (x - sinal(x - ax) * r, y - sinal(y - ay) * r);
            let depois = (x + sinal(bx - x) * r, y + sinal(by - y) * r);
            p.line_to(antes.0, antes.1)
                .quad_to(x, y, depois.0, depois.1);
        } else {
            p.line_to(x, y);
        }
    }
    p
}
// #endregion

// #region Componente
impl Component for CanvasFluxos {
    fn class_name(&self) -> &'static str {
        "CanvasFluxos"
    }

    fn control(&self) -> Option<&ControlBase> {
        Some(&self.base)
    }

    fn control_mut(&mut self) -> Option<&mut ControlBase> {
        Some(&mut self.base)
    }

    properties! {
        rotulo: String => "Appearance";
        events: on_select: String, on_moved: String, on_zoom: f64, on_area: String
    }

    // Fundo pontilhado, ligações, cards, marcas e o rótulo
    fn paint(&self, canvas: &mut dyn Canvas, ctx: &PaintCtx<'_>) {
        let tema = ctx.theme;
        let fundo = tema.color("background");
        let superficie = tema.color("surface");
        let texto = tema.color("text");
        let apagado = tema.color("text_muted");
        let borda = tema.color("border");
        let primaria = tema.color("primary");
        let r = ctx.rect;
        canvas.fill_rect(r, 0.0, &Brush::Solid(fundo));
        canvas.save();
        canvas.clip_rect(r);
        let passo = 24.0 * self.zoom;
        if passo >= 10.0 {
            let ponto = Brush::Solid(com_alfa(borda, 0.9));
            let mut y = self.desloc.1.rem_euclid(passo);
            while y < r.height {
                let mut x = self.desloc.0.rem_euclid(passo);
                while x < r.width {
                    canvas.fill_rect(RectF::new(x, y, 1.5, 1.5), 0.0, &ponto);
                    x += passo;
                }
                y += passo;
            }
        }
        canvas.save();
        canvas.translate(self.desloc.0, self.desloc.1);
        canvas.scale(self.zoom, self.zoom);

        // O foco: ligações e nós ligados (o resto esmaece); no passo a passo, só o hover
        let com_passo = !self.destaque.is_empty() || self.no_passo.is_some();
        let foco = if com_passo && self.hover.is_none() {
            None
        } else {
            self.ligacoes_em_foco()
        };
        let mut nos_foco: Vec<&str> = Vec::new();
        if let Some(v) = &foco {
            for &i in v {
                let l = &self.cena.ligacoes[i];
                nos_foco.extend([l.de.as_str(), l.para.as_str()]);
            }
            if let Some(s) = &self.selecionado {
                nos_foco.push(s);
            }
            if let Some((c, _)) = &self.hover {
                nos_foco.push(c);
            }
        }
        let progresso = self.progresso();
        let encontrados = self.encontrados();
        let mostra_texto = self.zoom >= 0.35;

        // Áreas (atrás de tudo): fundo translúcido, borda, a faixa do título com o nome e a
        // contagem, a seta de recolher e o canto de mudar o tamanho
        let mut estilo_area = ctx.text_style();
        estilo_area.v_align = TextAlign::Center;
        estilo_area.trimming = aylis::core::text::Trimming::Character;
        for a in &self.cena.areas {
            let cor = hex(&a.cor);
            let caixa = RectF::new(a.x, a.y, a.largura, a.altura);
            let selecionada = self.selecionado.as_deref() == Some(a.chave.as_str());
            let nova = self.marcas_areas.contains(&a.nome);
            canvas.fill_rect(caixa, 12.0, &Brush::Solid(com_alfa(cor, 0.07)));
            let faixa = RectF::new(a.x, a.y, a.largura, AREA_TITULO);
            canvas.save();
            canvas.clip_rect(faixa);
            canvas.fill_rect(caixa, 12.0, &Brush::Solid(com_alfa(cor, 0.22)));
            canvas.restore();
            let (cor_borda, larg) = if nova {
                (hex("#16A34A"), 3.0)
            } else if selecionada {
                (primaria, 2.5)
            } else {
                (com_alfa(cor, 0.85), 1.5)
            };
            canvas.stroke_rect(caixa, 12.0, &Stroke::new(cor_borda, larg));
            // O quadradinho da cor e o nome (no texto do tema: legível no claro e no escuro)
            canvas.fill_rect(
                RectF::new(a.x + 10.0, a.y + AREA_TITULO / 2.0 - 5.0, 10.0, 10.0),
                3.0,
                &Brush::Solid(cor),
            );
            estilo_area.font = ctx.font(13.0);
            estilo_area.font.weight = FontWeight::SemiBold;
            estilo_area.color = texto;
            estilo_area.h_align = TextAlign::Leading;
            let rotulo = if nova {
                format!("{}  (nova)", a.rotulo())
            } else {
                a.rotulo()
            };
            canvas.draw_text(
                &rotulo,
                RectF::new(a.x + 26.0, a.y, (a.largura - 62.0).max(20.0), AREA_TITULO),
                &estilo_area,
            );
            // A seta de recolher
            estilo_area.font = ctx.font(14.0);
            estilo_area.h_align = TextAlign::Center;
            estilo_area.color = apagado;
            canvas.draw_text(
                "▾",
                RectF::new(a.x + a.largura - 30.0, a.y, 26.0, AREA_TITULO),
                &estilo_area,
            );
            // O canto de mudar o tamanho: três riscos
            let (cx, cy) = (a.x + a.largura - 4.0, a.y + a.altura - 4.0);
            for k in 1..=3 {
                let d = k as f32 * 4.0;
                canvas.draw_line(
                    PointF::new(cx - d, cy),
                    PointF::new(cx, cy - d),
                    &Stroke::new(com_alfa(cor, 0.9), 1.2),
                );
            }
        }

        // Ligações
        for (i, l) in self.cena.ligacoes.iter().enumerate() {
            if l.pontos.len() < 2 {
                continue;
            }
            let em_foco = foco.as_ref().is_some_and(|v| v.contains(&i));
            let base = match &l.tipo {
                TipoLigacao::Fk { .. } => hex(visoes::PALETA[l.cor % visoes::PALETA.len()]),
                TipoLigacao::Operacao(ops) => hex(visoes::cor_operacao(
                    ops.first().copied().unwrap_or(Operacao::Select),
                )),
                TipoLigacao::Sequencia => primaria,
            };
            // No passo a passo, só as ligações do passo ficam fortes
            let do_passo = com_passo
                && self.no_passo.as_deref() == Some(l.de.as_str())
                && (self.destaque.is_empty()
                    || l.para
                        .strip_prefix("t:")
                        .is_some_and(|t| self.destaque.contains_key(t))
                    || matches!(l.tipo, TipoLigacao::Sequencia));
            let fraca = (foco.is_some() && !em_foco)
                || (com_passo
                    && !do_passo
                    && foco.is_none()
                    && !matches!(l.tipo, TipoLigacao::Sequencia));
            // Sem foco nem passo, as operações ficam discretas (as FKs são a estrutura)
            let discreta =
                foco.is_none() && !com_passo && matches!(l.tipo, TipoLigacao::Operacao(_));
            let cor = if fraca {
                com_alfa(base, 0.14)
            } else if discreta {
                com_alfa(base, 0.4)
            } else {
                base
            };
            let largura = if em_foco || do_passo {
                3.0
            } else if matches!(l.tipo, TipoLigacao::Sequencia) {
                2.4
            } else {
                1.6
            };
            let mut traco = Stroke::new(cor, largura / self.zoom.max(0.6));
            traco.join = LineJoin::Round;
            traco.cap = LineCap::Round;
            match &l.tipo {
                TipoLigacao::Operacao(_) => traco.dash = Some(vec![7.0, 5.0]),
                TipoLigacao::Fk { .. } if l.cor >= visoes::PALETA.len() => {
                    traco.dash = Some(vec![10.0, 4.0, 2.0, 4.0])
                }
                _ => {}
            }
            canvas.stroke_path(&caminho(&l.pontos), &traco);
            // Pontas: bolinha na FK, barra na referenciada; seta na sequência e na operação
            let fim = l.pontos[l.pontos.len() - 1];
            let antes = l.pontos[l.pontos.len() - 2];
            let ini = l.pontos[0];
            let simples = Stroke::new(cor, 1.6 / self.zoom.max(0.6));
            match &l.tipo {
                TipoLigacao::Fk { .. } => {
                    canvas.fill_ellipse(
                        RectF::new(ini.0 - 4.0, ini.1 - 4.0, 8.0, 8.0),
                        &Brush::Solid(cor),
                    );
                    let d = sinal(fim.0 - antes.0);
                    canvas.draw_line(
                        PointF::new(fim.0 - d * 7.0, fim.1 - 6.0),
                        PointF::new(fim.0 - d * 7.0, fim.1 + 6.0),
                        &simples,
                    );
                }
                _ => {
                    let (dx, dy) = (sinal(fim.0 - antes.0), sinal(fim.1 - antes.1));
                    let mut seta = Path::new();
                    seta.move_to(fim.0, fim.1)
                        .line_to(fim.0 - dx * 9.0 - dy * 5.0, fim.1 - dy * 9.0 - dx * 5.0)
                        .line_to(fim.0 - dx * 9.0 + dy * 5.0, fim.1 - dy * 9.0 + dx * 5.0)
                        .close();
                    canvas.fill_path(&seta, &Brush::Solid(cor));
                }
            }
            // Um pulso correndo pela ligação do passo
            if do_passo && progresso < 1.0 {
                if let Some(p) = ponto_no_caminho(&l.pontos, progresso) {
                    canvas.fill_ellipse(
                        RectF::new(p.0 - 5.0, p.1 - 5.0, 10.0, 10.0),
                        &Brush::Solid(base),
                    );
                }
            }
        }

        // Cards
        let mut estilo = ctx.text_style();
        estilo.v_align = TextAlign::Center;
        estilo.trimming = aylis::core::text::Trimming::Character;
        for n in &self.cena.nos {
            let tabela = if let TipoNo::Tabela(t) = &n.tipo {
                Some(t.as_str())
            } else {
                None
            };
            let marca = tabela.and_then(|t| self.marcas.get(t));
            let dest = tabela.and_then(|t| self.destaque.get(t));
            let e_passo = self.no_passo.as_deref() == Some(n.chave.as_str());
            let selecionado = self.selecionado.as_deref() == Some(n.chave.as_str());
            let em_foco = nos_foco.is_empty() || nos_foco.contains(&n.chave.as_str());
            let no_passo = !com_passo || dest.is_some() || e_passo;
            let opaco = em_foco && (no_passo || foco.is_some());
            canvas.save_layer(if opaco { 1.0 } else { 0.28 });
            let caixa = RectF::new(n.x, n.y, n.largura, n.altura);
            canvas.draw_shadow(
                caixa,
                10.0,
                &Shadow::new(com_alfa(Color::BLACK, 0.12), 12.0, 0.0, 3.0),
            );
            canvas.fill_rect(caixa, 10.0, &Brush::Solid(superficie));
            let cabecalho = match n.tipo {
                TipoNo::Tabela(_) => hex("#1E3A5F"),
                TipoNo::Acao(_) => hex("#6D28D9"),
                TipoNo::Passo { .. } => hex("#0F766E"),
                TipoNo::Area(_) => hex("#475569"),
            };
            canvas.save();
            canvas.clip_rect(RectF::new(n.x, n.y, n.largura, TITULO));
            canvas.fill_rect(caixa, 10.0, &Brush::Solid(cabecalho));
            canvas.restore();
            // Contorno: marca da proposta, passo, seleção, busca
            let (cor_borda, larg) = if let Some(c) = marca.and_then(|m| cor_estado(m.0)) {
                (c, 3.0)
            } else if e_passo {
                (primaria, 2.5 + 3.0 * (1.0 - progresso))
            } else if selecionado {
                (primaria, 2.5)
            } else if encontrados.contains(&n.chave) {
                (tema.color("warning"), 2.5)
            } else if dest.is_some() {
                (com_alfa(primaria, 0.7), 2.0)
            } else {
                (borda, 1.0)
            };
            canvas.stroke_rect(caixa, 10.0, &Stroke::new(cor_borda, larg));
            if mostra_texto {
                estilo.font = ctx.font(13.0);
                estilo.font.weight = FontWeight::SemiBold;
                estilo.color = Color::WHITE;
                estilo.h_align = TextAlign::Leading;
                let mut titulo = n.titulo.clone();
                if let Some((e, _)) = marca {
                    match e {
                        Estado::Novo => titulo.push_str("  (nova)"),
                        Estado::Removido => titulo.push_str("  (sai)"),
                        _ => {}
                    }
                }
                let reserva = if matches!(n.tipo, TipoNo::Area(_)) {
                    54.0
                } else {
                    24.0
                };
                canvas.draw_text(
                    &titulo,
                    RectF::new(n.x + 12.0, n.y, n.largura - reserva, TITULO),
                    &estilo,
                );
                if marca.is_some_and(|m| m.0 == Estado::Removido) {
                    canvas.draw_line(
                        PointF::new(n.x + 10.0, n.y + TITULO / 2.0),
                        PointF::new(n.x + n.largura - 10.0, n.y + TITULO / 2.0),
                        &Stroke::new(hex("#DC2626"), 2.0),
                    );
                }
                // Área recolhida: a seta para abrir e, embaixo, a contagem
                if matches!(n.tipo, TipoNo::Area(_)) {
                    estilo.font = ctx.font(14.0);
                    estilo.h_align = TextAlign::Center;
                    canvas.draw_text(
                        "▸",
                        RectF::new(n.x + n.largura - 30.0, n.y, 26.0, TITULO),
                        &estilo,
                    );
                    estilo.font = ctx.font(12.0);
                    estilo.font.weight = FontWeight::Normal;
                    estilo.color = apagado;
                    estilo.h_align = TextAlign::Leading;
                    canvas.draw_text(
                        &n.subtitulo,
                        RectF::new(n.x + 12.0, n.y + TITULO, n.largura - 24.0, LINHA),
                        &estilo,
                    );
                }
            }
            // Linhas
            for (i, linha) in n.linhas.iter().enumerate() {
                let y = n.y + TITULO + i as f32 * LINHA;
                let faixa = RectF::new(n.x + 1.0, y, n.largura - 2.0, LINHA);
                let estado_campo =
                    marca
                        .and_then(|m| m.1.get(&linha.texto).copied())
                        .or_else(|| {
                            marca
                                .filter(|m| m.0 == Estado::Novo || m.0 == Estado::Removido)
                                .map(|m| m.0)
                        });
                let ops_campo: Vec<Operacao> = dest
                    .map(|d| {
                        d.get(&linha.texto)
                            .into_iter()
                            .chain(d.get(""))
                            .flatten()
                            .copied()
                            .collect()
                    })
                    .unwrap_or_default();
                let hover = self
                    .hover
                    .as_ref()
                    .is_some_and(|(c, f)| c == &n.chave && f == &linha.texto);
                if let Some(c) = estado_campo.and_then(cor_estado) {
                    // O removido leva fundo mais leve: o risco vermelho é que marca
                    let alfa = if estado_campo == Some(Estado::Removido) {
                        0.10
                    } else {
                        0.22
                    };
                    canvas.fill_rect(faixa, 0.0, &Brush::Solid(com_alfa(c, alfa)));
                    canvas.fill_rect(
                        RectF::new(faixa.x, faixa.y, 3.0, faixa.height),
                        0.0,
                        &Brush::Solid(c),
                    );
                } else if let Some(o) = ops_campo.first() {
                    let alfa = 0.18 + 0.25 * (1.0 - progresso);
                    canvas.fill_rect(
                        faixa,
                        0.0,
                        &Brush::Solid(com_alfa(hex(visoes::cor_operacao(*o)), alfa)),
                    );
                } else if hover {
                    canvas.fill_rect(faixa, 0.0, &Brush::Solid(com_alfa(primaria, 0.16)));
                } else if !self.busca.is_empty() && linha.texto.to_lowercase().contains(&self.busca)
                {
                    // O campo achado pela busca: faixa amarela com a borda à esquerda
                    let achado = tema.color("warning");
                    canvas.fill_rect(faixa, 0.0, &Brush::Solid(com_alfa(achado, 0.26)));
                    canvas.fill_rect(
                        RectF::new(faixa.x, faixa.y, 3.0, faixa.height),
                        0.0,
                        &Brush::Solid(achado),
                    );
                } else if i % 2 == 1 {
                    canvas.fill_rect(faixa, 0.0, &Brush::Solid(com_alfa(borda, 0.22)));
                }
                if !mostra_texto {
                    continue;
                }
                match n.tipo {
                    TipoNo::Tabela(_) => {
                        let (sigla, cor_sigla) = if linha.pk {
                            ("PK", tema.color("warning"))
                        } else if linha.fk {
                            ("FK", hex("#2563EB"))
                        } else {
                            ("", apagado)
                        };
                        if !sigla.is_empty() {
                            estilo.font = ctx.font(9.0);
                            estilo.font.weight = FontWeight::Bold;
                            estilo.color = cor_sigla;
                            estilo.h_align = TextAlign::Leading;
                            canvas.draw_text(sigla, RectF::new(n.x + 9.0, y, 22.0, LINHA), &estilo);
                        }
                        estilo.font = ctx.font(12.0);
                        estilo.font.weight = if linha.pk {
                            FontWeight::SemiBold
                        } else {
                            FontWeight::Normal
                        };
                        estilo.color = if estado_campo == Some(Estado::Removido) {
                            apagado
                        } else {
                            texto
                        };
                        estilo.h_align = TextAlign::Leading;
                        let largura_nome = n.largura * 0.56;
                        canvas.draw_text(
                            &linha.texto,
                            RectF::new(n.x + 32.0, y, largura_nome, LINHA),
                            &estilo,
                        );
                        if estado_campo == Some(Estado::Removido) {
                            let w = (linha.texto.chars().count() as f32 * visoes::CARACTERE)
                                .min(largura_nome);
                            canvas.draw_line(
                                PointF::new(n.x + 30.0, y + LINHA / 2.0),
                                PointF::new(n.x + 34.0 + w, y + LINHA / 2.0),
                                &Stroke::new(hex("#DC2626"), 2.2),
                            );
                        }
                        estilo.font = ctx.font(11.0);
                        estilo.font.weight = FontWeight::Normal;
                        estilo.color = apagado;
                        estilo.h_align = TextAlign::Trailing;
                        let reserva = if ops_campo.is_empty() {
                            10.0
                        } else {
                            14.0 + 16.0 * ops_campo.len() as f32
                        };
                        canvas.draw_text(
                            &format!("{}{}", linha.tipo, if linha.nulo { "?" } else { "" }),
                            RectF::new(
                                n.x + n.largura * 0.42,
                                y,
                                n.largura * 0.58 - reserva,
                                LINHA,
                            ),
                            &estilo,
                        );
                        // Selos das operações do passo (cor + letra)
                        for (k, o) in ops_campo.iter().enumerate() {
                            let sx = n.x + n.largura - 8.0 - 16.0 * (ops_campo.len() - k) as f32;
                            selo(canvas, ctx, &mut estilo, *o, sx, y + 3.0);
                        }
                    }
                    _ => {
                        estilo.font = ctx.font(12.0);
                        estilo.font.weight = FontWeight::Normal;
                        estilo.color = texto;
                        estilo.h_align = TextAlign::Leading;
                        canvas.draw_text(
                            &linha.texto,
                            RectF::new(n.x + 12.0, y, n.largura - 90.0, LINHA),
                            &estilo,
                        );
                        let letras: Vec<Operacao> = linha
                            .tipo
                            .chars()
                            .filter_map(|c| {
                                Operacao::TODAS
                                    .into_iter()
                                    .find(|o| o.letra().starts_with(c))
                            })
                            .collect();
                        for (k, o) in letras.iter().enumerate() {
                            let sx = n.x + n.largura - 10.0 - 16.0 * (letras.len() - k) as f32;
                            selo(canvas, ctx, &mut estilo, *o, sx, y + 3.0);
                        }
                    }
                }
            }
            canvas.restore();
        }
        canvas.restore();

        // O rótulo do lado da comparação
        if !self.rotulo.is_empty() {
            estilo.font = ctx.font(12.0);
            estilo.font.weight = FontWeight::SemiBold;
            estilo.color = Color::WHITE;
            estilo.h_align = TextAlign::Center;
            let w = self.rotulo.chars().count() as f32 * 7.5 + 24.0;
            let caixa = RectF::new(12.0, 12.0, w, 26.0);
            canvas.fill_rect(caixa, 13.0, &Brush::Solid(com_alfa(texto, 0.85)));
            canvas.draw_text(&self.rotulo, caixa, &estilo);
        }
        canvas.restore();
    }

    // Aperta num card (seleciona e arrasta) ou no fundo (move a vista)
    fn pointer_down(&mut self, ctx: &mut EventCtx<'_>, e: &PointerEvent) {
        let (px, py) = (e.position.x, e.position.y);
        let (x, y) = self.no_diagrama(px, py);
        // A seta do card de área recolhida abre a área
        if e.button == PointerButton::Primary
            && let Some(n) = self.no_em(x, y)
            && matches!(n.tipo, TipoNo::Area(_))
            && y <= n.y + TITULO
            && x >= n.x + n.largura - 30.0
        {
            ctx.fire("on_area", EventArgs::Text(format!("alternar:{}", n.chave)));
            return;
        }
        if e.button == PointerButton::Primary
            && let Some(n) = self.no_em(x, y)
        {
            let chave = n.chave.clone();
            let origem = (n.x, n.y);
            if let Some(i) = self.cena.nos.iter().position(|n| n.chave == chave) {
                let n = self.cena.nos.remove(i);
                self.cena.nos.push(n);
            }
            self.selecionado = Some(chave.clone());
            ctx.fire("on_select", EventArgs::Text(chave.clone()));
            self.arrasto = Arrasto::Card {
                chave,
                origem,
                aperto: (x, y),
                moveu: false,
            };
            ctx.repaint();
            return;
        }
        // Uma área: a seta recolhe, o título arrasta (com o conteúdo), o canto muda o tamanho
        if e.button == PointerButton::Primary
            && let Some((chave, parte)) = self.area_alvo(x, y)
        {
            match parte {
                ParteArea::Alternar => {
                    ctx.fire("on_area", EventArgs::Text(format!("alternar:{chave}")));
                }
                ParteArea::Titulo => {
                    let origem = self
                        .cena
                        .area(&chave)
                        .map(|a| (a.x, a.y))
                        .unwrap_or_default();
                    let (cards, filhas) = self.conteudo_da_area(&chave);
                    self.selecionado = Some(chave.clone());
                    ctx.fire("on_select", EventArgs::Text(chave.clone()));
                    self.arrasto = Arrasto::Area {
                        chave,
                        origem,
                        aperto: (x, y),
                        cards,
                        filhas,
                        moveu: false,
                    };
                }
                ParteArea::Canto => {
                    let origem = self
                        .cena
                        .area(&chave)
                        .map(|a| (a.largura, a.altura))
                        .unwrap_or_default();
                    self.arrasto = Arrasto::Tamanho {
                        chave,
                        origem,
                        aperto: (x, y),
                        moveu: false,
                    };
                }
            }
            ctx.repaint();
            return;
        }
        self.arrasto = Arrasto::Vista {
            aperto: (px, py),
            desloc: self.desloc,
        };
    }

    // Move o card (as linhas são roteadas de novo) ou a vista; sem arrasto, o hover do campo
    fn pointer_move(&mut self, ctx: &mut EventCtx<'_>, e: &PointerEvent) {
        let (px, py) = (e.position.x, e.position.y);
        match self.arrasto.clone() {
            Arrasto::Card {
                chave,
                origem,
                aperto,
                ..
            } => {
                let (x, y) = self.no_diagrama(px, py);
                let nx = ((origem.0 + x - aperto.0) / 8.0).round() * 8.0;
                let ny = ((origem.1 + y - aperto.1) / 8.0).round() * 8.0;
                if let Some(n) = self.cena.no_mut(&chave)
                    && (n.x, n.y) != (nx, ny)
                {
                    n.x = nx;
                    n.y = ny;
                    visoes::rotear_so(&mut self.cena, std::slice::from_ref(&chave));
                    self.arrasto = Arrasto::Card {
                        chave,
                        origem,
                        aperto,
                        moveu: true,
                    };
                    ctx.repaint();
                }
            }
            Arrasto::Vista { aperto, desloc } => {
                self.enquadrado = false;
                self.desloc = (desloc.0 + px - aperto.0, desloc.1 + py - aperto.1);
                ctx.repaint();
            }
            Arrasto::Area {
                chave,
                origem,
                aperto,
                cards,
                filhas,
                ..
            } => {
                let (x, y) = self.no_diagrama(px, py);
                let dx = ((x - aperto.0) / 8.0).round() * 8.0;
                let dy = ((y - aperto.1) / 8.0).round() * 8.0;
                self.deslocar_area(&chave, origem, &cards, &filhas, dx, dy);
                let movidos: Vec<String> = cards.iter().map(|(c, _)| c.clone()).collect();
                visoes::rotear_so(&mut self.cena, &movidos);
                self.arrasto = Arrasto::Area {
                    chave,
                    origem,
                    aperto,
                    cards,
                    filhas,
                    moveu: dx != 0.0 || dy != 0.0,
                };
                ctx.repaint();
            }
            Arrasto::Tamanho {
                chave,
                origem,
                aperto,
                ..
            } => {
                let (x, y) = self.no_diagrama(px, py);
                let l = ((origem.0 + x - aperto.0) / 8.0).round() * 8.0;
                let h = ((origem.1 + y - aperto.1) / 8.0).round() * 8.0;
                // As linhas são refeitas ao soltar (o tamanho não move card)
                if let Some(a) = self.cena.areas.iter_mut().find(|a| a.chave == chave) {
                    a.largura = l.max(visoes::AREA_MIN.0).min(6000.0);
                    a.altura = h.max(visoes::AREA_MIN.1).min(6000.0);
                }
                self.arrasto = Arrasto::Tamanho {
                    chave,
                    origem,
                    aperto,
                    moveu: true,
                };
                ctx.repaint();
            }
            Arrasto::Nenhum => {
                let (x, y) = self.no_diagrama(px, py);
                let hover = self.campo_em(x, y);
                if hover != self.hover {
                    self.hover = hover;
                    ctx.repaint();
                }
                let cursor = if self.no_em(x, y).is_some() {
                    CursorShape::Pointer
                } else {
                    match self.area_alvo(x, y).map(|a| a.1) {
                        Some(ParteArea::Canto) => CursorShape::ResizeNwSe,
                        Some(ParteArea::Titulo) => CursorShape::Move,
                        Some(ParteArea::Alternar) => CursorShape::Pointer,
                        None => CursorShape::Default,
                    }
                };
                self.base.set_cursor(cursor);
            }
        }
    }

    // Solta: card movido avisa a tela (salvar o layout); clique no fundo tira a seleção
    fn pointer_up(&mut self, ctx: &mut EventCtx<'_>, e: &PointerEvent) {
        match std::mem::take(&mut self.arrasto) {
            Arrasto::Card {
                chave, moveu: true, ..
            } => {
                self.acomodar(&chave);
                self.rotear();
                ctx.repaint();
                ctx.fire("on_moved", EventArgs::Text(chave));
            }
            Arrasto::Area {
                chave,
                cards,
                filhas,
                moveu: true,
                ..
            } => {
                self.ajustou = false;
                self.acomodar_area(&chave, &cards, &filhas);
                self.rotear();
                ctx.repaint();
                ctx.fire("on_moved", EventArgs::Text(chave));
            }
            // Mudar o tamanho não muda quem está dentro de quem: só grava
            Arrasto::Tamanho {
                chave, moveu: true, ..
            } => {
                self.conter_filha(&chave);
                self.rotear();
                ctx.repaint();
                ctx.fire("on_moved", EventArgs::Text(format!("tamanho:{chave}")));
            }
            Arrasto::Vista { aperto, .. } => {
                let parado =
                    (e.position.x - aperto.0).abs() < 3.0 && (e.position.y - aperto.1).abs() < 3.0;
                if parado && self.selecionado.is_some() {
                    self.selecionado = None;
                    ctx.fire("on_select", EventArgs::Text(String::new()));
                    ctx.repaint();
                }
            }
            _ => {}
        }
    }

    // O arrasto foi cancelado: o card volta
    fn pointer_cancel(&mut self, ctx: &mut EventCtx<'_>) {
        if let Arrasto::Card { chave, origem, .. } = std::mem::take(&mut self.arrasto) {
            if let Some(n) = self.cena.no_mut(&chave) {
                n.x = origem.0;
                n.y = origem.1;
            }
            self.rotear();
            ctx.repaint();
        }
    }

    // O ponteiro saiu: some o hover
    fn pointer_leave(&mut self, ctx: &mut EventCtx<'_>) {
        if self.hover.take().is_some() {
            ctx.repaint();
        }
    }

    // Roda: zoom no ponteiro; Shift rola na horizontal
    fn wheel(&mut self, ctx: &mut EventCtx<'_>, e: &WheelEvent) {
        if e.touch && !e.modifiers.ctrl {
            self.desloc = (self.desloc.0 + e.delta.x, self.desloc.1 + e.delta.y);
        } else if e.modifiers.shift {
            self.desloc.0 += e.delta.y;
        } else {
            let fator = (1.0 + e.delta.y.clamp(-120.0, 120.0) / 400.0).clamp(0.7, 1.4);
            self.zoom_em(fator, (e.position.x, e.position.y));
        }
        ctx.fire(
            "on_zoom",
            EventArgs::Value(PropValue::Float(self.zoom as f64)),
        );
        ctx.set_handled();
        ctx.repaint();
    }

    // Teclado: +/- zoom, 0 enquadra, Esc tira a seleção, setas movem a vista
    fn key_down(&mut self, ctx: &mut EventCtx<'_>, e: &KeyEvent) {
        match e.key {
            Key::Char('+') | Key::Char('=') => self.aproximar(1.2),
            Key::Char('-') => self.aproximar(1.0 / 1.2),
            Key::Char('0') => self.enquadrar(),
            Key::Escape if self.selecionado.is_some() => {
                self.selecionado = None;
                ctx.fire("on_select", EventArgs::Text(String::new()));
            }
            Key::Left => self.desloc.0 += 60.0,
            Key::Right => self.desloc.0 -= 60.0,
            Key::Up => self.desloc.1 += 60.0,
            Key::Down => self.desloc.1 -= 60.0,
            _ => return,
        }
        ctx.fire(
            "on_zoom",
            EventArgs::Value(PropValue::Float(self.zoom as f64)),
        );
        ctx.set_handled();
        ctx.repaint();
    }
}

// O selo de uma operação: a cor e a letra (I, U, S, D)
fn selo(
    canvas: &mut dyn Canvas,
    ctx: &PaintCtx<'_>,
    estilo: &mut TextStyle,
    o: Operacao,
    x: f32,
    y: f32,
) {
    let caixa = RectF::new(x, y, 14.0, LINHA - 6.0);
    canvas.fill_rect(caixa, 3.0, &Brush::Solid(hex(visoes::cor_operacao(o))));
    estilo.font = ctx.font(9.0);
    estilo.font.weight = FontWeight::Bold;
    estilo.color = Color::WHITE;
    estilo.h_align = TextAlign::Center;
    canvas.draw_text(o.letra(), caixa, estilo);
}

// O ponto a uma fração do comprimento da polilinha
fn ponto_no_caminho(pontos: &[(f32, f32)], t: f32) -> Option<(f32, f32)> {
    let total: f32 = pontos
        .windows(2)
        .map(|w| (w[1].0 - w[0].0).abs() + (w[1].1 - w[0].1).abs())
        .sum();
    let mut falta = total * t.clamp(0.0, 1.0);
    for w in pontos.windows(2) {
        let d = (w[1].0 - w[0].0).abs() + (w[1].1 - w[0].1).abs();
        if falta <= d && d > 0.0 {
            let f = falta / d;
            return Some((
                w[0].0 + (w[1].0 - w[0].0) * f,
                w[0].1 + (w[1].1 - w[0].1) * f,
            ));
        }
        falta -= d;
    }
    pontos.last().copied()
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::fluxos::dados::layout::Posicoes;
    use crate::modulos::fluxos::modelo::Visao;
    use crate::modulos::fluxos::seed;

    // O canvas com a visão de tabelas do exemplo
    fn canvas() -> CanvasFluxos {
        let p = seed::exemplo();
        let mut c = CanvasFluxos::default();
        c.definir(visoes::montar(&p, Visao::Tabelas, &Posicoes::new()).unwrap());
        c
    }

    #[test]
    fn mover_a_area_leva_as_tabelas_de_dentro() {
        let mut c = canvas();
        let area = c
            .cena()
            .areas
            .iter()
            .find(|a| a.nome == "Cadastros")
            .cloned()
            .unwrap();
        let antes: Vec<(String, f32, f32)> = c
            .cena()
            .nos
            .iter()
            .filter(|n| {
                area.retangulo()
                    .contem_dentro(n.x + n.largura / 2.0, n.y + n.altura / 2.0)
            })
            .map(|n| (n.chave.clone(), n.x, n.y))
            .collect();
        assert_eq!(antes.len(), 5);
        assert!(c.mover_area(&area.chave, area.x - 1000.0, area.y + 800.0));
        // Tudo vai junto com a área (o mesmo deslocamento dela, que pode ter se acomodado)
        let depois = c.cena().area(&area.chave).cloned().unwrap();
        let d = (depois.x - area.x, depois.y - area.y);
        assert!(d.0 < -900.0, "a área não foi para a esquerda: {d:?}");
        for (chave, x, y) in antes {
            let n = c.cena().no(&chave).unwrap();
            assert_eq!((n.x - x, n.y - y), d, "{chave} não foi junto");
            assert_eq!(c.area_do_no(&chave).as_deref(), Some(area.chave.as_str()));
        }
        // As outras áreas ficaram onde estavam
        let outra = c
            .cena()
            .areas
            .iter()
            .find(|a| a.nome == "Auditoria")
            .unwrap();
        assert!(!area.retangulo().contem_dentro(outra.x + 1.0, outra.y + 1.0) || outra.x != area.x);
    }

    #[test]
    fn area_solta_cobrindo_outra_em_parte_nao_aninha_e_sai_de_cima() {
        let mut c = canvas();
        let cad = c
            .cena()
            .areas
            .iter()
            .find(|a| a.nome == "Cadastros")
            .cloned()
            .unwrap();
        let mov = c
            .cena()
            .areas
            .iter()
            .find(|a| a.nome == "Movimentação")
            .cloned()
            .unwrap();
        // Metade em cima de Movimentação
        assert!(c.mover_area(&cad.chave, mov.x + mov.largura / 2.0, mov.y + 40.0));
        assert_eq!(
            c.mae_da_area(&cad.chave),
            None,
            "cobrir em parte não aninha"
        );
        let (a, b) = (
            c.cena().area(&cad.chave).unwrap().retangulo(),
            c.cena().area(&mov.chave).unwrap().retangulo(),
        );
        let cobre = a.x < b.x + b.largura
            && b.x < a.x + a.largura
            && a.y < b.y + b.altura
            && b.y < a.y + a.altura;
        assert!(!cobre, "a área devia sair de cima da outra");
        assert!(
            c.cena().ligacoes.iter().all(|l| l.pontos.len() >= 2),
            "linha sem rota"
        );
    }

    #[test]
    fn areas_soltas_em_qualquer_lugar_nao_deixam_card_sobre_card_nem_linha_sem_rota() {
        let mut estado = 12345u64;
        let mut proximo = move || {
            estado = estado
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((estado >> 33) % 10000) as f32 / 10000.0
        };
        let mut c = canvas();
        for rodada in 0..60 {
            let chaves: Vec<String> = c.cena().areas.iter().map(|a| a.chave.clone()).collect();
            let k = &chaves[(proximo() * chaves.len() as f32) as usize % chaves.len()];
            let (x, y) = (proximo() * 1800.0 - 300.0, proximo() * 1500.0 - 300.0);
            let op = (proximo() * 3.0) as u32;
            match op {
                0 => {
                    c.mover_area(k, x, y);
                }
                1 => {
                    c.redimensionar_area(k, 180.0 + proximo() * 900.0, 90.0 + proximo() * 700.0);
                }
                _ => {
                    let outra = &chaves[(proximo() * chaves.len() as f32) as usize % chaves.len()];
                    if outra != k && !c.cena().dentro_de(outra, k) {
                        c.por_dentro(k, outra);
                    }
                }
            }
            let nos = &c.cena().nos;
            for (i, a) in nos.iter().enumerate() {
                for b in nos.iter().skip(i + 1) {
                    let cobre = a.x < b.x + b.largura
                        && b.x < a.x + a.largura
                        && a.y < b.y + b.altura
                        && b.y < a.y + a.altura;
                    assert!(!cobre, "rodada {rodada}: {} cobre {}", a.chave, b.chave);
                }
            }
            let sem = c
                .cena()
                .ligacoes
                .iter()
                .filter(|l| l.pontos.len() < 2)
                .count();
            assert_eq!(sem, 0, "rodada {rodada}: {sem} linha(s) sem rota");
        }
    }

    #[test]
    fn por_dentro_faz_a_mae_crescer_sem_cobrir_outra_area() {
        let mut c = canvas();
        let chave = |c: &CanvasFluxos, n: &str| {
            c.cena()
                .areas
                .iter()
                .find(|a| a.nome == n)
                .unwrap()
                .chave
                .clone()
        };
        let (cad, aud, mov) = (
            chave(&c, "Cadastros"),
            chave(&c, "Auditoria"),
            chave(&c, "Movimentação"),
        );
        assert!(c.por_dentro(&aud, &cad));
        assert_eq!(c.mae_da_area(&aud).as_deref(), Some(cad.as_str()));
        let (a, b) = (
            c.cena().area(&cad).unwrap().retangulo(),
            c.cena().area(&mov).unwrap().retangulo(),
        );
        let cobre = a.x < b.x + b.largura
            && b.x < a.x + a.largura
            && a.y < b.y + b.altura
            && b.y < a.y + a.altura;
        assert!(!cobre, "Cadastros cresceu por cima de Movimentação");
        assert!(c.cena().ligacoes.iter().all(|l| l.pontos.len() >= 2));
    }

    #[test]
    fn filha_que_cresce_ou_cai_em_cima_de_card_continua_dentro_da_mae() {
        let mut c = canvas();
        let chave = |c: &CanvasFluxos, n: &str| {
            c.cena()
                .areas
                .iter()
                .find(|a| a.nome == n)
                .unwrap()
                .chave
                .clone()
        };
        let (cad, aud, mov) = (
            chave(&c, "Cadastros"),
            chave(&c, "Auditoria"),
            chave(&c, "Movimentação"),
        );
        let topo = c.cena().area(&cad).unwrap().y;
        let lado = c.cena().area(&cad).unwrap().x;
        assert!(c.por_dentro(&aud, &cad));
        assert!(
            c.cena().area(&cad).unwrap().y >= topo,
            "a mãe subiu ao receber a filha"
        );
        assert_eq!(
            c.cena().area(&cad).unwrap().x,
            lado,
            "a mãe foi para o lado ao receber a filha"
        );
        assert_eq!(
            c.cena().area(&cad).unwrap().y,
            topo,
            "a mãe saiu do lugar ao receber a filha"
        );
        let sem_cobrir = |c: &CanvasFluxos| {
            let (a, b) = (
                c.cena().area(&cad).unwrap().retangulo(),
                c.cena().area(&mov).unwrap().retangulo(),
            );
            !(a.x < b.x + b.largura
                && b.x < a.x + a.largura
                && a.y < b.y + b.altura
                && b.y < a.y + a.altura)
        };
        // Cresce: a mãe acompanha e não cobre a vizinha
        let f = c.cena().area(&aud).cloned().unwrap();
        let topo_filha = c.cena().area(&aud).unwrap().y;
        assert!(c.redimensionar_area(&aud, f.largura + 700.0, f.altura + 500.0));
        assert!(
            c.cena().area(&aud).unwrap().y >= topo_filha,
            "a filha subiu ao crescer"
        );
        assert_eq!(
            c.mae_da_area(&aud).as_deref(),
            Some(cad.as_str()),
            "a filha saiu da mãe ao crescer"
        );
        assert!(sem_cobrir(&c));
        // Solta em cima de um card da mãe: fica dentro dela, num lugar livre
        assert!(c.redimensionar_area(&aud, f.largura, f.altura));
        let p = c.cena().no("t:propriedade").cloned().unwrap();
        assert!(c.mover_area(&aud, p.x, p.y));
        assert_eq!(
            c.mae_da_area(&aud).as_deref(),
            Some(cad.as_str()),
            "a filha foi empurrada para fora"
        );
        assert!(sem_cobrir(&c));
        let nos = &c.cena().nos;
        for (i, a) in nos.iter().enumerate() {
            for b in nos.iter().skip(i + 1) {
                assert!(
                    !(a.x < b.x + b.largura
                        && b.x < a.x + a.largura
                        && a.y < b.y + b.altura
                        && b.y < a.y + a.altura),
                    "{} cobre {}",
                    a.chave,
                    b.chave
                );
            }
        }
        assert!(c.cena().ligacoes.iter().all(|l| l.pontos.len() >= 2));
    }

    #[test]
    fn filha_que_cresce_nao_deixa_tabelas_da_vizinha_para_tras() {
        let mut c = canvas();
        let chave = |c: &CanvasFluxos, n: &str| {
            c.cena()
                .areas
                .iter()
                .find(|a| a.nome == n)
                .unwrap()
                .chave
                .clone()
        };
        let (cad, aud, mov) = (
            chave(&c, "Cadastros"),
            chave(&c, "Auditoria"),
            chave(&c, "Movimentação"),
        );
        assert!(c.por_dentro(&aud, &cad));
        let de = |c: &CanvasFluxos, area: &str| -> Vec<String> {
            c.cena()
                .nos
                .iter()
                .filter(|n| c.area_do_no(&n.chave).as_deref() == Some(area))
                .map(|n| n.chave.clone())
                .collect()
        };
        let da_vizinha = de(&c, &mov);
        assert!(!da_vizinha.is_empty());
        assert!(c.redimensionar_area(&aud, 900.0, 700.0));
        for t in &da_vizinha {
            assert_eq!(
                c.area_do_no(t).as_deref(),
                Some(mov.as_str()),
                "{t} ficou para trás"
            );
        }
        let nos = &c.cena().nos;
        for (i, a) in nos.iter().enumerate() {
            for b in nos.iter().skip(i + 1) {
                assert!(
                    !(a.x < b.x + b.largura
                        && b.x < a.x + a.largura
                        && a.y < b.y + b.altura
                        && b.y < a.y + a.altura),
                    "{} cobre {}",
                    a.chave,
                    b.chave
                );
            }
        }
        assert!(c.cena().ligacoes.iter().all(|l| l.pontos.len() >= 2));
    }

    #[test]
    fn mae_encolhe_ao_tamanho_do_que_sobrou() {
        let mut c = canvas();
        let chave = |c: &CanvasFluxos, n: &str| {
            c.cena()
                .areas
                .iter()
                .find(|a| a.nome == n)
                .unwrap()
                .chave
                .clone()
        };
        let (cad, aud) = (chave(&c, "Cadastros"), chave(&c, "Auditoria"));
        let antes = c.cena().area(&cad).cloned().unwrap();
        assert!(c.por_dentro(&aud, &cad));
        let cresceu = c.cena().area(&cad).cloned().unwrap();
        assert!(cresceu.altura > antes.altura);
        // A filha sai (como se fosse apagada) e a mãe encolhe
        assert!(c.mover_area(&aud, -5000.0, -5000.0));
        assert!(c.encolher_area(&cad));
        let depois = c.cena().area(&cad).cloned().unwrap();
        assert!(
            depois.altura < cresceu.altura,
            "{} × {}",
            depois.altura,
            cresceu.altura
        );
        assert!(depois.altura <= antes.altura + 1.0 && depois.largura <= antes.largura + 1.0);
    }

    #[test]
    fn soltar_fora_tira_da_area_e_soltar_dentro_poe() {
        let mut c = canvas();
        let cad = c
            .cena()
            .areas
            .iter()
            .find(|a| a.nome == "Cadastros")
            .cloned()
            .unwrap();
        // A Auditoria vai para um canto vazio e cresce (cabe mais card)
        let chave_aud = c
            .cena()
            .areas
            .iter()
            .find(|a| a.nome == "Auditoria")
            .unwrap()
            .chave
            .clone();
        assert!(c.mover_area(&chave_aud, -4000.0, -4000.0));
        let aud = c.cena().area(&chave_aud).cloned().unwrap();
        c.redimensionar_area(&chave_aud, aud.largura + 300.0, aud.altura + 500.0);
        let aud = c.cena().area(&chave_aud).cloned().unwrap();
        assert_eq!(c.area_do_no("t:raca").as_deref(), Some(cad.chave.as_str()));
        // Longe de todas as áreas
        assert!(c.mover("t:raca", -5000.0, -5000.0));
        assert_eq!(c.area_do_no("t:raca"), None);
        // Para dentro da Auditoria, na parte que cresceu
        assert!(c.mover(
            "t:raca",
            aud.x + visoes::AREA_MARGEM,
            aud.y + aud.altura - 200.0
        ));
        assert_eq!(c.area_do_no("t:raca").as_deref(), Some(aud.chave.as_str()));
        // Levar para dentro de uma área pela lista põe o card dentro dela
        assert!(c.levar_para_area(&["t:lote".into()], Some(&aud.chave)));
        assert_eq!(c.area_do_no("t:lote").as_deref(), Some(aud.chave.as_str()));
        assert!(c.levar_para_area(&["t:lote".into()], None));
        assert_eq!(c.area_do_no("t:lote"), None);
    }
}
// #endregion
