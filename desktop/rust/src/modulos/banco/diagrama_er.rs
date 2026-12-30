//! O componente do diagrama entidade-relacionamento: cards arrastáveis, zoom na roda (com
//! Ctrl ou não), arrastar o fundo move a vista, clique realça a tabela e as ligadas, duplo
//! clique abre a edição. Pinta só o que está na tela (bancos grandes) e um minimapa no canto.

use std::cell::RefCell;

use aylis::core::properties;
use aylis::prelude::*;

use crate::modulos::banco::cena;
use crate::modulos::banco::layout::{self, Caixa, LINHA, TITULO};
use crate::modulos::banco::modelo::{Diagrama, Ligacao};

// #region Tipos
/// O que o arrasto em andamento está movendo.
#[derive(Clone, Debug, Default)]
enum Arrasto {
    #[default]
    Nenhum,
    /// Um card: a tabela, onde ela estava e onde o ponteiro apertou (no diagrama).
    Card {
        id: String,
        origem: (f32, f32),
        aperto: (f32, f32),
        moveu: bool,
    },
    /// A vista: onde o ponteiro apertou (na tela) e o deslocamento de antes.
    Vista {
        aperto: (f32, f32),
        desloc: (f32, f32),
    },
    /// O minimapa: o ponteiro move a vista.
    Minimapa,
}

/// O diagrama na tela.
pub struct DiagramaEr {
    pub base: ControlBase,
    /// Mostra o minimapa no canto.
    pub minimapa: bool,
    diagrama: Diagrama,
    /// As ligações já calculadas (reais + inferidas), refeitas a cada mudança.
    ligacoes: Vec<Ligacao>,
    zoom: f32,
    desloc: (f32, f32),
    selecionada: Option<String>,
    /// Texto da busca: os cards que casam ganham contorno.
    busca: String,
    arrasto: Arrasto,
    /// Onde o minimapa foi desenhado (para o clique), e a escala dele.
    area_minimapa: RefCell<Option<(RectF, Caixa, f32)>>,
}

impl Default for DiagramaEr {
    fn default() -> Self {
        let mut base = ControlBase::new(600.0, 400.0);
        base.set_can_focus(true)
            .set_captures_wheel(true)
            .set_clip_children(true);
        Self {
            base,
            minimapa: true,
            diagrama: Diagrama::default(),
            ligacoes: Vec::new(),
            zoom: 1.0,
            desloc: (0.0, 0.0),
            selecionada: None,
            busca: String::new(),
            arrasto: Arrasto::Nenhum,
            area_minimapa: RefCell::new(None),
        }
    }
}
// #endregion

// #region API para a tela
impl DiagramaEr {
    /// Zoom mínimo e máximo.
    const ZOOM_MIN: f32 = 0.08;
    /// O tamanho máximo do minimapa (largura, altura), sem a moldura.
    const MINIMAPA: (f32, f32) = (200.0, 130.0);
    const ZOOM_MAX: f32 = 3.0;

    // O diagrama mostrado
    pub fn diagrama(&self) -> &Diagrama {
        &self.diagrama
    }

    // Troca o diagrama (mantém o zoom; a tela chama `enquadrar` quando quer)
    pub fn definir(&mut self, diagrama: Diagrama) {
        self.diagrama = diagrama;
        if self
            .selecionada
            .as_ref()
            .is_some_and(|s| self.diagrama.tabela(s).is_none())
        {
            self.selecionada = None;
        }
        self.recalcular();
    }

    // Muda o diagrama no lugar (opções, tabelas ocultas...) e recalcula as ligações
    pub fn alterar(&mut self, mudanca: impl FnOnce(&mut Diagrama)) {
        mudanca(&mut self.diagrama);
        self.recalcular();
    }

    // A tabela selecionada
    pub fn selecionada(&self) -> Option<&str> {
        self.selecionada.as_deref()
    }

