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
use crate::modulos::fluxos::visoes::{self, Cena, LINHA, No, TITULO, TipoLigacao, TipoNo};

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
            selecionado: None,
            hover: None,
            busca: String::new(),
            destaque: Destaque::new(),
            no_passo: None,
            inicio_passo: None,
            marcas: Marcas::new(),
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
        self.cena
            .nos
            .iter()
            .filter(|n| {
                n.titulo.to_lowercase().contains(&self.busca)
                    || n.linhas
                        .iter()
                        .any(|l| l.texto.to_lowercase().contains(&self.busca))
            })
            .map(|n| n.chave.clone())
            .collect()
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
        // O passo fora da vista: a vista vai até ele
        if let Some((x, y)) = centro {
            let b = self.base.bounds();
            let (sx, sy) = (x * self.zoom + self.desloc.0, y * self.zoom + self.desloc.1);
            if sx < 0.0 || sy < 0.0 || sx > b.width || sy > b.height {
                self.centralizar_em(x, y);
            }
        }
    }

    // A animação do passo ainda está correndo
    pub fn animando(&self) -> bool {
        self.inicio_passo
            .is_some_and(|t| t.elapsed().as_secs_f32() < Self::ANIMACAO)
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
        let (w, h) = ((x1 - x0).max(1.0) + 80.0, (y1 - y0).max(1.0) + 80.0);
        self.zoom = (b.width / w).min(b.height / h).clamp(Self::ZOOM_MIN, 1.2);
        self.desloc = (
            b.width / 2.0 - (x0 + x1) / 2.0 * self.zoom,
            b.height / 2.0 - (y0 + y1) / 2.0 * self.zoom,
        );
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
        visoes::rotear(&mut self.cena);
        true
    }

    // Depois de soltar: limita a posição e, se o card caiu em cima de outro, leva-o ao lugar
    // livre mais perto (um card nunca cobre outro, senão as linhas somem por baixo)
    fn acomodar(&mut self, chave: &str) {
        const LIMITE: f32 = 20000.0;
        const VAO: f32 = 16.0;
        let Some(i) = self.cena.nos.iter().position(|n| n.chave == chave) else {
            return;
        };
        let (w, h) = (self.cena.nos[i].largura, self.cena.nos[i].altura);
        let x0 = self.cena.nos[i].x.clamp(-LIMITE, LIMITE);
        let y0 = self.cena.nos[i].y.clamp(-LIMITE, LIMITE);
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
        events: on_select: String, on_moved: String, on_zoom: f64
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
                canvas.draw_text(
                    &titulo,
                    RectF::new(n.x + 12.0, n.y, n.largura - 24.0, TITULO),
                    &estilo,
                );
                if marca.is_some_and(|m| m.0 == Estado::Removido) {
                    canvas.draw_line(
                        PointF::new(n.x + 10.0, n.y + TITULO / 2.0),
                        PointF::new(n.x + n.largura - 10.0, n.y + TITULO / 2.0),
                        &Stroke::new(hex("#DC2626"), 2.0),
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
                    visoes::rotear(&mut self.cena);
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
                self.desloc = (desloc.0 + px - aperto.0, desloc.1 + py - aperto.1);
                ctx.repaint();
            }
            Arrasto::Nenhum => {
                let (x, y) = self.no_diagrama(px, py);
                let hover = self.campo_em(x, y);
                if hover != self.hover {
                    self.hover = hover;
                    ctx.repaint();
                }
                self.base.set_cursor(if self.no_em(x, y).is_some() {
                    CursorShape::Pointer
                } else {
                    CursorShape::Default
                });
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
                visoes::rotear(&mut self.cena);
                ctx.repaint();
                ctx.fire("on_moved", EventArgs::Text(chave));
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
            visoes::rotear(&mut self.cena);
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