    // Seleciona uma tabela e centraliza nela
    pub fn selecionar(&mut self, id: Option<String>, centralizar: bool) {
        self.selecionada = id;
        if centralizar
            && let Some(t) = self
                .selecionada
                .as_ref()
                .and_then(|s| self.diagrama.tabela(s))
        {
            let c = layout::caixa(
                t,
                &self.ligacoes,
                &layout::titulo(t, self.diagrama.opcoes.mostrar_schema),
            );
            let (cx, cy) = c.centro();
            // Longe demais para ler: aproxima até o card ficar legível
            if self.zoom < 0.7 {
                self.zoom = 0.85;
            }
            let b = self.base.bounds();
            self.desloc = (
                b.width / 2.0 - cx * self.zoom,
                b.height / 2.0 - cy * self.zoom,
            );
        }
    }

    // O texto de busca (realça os cards cujo nome ou campo contém o texto)
    pub fn buscar(&mut self, texto: &str) {
        self.busca = texto.trim().to_lowercase();
    }

    // Os cards que casam com a busca, na ordem do diagrama
    pub fn encontrados(&self) -> Vec<String> {
        if self.busca.is_empty() {
            return Vec::new();
        }
        self.diagrama
            .tabelas
            .iter()
            .filter(|t| !t.oculta && self.casa(t))
            .map(|t| t.id())
            .collect()
    }

    // Enquadra todas as tabelas visíveis na área
    pub fn enquadrar(&mut self) {
        let limites = layout::limites(&self.diagrama);
        let b = self.base.bounds();
        if b.width < 10.0 || b.height < 10.0 {
            return;
        }
        let margem = 40.0;
        let encaixe = |largura: f32, altura: f32| {
            ((largura - margem * 2.0) / limites.largura)
                .min((altura - margem * 2.0) / limites.altura)
        };
        // O minimapa fica no canto de baixo à direita: as tabelas cabem ao lado dele ou acima
        // dele (o que der o zoom maior), nunca por baixo
        let (largura, altura) = match self.tamanho_minimapa(b.width, b.height) {
            Some((w, h)) => {
                let ao_lado = encaixe(b.width - w, b.height);
                let acima = encaixe(b.width, b.height - h);
                if ao_lado >= acima {
                    (b.width - w, b.height)
                } else {
                    (b.width, b.height - h)
                }
            }
            None => (b.width, b.height),
        };
        self.zoom = encaixe(largura, altura).clamp(Self::ZOOM_MIN, 1.2);
        self.desloc = (
            (largura - limites.largura * self.zoom) / 2.0 - limites.x * self.zoom,
            (altura - limites.altura * self.zoom) / 2.0 - limites.y * self.zoom,
        );
    }

    // O espaço que o minimapa ocupa no canto (com a moldura e a folga), quando ele aparece
    fn tamanho_minimapa(&self, largura: f32, altura: f32) -> Option<(f32, f32)> {
        let visiveis = self.diagrama.tabelas.iter().filter(|t| !t.oculta).count();
        if !self.minimapa || visiveis <= 1 || largura <= 420.0 || altura <= 260.0 {
            return None;
        }
        let limites = layout::limites(&self.diagrama);
        let escala = (Self::MINIMAPA.0 / limites.largura).min(Self::MINIMAPA.1 / limites.altura);
        Some((
            limites.largura * escala + 22.0,
            limites.altura * escala + 22.0,
        ))
    }

    // Aproxima ou afasta em torno do centro (botões +/-)
    pub fn aproximar(&mut self, fator: f32) {
        let b = self.base.bounds();
        self.zoom_em(fator, (b.width / 2.0, b.height / 2.0));
    }

    // O zoom atual (para o rótulo da tela)
    pub fn zoom(&self) -> f32 {
        self.zoom
    }
}
// #endregion

// #region Auxiliares
impl DiagramaEr {
    // Refaz as ligações calculadas
    fn recalcular(&mut self) {
        self.ligacoes = self.diagrama.todas_ligacoes();
    }

    // Do ponto na tela para o diagrama
    fn no_diagrama(&self, x: f32, y: f32) -> (f32, f32) {
        (
            (x - self.desloc.0) / self.zoom,
            (y - self.desloc.1) / self.zoom,
        )
    }

    // Zoom mantendo o ponto da tela parado
    fn zoom_em(&mut self, fator: f32, ponto: (f32, f32)) {
        let antes = self.no_diagrama(ponto.0, ponto.1);
        self.zoom = (self.zoom * fator).clamp(Self::ZOOM_MIN, Self::ZOOM_MAX);
        self.desloc = (ponto.0 - antes.0 * self.zoom, ponto.1 - antes.1 * self.zoom);
    }

    // A caixa de uma tabela
    fn caixa_de(&self, t: &crate::modulos::banco::modelo::Tabela) -> Caixa {
        layout::caixa(
            t,
            &self.ligacoes,
            &layout::titulo(t, self.diagrama.opcoes.mostrar_schema),
        )
    }

    // A tabela no ponto do diagrama (a de cima, a última desenhada)
    fn tabela_em(&self, x: f32, y: f32) -> Option<String> {
        self.diagrama
            .tabelas
            .iter()
            .rev()
            .filter(|t| !t.oculta)
            .find(|t| self.caixa_de(t).contains_pt(x, y))
            .map(|t| t.id())
    }

    // A tabela casa com a busca (nome ou algum campo)
    fn casa(&self, t: &crate::modulos::banco::modelo::Tabela) -> bool {
        t.nome.to_lowercase().contains(&self.busca)
            || t.colunas
                .iter()
                .any(|c| c.nome.to_lowercase().contains(&self.busca))
    }

    // Move a vista para o ponto do minimapa
    fn ir_para_minimapa(&mut self, x: f32, y: f32) {
        let Some((area, limites, escala)) = *self.area_minimapa.borrow() else {
            return;
        };
        let dx = limites.x + (x - area.x) / escala;
        let dy = limites.y + (y - area.y) / escala;
        let b = self.base.bounds();
        self.desloc = (
            b.width / 2.0 - dx * self.zoom,
            b.height / 2.0 - dy * self.zoom,
        );
    }
}

/// O teste de ponto com o nome do layout.
trait ContemPonto {
    fn contains_pt(&self, x: f32, y: f32) -> bool;
}

impl ContemPonto for Caixa {
    fn contains_pt(&self, x: f32, y: f32) -> bool {
        self.contem(x, y)
    }
}

// Uma cor de texto (#RRGGBB) para a cor do Aylis
fn hex(texto: &str) -> Color {
    Color::from_hex(texto).unwrap_or(Color::BLACK)
}

// A cor com outra opacidade
fn com_alfa(cor: Color, alfa: f32) -> Color {
    Color {
        a: (cor.a as f32 * alfa).round() as u8,
        ..cor
    }
}
// #endregion

// #region Componente
impl Component for DiagramaEr {
    fn class_name(&self) -> &'static str {
        "DiagramaEr"
    }

    fn control(&self) -> Option<&ControlBase> {
        Some(&self.base)
    }

    fn control_mut(&mut self) -> Option<&mut ControlBase> {
        Some(&mut self.base)
    }

    properties! {
        minimapa: bool => "Appearance";
        events: on_select: String, on_open: String, on_moved: String, on_zoom: f64
    }

    // Fundo pontilhado, ligações, cards e o minimapa
    fn paint(&self, canvas: &mut dyn Canvas, ctx: &PaintCtx<'_>) {
        let tema = ctx.theme;
        let fundo = tema.color("background");
        let superficie = tema.color("surface");
        let texto = tema.color("text");
        let apagado = tema.color("text_muted");
        let borda = tema.color("border");
        let primaria = tema.color("primary");
        let aviso = tema.color("warning");
        let cabecalho = superficie.lerp(texto, 0.86);
        let r = ctx.rect;
        canvas.fill_rect(r, 0.0, &Brush::Solid(fundo));
        canvas.save();
        canvas.clip_rect(r);

        // Pontos da grade (só com zoom suficiente)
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
        let (vx0, vy0) = self.no_diagrama(0.0, 0.0);
        let (vx1, vy1) = self.no_diagrama(r.width, r.height);
        let visivel = |c: &Caixa| {
            c.x + c.largura >= vx0 - 40.0
                && c.x <= vx1 + 40.0
                && c.y + c.altura >= vy0 - 40.0
                && c.y <= vy1 + 40.0
        };
        let destaque = self.selecionada.as_deref();
        let relacionadas = cena::relacionadas(&self.ligacoes, destaque);
        let encontrados = self.encontrados();
        let mostra_texto = self.zoom >= 0.35;

        // Ligações
        for l in &self.ligacoes {
            let Some(rota) = cena::rota(&self.diagrama, l, &self.ligacoes) else {
                continue;
            };
            let realce = destaque.is_some_and(|d| l.de == d || l.para == d);
            let base = if l.inferida {
                hex(cena::cor::INFERIDA)
            } else {
                apagado
            };
            let cor = if realce {
                primaria
            } else if destaque.is_some() {
                com_alfa(base, 0.22)
            } else {
                base
            };
            let mut traco = Stroke::new(cor, if realce { 2.2 } else { 1.3 } / self.zoom.max(0.6));
            if l.inferida {
                traco.dash = Some(vec![6.0, 4.0]);
            }
            let ((c1x, c1y), (c2x, c2y)) = rota.controles();
            let mut caminho = Path::new();
            caminho
                .move_to(rota.inicio.0, rota.inicio.1)
                .cubic_to(c1x, c1y, c2x, c2y, rota.fim.0, rota.fim.1);
            canvas.stroke_path(&caminho, &traco);
            let card = self.diagrama.cardinalidade(l);
            let simples = Stroke::new(cor, 1.3 / self.zoom.max(0.6));
            for (ponto, lado, muitos, zero) in [
                (rota.inicio, rota.lado_inicio, !card.um_para_um, false),
                (rota.fim, rota.lado_fim, false, card.opcional),
            ] {
                let (tracos, circulo) = cena::marcador(ponto, lado, muitos, zero);
                for ((x1, y1), (x2, y2)) in tracos {
                    canvas.draw_line(PointF::new(x1, y1), PointF::new(x2, y2), &simples);
                }
                if let Some((cx, cy)) = circulo {
                    let oval = RectF::new(cx - 4.0, cy - 4.0, 8.0, 8.0);
                    canvas.fill_ellipse(oval, &Brush::Solid(fundo));
                    canvas.stroke_ellipse(oval, &simples);
                }
            }
        }

        // Cards
        let mut estilo = ctx.text_style();
        estilo.v_align = TextAlign::Center;
        estilo.trimming = aylis::core::text::Trimming::Character;
        for t in self.diagrama.tabelas.iter().filter(|t| !t.oculta) {
            let c = self.caixa_de(t);
            if !visivel(&c) {
                continue;
            }
            let id = t.id();
            let e_destaque = destaque == Some(id.as_str());
            let ligada = relacionadas.contains(&id);
            let achado = encontrados.contains(&id);
            let opaco = destaque.is_none() || e_destaque || ligada;
            canvas.save_layer(if opaco { 1.0 } else { 0.35 });
            let caixa = RectF::new(c.x, c.y, c.largura, c.altura);
            canvas.draw_shadow(
                caixa,
                8.0,
                &Shadow::new(com_alfa(Color::BLACK, 0.12), 10.0, 0.0, 3.0),
            );
            canvas.fill_rect(caixa, 8.0, &Brush::Solid(superficie));
            let cor_borda = if e_destaque {
                primaria
            } else if achado {
                aviso
            } else if ligada {
                com_alfa(primaria, 0.6)
            } else {
                borda
            };
            canvas.stroke_rect(
                caixa,
                8.0,
                &Stroke::new(cor_borda, if e_destaque || achado { 2.5 } else { 1.0 }),
            );
            // Título
            canvas.save();
            canvas.clip_rect(RectF::new(c.x, c.y, c.largura, TITULO));
            canvas.fill_rect(
                caixa,
                8.0,
                &Brush::Solid(if t.view {
                    cabecalho.lerp(superficie, 0.3)
                } else {
                    cabecalho
                }),
            );
            canvas.restore();
            if mostra_texto {
                estilo.font = ctx.font(13.0);
                estilo.font.weight = FontWeight::SemiBold;
                estilo.color = superficie;
                estilo.h_align = TextAlign::Leading;
                let titulo = layout::titulo(t, self.diagrama.opcoes.mostrar_schema);
                let rotulo = if t.view {
                    format!("{titulo}  (view)")
                } else {
                    titulo
                };
                canvas.draw_text(
                    &rotulo,
                    RectF::new(c.x + 12.0, c.y, c.largura - 24.0, TITULO),
                    &estilo,
                );
            }
            // Campos
            let colunas = layout::colunas_visiveis(t, &self.ligacoes);
            for (i, col) in colunas.iter().enumerate() {
                let y = c.y + TITULO + i as f32 * LINHA;
                if i % 2 == 1 {
                    canvas.fill_rect(
                        RectF::new(c.x + 1.0, y, c.largura - 2.0, LINHA),
                        0.0,
                        &Brush::Solid(com_alfa(borda, 0.25)),
                    );
                }
                if !mostra_texto {
                    let barra = if col.pk {
                        aviso
                    } else {
                        com_alfa(apagado, 0.5)
                    };
                    canvas.fill_rect(
                        RectF::new(
                            c.x + 10.0,
                            y + 8.0,
                            (col.nome.len() as f32 * 6.0).min(c.largura - 20.0),
                            6.0,
                        ),
                        2.0,
                        &Brush::Solid(barra),
                    );
                    continue;
                }
                let fk = self
                    .ligacoes
                    .iter()
                    .find(|l| l.de == id && l.de_colunas.contains(&col.nome));
                let (sigla, cor_sigla) = match (col.pk, fk) {
                    (true, _) => ("PK", aviso),
                    (false, Some(l)) if l.inferida => ("FK", hex(cena::cor::INFERIDA)),
                    (false, Some(_)) => ("FK", primaria),
                    _ if col.unico => ("UQ", apagado),
                    _ => ("", apagado),
                };
                if !sigla.is_empty() {
                    estilo.font = ctx.font(9.0);
                    estilo.font.weight = FontWeight::Bold;
                    estilo.color = cor_sigla;
                    estilo.h_align = TextAlign::Leading;
                    canvas.draw_text(sigla, RectF::new(c.x + 9.0, y, 22.0, LINHA), &estilo);
                }
                estilo.font = ctx.font(12.0);
                estilo.font.weight = if col.pk {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Normal
                };
                estilo.color = texto;
                estilo.h_align = TextAlign::Leading;
                canvas.draw_text(
                    &col.nome,
                    RectF::new(c.x + 32.0, y, c.largura * 0.55, LINHA),
                    &estilo,
                );
                estilo.font = ctx.font(11.0);
                estilo.font.weight = FontWeight::Normal;
                estilo.color = apagado;
                estilo.h_align = TextAlign::Trailing;
                let tipo = format!(
                    "{}{}",
                    cena::abreviar(&col.tipo, 26),
                    if col.nulo { "?" } else { "" }
                );
                canvas.draw_text(
                    &tipo,
                    RectF::new(c.x + c.largura * 0.45, y, c.largura * 0.55 - 10.0, LINHA),
                    &estilo,
                );
            }
            let escondidos = t.colunas.len() - colunas.len();
            if escondidos > 0 && mostra_texto {
                let y = c.y + TITULO + colunas.len() as f32 * LINHA;
                estilo.font = ctx.font(11.0);
                estilo.font.italic = true;
                estilo.color = apagado;
                estilo.h_align = TextAlign::Leading;
                canvas.draw_text(
                    &format!("+ {escondidos} campo(s) oculto(s)"),
                    RectF::new(c.x + 32.0, y, c.largura - 40.0, LINHA),
                    &estilo,
                );
                estilo.font.italic = false;
            }
            canvas.restore();
        }
        canvas.restore();

        // Minimapa
        *self.area_minimapa.borrow_mut() = None;
        if self.tamanho_minimapa(r.width, r.height).is_some() {
            let limites = layout::limites(&self.diagrama);
            let escala =
                (Self::MINIMAPA.0 / limites.largura).min(Self::MINIMAPA.1 / limites.altura);
            let (w, h) = (limites.largura * escala, limites.altura * escala);
            let area = RectF::new(r.width - w - 16.0, r.height - h - 16.0, w, h);
            let moldura = RectF::new(area.x - 6.0, area.y - 6.0, w + 12.0, h + 12.0);
            canvas.draw_shadow(
                moldura,
                6.0,
                &Shadow::new(com_alfa(Color::BLACK, 0.15), 8.0, 0.0, 2.0),
            );
            canvas.fill_rect(moldura, 6.0, &Brush::Solid(superficie));
            canvas.stroke_rect(moldura, 6.0, &Stroke::new(borda, 1.0));
            for t in self.diagrama.tabelas.iter().filter(|t| !t.oculta) {
                let c = self.caixa_de(t);
                let id = t.id();
                let cor = if destaque == Some(id.as_str()) {
                    primaria
                } else if encontrados.contains(&id) {
                    aviso
                } else {
                    com_alfa(apagado, 0.55)
                };
                canvas.fill_rect(
                    RectF::new(
                        area.x + (c.x - limites.x) * escala,
                        area.y + (c.y - limites.y) * escala,
                        (c.largura * escala).max(2.0),
                        (c.altura * escala).max(2.0),
                    ),
                    1.0,
                    &Brush::Solid(cor),
                );
            }
            let vista = RectF::new(
                area.x + (vx0 - limites.x) * escala,
                area.y + (vy0 - limites.y) * escala,
                (vx1 - vx0) * escala,
                (vy1 - vy0) * escala,
            );
            canvas.save();
            canvas.clip_rect(moldura);
            canvas.fill_rect(vista, 2.0, &Brush::Solid(com_alfa(primaria, 0.10)));
            canvas.stroke_rect(vista, 2.0, &Stroke::new(primaria, 1.5));
            canvas.restore();
            *self.area_minimapa.borrow_mut() = Some((area, limites, escala));
        }

        if ctx.state.focused {
            canvas.stroke_rect(
                r,
                0.0,
                &Stroke::new(com_alfa(tema.color("focus_ring"), 0.6), 1.0),
            );
        }
        canvas.restore();
    }

    // Aperta num card (arrasta o card), no minimapa (move a vista) ou no fundo (move a vista)
    fn pointer_down(&mut self, ctx: &mut EventCtx<'_>, e: &PointerEvent) {
        let (px, py) = (e.position.x, e.position.y);
        let minimapa = *self.area_minimapa.borrow();
        if let Some((area, _, _)) = minimapa
            && area.inflate(6.0).contains(PointF::new(px, py))
        {
            self.arrasto = Arrasto::Minimapa;
            self.ir_para_minimapa(px, py);
            ctx.repaint();
            return;
        }
        let (x, y) = self.no_diagrama(px, py);
        if e.button == PointerButton::Primary
            && let Some(id) = self.tabela_em(x, y)
        {
            if e.click_count >= 2 {
                ctx.fire("on_open", EventArgs::Text(id));
                return;
            }
            let origem = self
                .diagrama
                .tabela(&id)
                .map(|t| (t.x, t.y))
                .unwrap_or_default();
            // O card arrastado vai para cima dos outros
            if let Some(i) = self.diagrama.tabelas.iter().position(|t| t.id() == id) {
                let t = self.diagrama.tabelas.remove(i);
                self.diagrama.tabelas.push(t);
            }
            if self.selecionada.as_deref() != Some(id.as_str()) {
                self.selecionada = Some(id.clone());
                ctx.fire("on_select", EventArgs::Text(id.clone()));
            }
            self.arrasto = Arrasto::Card {
                id,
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

    // Move o card ou a vista
    fn pointer_move(&mut self, ctx: &mut EventCtx<'_>, e: &PointerEvent) {
        let (px, py) = (e.position.x, e.position.y);
        match self.arrasto.clone() {
            Arrasto::Card {
                id, origem, aperto, ..
            } => {
                let (x, y) = self.no_diagrama(px, py);
                // Encaixa na grade de 8 (cards alinhados sem esforço)
                let nx = ((origem.0 + x - aperto.0) / 8.0).round() * 8.0;
                let ny = ((origem.1 + y - aperto.1) / 8.0).round() * 8.0;
                if let Some(t) = self.diagrama.tabela_mut(&id)
                    && (t.x, t.y) != (nx, ny)
                {
                    t.x = nx;
                    t.y = ny;
                    self.arrasto = Arrasto::Card {
                        id,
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
            Arrasto::Minimapa => {
                self.ir_para_minimapa(px, py);
                ctx.repaint();
            }
            Arrasto::Nenhum => {
                let (x, y) = self.no_diagrama(px, py);
                let cursor = if self.tabela_em(x, y).is_some() {
                    CursorShape::Pointer
                } else {
                    CursorShape::Default
                };
                self.base.set_cursor(cursor);
            }
        }
    }

    // Solta: card movido avisa a tela (salvar o layout); clique no fundo tira a seleção
    fn pointer_up(&mut self, ctx: &mut EventCtx<'_>, e: &PointerEvent) {
        match std::mem::take(&mut self.arrasto) {
            Arrasto::Card {
                id, moveu: true, ..
            } => ctx.fire("on_moved", EventArgs::Text(id)),
            Arrasto::Vista { aperto, .. } => {
                let parado =
                    (e.position.x - aperto.0).abs() < 3.0 && (e.position.y - aperto.1).abs() < 3.0;
                if parado && self.selecionada.is_some() {
                    self.selecionada = None;
                    ctx.fire("on_select", EventArgs::Text(String::new()));
                    ctx.repaint();
                }
            }
            _ => {}
        }
    }

    // O arrasto foi cancelado: o card volta para onde estava
    fn pointer_cancel(&mut self, ctx: &mut EventCtx<'_>) {
        if let Arrasto::Card { id, origem, .. } = std::mem::take(&mut self.arrasto) {
            if let Some(t) = self.diagrama.tabela_mut(&id) {
                t.x = origem.0;
                t.y = origem.1;
            }
            ctx.repaint();
        }
    }

    // Roda: zoom no ponteiro; Shift: rola na horizontal
    fn wheel(&mut self, ctx: &mut EventCtx<'_>, e: &WheelEvent) {
        if e.touch && !e.modifiers.ctrl {
            self.desloc = (self.desloc.0 + e.delta.x, self.desloc.1 + e.delta.y);
        } else if e.modifiers.shift {
            self.desloc.0 += e.delta.y;
        } else {
            let fator = (1.0 + e.delta.y.clamp(-120.0, 120.0) / 400.0).clamp(0.7, 1.4);
            self.zoom_em(fator, (e.position.x, e.position.y));
            ctx.fire(
                "on_zoom",
                EventArgs::Value(PropValue::Float(self.zoom as f64)),
            );
        }
        ctx.set_handled();
        ctx.repaint();
    }

    // Teclado: +/- zoom, 0 enquadra, Esc tira a seleção, setas movem a vista
    fn key_down(&mut self, ctx: &mut EventCtx<'_>, e: &KeyEvent) {
        match e.key {
            Key::Char('+') | Key::Char('=') => self.aproximar(1.2),
            Key::Char('-') => self.aproximar(1.0 / 1.2),
            Key::Char('0') => self.enquadrar(),
            Key::Escape if self.selecionada.is_some() => {
                self.selecionada = None;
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
// #endregion

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::banco::modelo::{Coluna, Tabela};

    #[test]
    fn enquadrar_deixa_o_canto_do_minimapa_livre() {
        // Uma grade de tabelas com o formato da área: sem a reserva, a do canto de baixo à
        // direita ficaria por baixo do minimapa
        let mut d = Diagrama::default();
        for i in 0..4 {
            for j in 0..3 {
                d.tabelas.push(Tabela {
                    nome: format!("t{i}{j}"),
                    x: i as f32 * 300.0,
                    y: j as f32 * 260.0,
                    colunas: vec![Coluna {
                        nome: "id".into(),
                        tipo: "int".into(),
                        ..Default::default()
                    }],
                    ..Default::default()
                });
            }
        }
        let mut er = DiagramaEr::default();
        er.definir(d);
        er.enquadrar();
        let b = er.base.bounds();
        let (w, h) = er
            .tamanho_minimapa(b.width, b.height)
            .expect("o minimapa aparece");
        let mini = (b.width - w, b.height - h);
        for t in er.diagrama.tabelas.clone() {
            let c = er.caixa_de(&t);
            let (x0, y0) = (c.x * er.zoom + er.desloc.0, c.y * er.zoom + er.desloc.1);
            let (x1, y1) = (x0 + c.largura * er.zoom, y0 + c.altura * er.zoom);
            assert!(
                x0 >= 0.0 && y0 >= 0.0 && x1 <= b.width && y1 <= b.height,
                "{} fora da área",
                t.nome
            );
            assert!(
                x1 <= mini.0 || y1 <= mini.1,
                "{} fica por baixo do minimapa",
                t.nome
            );
        }
        // Sem minimapa, a área inteira
        er.minimapa = false;
        let antes = er.zoom;
        er.enquadrar();
        assert!(er.zoom >= antes);
    }
}
