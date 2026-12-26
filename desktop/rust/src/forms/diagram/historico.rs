//! A navegação da tela: cada lugar aberto (visão geral, pasta, arquivo) tem o próprio grafo,
//! guardado no histórico. Voltar só mostra o grafo anterior de novo, com o zoom e a posição
//! de quando saiu dele.
//!
//! O filtro é da tela, não do lugar: o texto do campo vale para qualquer nível aberto (ao
//! voltar, avançar ou descer, o mesmo filtro é aplicado ao grafo mostrado), até ser apagado
//! ou um projeto novo ser aberto. A trilha volta no histórico até o lugar clicado (como
//! apertar Voltar várias vezes): o caminho à frente continua no Avançar.

use aylis::prelude::handles::Handle;
#[allow(unused_imports)]
use aylis::prelude::*;

use crate::compartilhado::arquivos::pasta_de;
use crate::generated::{FrmDiagram, GraphCable, GraphNode, NodeGraph};
use crate::modulos::diagram::analise;
use crate::modulos::diagram::grafo::{self, Alvo, Diagrama, TipoNo};
use crate::modulos::diagram::navegacao::{self, Local};

// #region Nível
/// O que a tela guarda de cada lugar visitado.
#[derive(Debug)]
pub struct Nivel {
    /// O grafo do lugar (a visão geral usa o `grfDiagrama` do form; os outros são criados).
    pub grafo: NodeGraph,
    /// O que foi desenhado (sem o filtro), para filtrar e exportar.
    pub visao: Diagrama,
    /// O filtro já aplicado neste grafo (o da tela é aplicado ao mostrar o lugar).
    pub filtro: String,
}
// #endregion

#[allow(non_snake_case)]
impl FrmDiagram {
    // #region Ir e voltar
    // Projeto novo (ou erro): solta os grafos criados e abre a visão geral, se houver projeto
    pub(super) fn recomecar(&mut self, ui: &mut Ui) {
        for nivel in self.data.historico.limpar() {
            self.soltar(ui, nivel);
        }
        self.edtFiltro.set_text(ui, "");
        if self.data.projeto.is_some() {
            self.ir_para(ui, Local::Geral);
        } else {
            self.atualizar_navegacao(ui);
        }
    }

    // Abre um lugar: se ele está logo atrás no histórico (a trilha), volta até ele; senão, novo
    pub(super) fn ir_para(&mut self, ui: &mut Ui, local: Local) {
        if self.data.historico.atual().is_some_and(|(l, _)| *l == local) {
            return;
        }
        if self.data.historico.voltar_para(&local) {
            self.mostrar_atual(ui);
            return;
        }
        let Some(projeto) = self.data.projeto.as_ref() else { return };
        let visao = match &local {
            Local::Geral => grafo::visao_pastas(projeto),
            Local::Pasta(p) => grafo::visao_arquivos(projeto, p),
            Local::Arquivo(a) => grafo::visao_arquivo(projeto, a),
        };
        // A visão geral é sempre a primeira e usa o grafo do form
        let grafo = if self.data.historico.atual().is_none() {
            if !self.data.raiz_ouvida {
                self.data.raiz_ouvida = true;
                ouvir_tamanho(ui, self.form.id(), self.grfDiagrama.id());
            }
            Some(self.grfDiagrama)
        } else {
            self.criar_grafo(ui)
        };
        let Some(grafo) = grafo else { return };
        let nivel = Nivel { grafo, visao, filtro: String::new() };
        for antigo in self.data.historico.ir(local, nivel) {
            self.soltar(ui, antigo);
        }
        if let Some((_, nivel)) = self.data.historico.atual() {
            self.pintar(ui, nivel.grafo, &nivel.visao);
        }
        self.mostrar_atual(ui);
    }

    // Volta um lugar (false: não havia para onde)
    pub(super) fn voltar(&mut self, ui: &mut Ui) -> bool {
        let voltou = self.data.historico.voltar();
        if voltou {
            self.mostrar_atual(ui);
        }
        voltou
    }

    // Avança um lugar (false: não havia para onde)
    pub(super) fn avancar(&mut self, ui: &mut Ui) -> bool {
        let avancou = self.data.historico.avancar();
        if avancou {
            self.mostrar_atual(ui);
        }
        avancou
    }

    // O lugar aberto agora
    pub(super) fn local_atual(&self) -> Local {
        self.data.historico.atual().map_or(Local::Geral, |(l, _)| l.clone())
    }

    // Clique num nó: pasta abre a pasta; arquivo abre a visão dele (fora da pasta aberta, a pasta dele)
    pub(super) fn clicou_no(&mut self, ui: &mut Ui, id: &str) {
        let local = match (grafo::alvo_do_no(id), self.local_atual()) {
            (Some(Alvo::Pasta(p)), _) => Local::Pasta(p),
            (Some(Alvo::Arquivo(a)), Local::Pasta(aberta)) if pasta_de(&a) != aberta => Local::Pasta(pasta_de(&a).to_string()),
            (Some(Alvo::Arquivo(a)), _) => Local::Arquivo(a),
            (None, _) => return,
        };
        self.ir_para(ui, local);
    }

    // Aplica o filtro da tela no grafo do lugar atual
    pub(super) fn filtrar(&mut self, ui: &mut Ui, texto: String) {
        let Some((_, nivel)) = self.data.historico.atual_mut() else { return };
        let mudou = nivel.filtro != texto;
        nivel.filtro = texto.clone();
        let (grafo, filtrado, total) = (nivel.grafo, analise::filtrar(&nivel.visao, &texto), nivel.visao.nos.len());
        if mudou {
            self.pintar(ui, grafo, &filtrado);
        }
        if !texto.trim().is_empty() {
            self.lblDetalhes.set_text(ui, format!("Filtro: {} de {total} nós", filtrado.nos.len()));
        }
        // Filtro sem resultado: o estado vazio explica, em vez do canvas em branco; sem nós
        // não há o que exportar
        let vazio = filtrado.nos.is_empty() && !texto.trim().is_empty();
        // A trilha continua à mostra (dá para voltar), e o botão limpa o filtro
        if vazio {
            let explica = format!("Nada com \"{}\" entre os {total} nós deste nível. Mude o filtro ou limpe para ver o diagrama todo.", texto.trim());
            self.estFiltroVazio.set_text(ui, explica);
        }
        self.estFiltroVazio.set_visible(ui, vazio);
        let _ = ui.set_prop(grafo.id(), "visible", !vazio);
        self.btnPng.set_enabled(ui, !vazio);
        self.btnSvg.set_enabled(ui, !vazio);
    }
    // #endregion

    // #region Teclado e QA nos nós
    // O grafo à mostra
    pub(super) fn grafo_atual(&self) -> Option<ComponentId> {
        self.data.historico.atual().map(|(_, n)| n.grafo.id())
    }

    // Os nós do grafo à mostra, na ordem de leitura (de cima para baixo, da esquerda para a
    // direita): (id, título, subtítulo), e o índice do selecionado
    pub(super) fn nos_em_ordem(&self, ui: &Ui) -> (Vec<(String, String, String)>, Option<usize>) {
        let Some(g) = self.grafo_atual().and_then(|id| ui.get::<aylis::controls::NodeGraph>(id)) else { return (Vec::new(), None) };
        let mut nos: Vec<&aylis::controls::GraphNode> = g.nodes().iter().collect();
        nos.sort_by(|a, b| (a.position.y, a.position.x).partial_cmp(&(b.position.y, b.position.x)).unwrap_or(std::cmp::Ordering::Equal));
        let selecionado = match g.selection() {
            aylis::controls::GraphSelection::Node(id) => nos.iter().position(|n| &n.id == id),
            _ => None,
        };
        (nos.into_iter().map(|n| (n.id.clone(), n.title.clone(), n.subtitle.clone())).collect(), selecionado)
    }

    // Seleciona um nó do grafo à mostra e diz qual é (o leitor de tela lê o detalhe)
    pub(super) fn selecionar_no(&mut self, ui: &mut Ui, id: &str) -> bool {
        let Some(grafo) = self.grafo_atual() else { return false };
        let (nos, _) = self.nos_em_ordem(ui);
        let Some(i) = nos.iter().position(|n| n.0 == id) else { return false };
        if let Some(g) = ui.get_mut::<aylis::controls::NodeGraph>(grafo) {
            g.select(aylis::controls::GraphSelection::Node(id.to_string()));
        }
        trazer_para_a_vista(ui, grafo, id);
        ui.invalidate();
        let (_, titulo, subtitulo) = &nos[i];
        let extra = if subtitulo.is_empty() { String::new() } else { format!(" ({subtitulo})") };
        self.lblDetalhes.set_text(ui, format!("Nó {} de {}: {titulo}{extra} · Enter abre", i + 1, nos.len()));
        // O painel de detalhes acompanha o nó selecionado (como o clique mostraria)
        if let Some(projeto) = self.data.projeto.as_ref() {
            let texto = match grafo::alvo_do_no(id) {
                Some(grafo::Alvo::Pasta(p)) => grafo::detalhes_pasta(projeto, &p),
                Some(grafo::Alvo::Arquivo(a)) => grafo::detalhes_arquivo(projeto, &a),
                None => String::new(),
            };
            self.memDetalhes.set_text(ui, texto);
        }
        true
    }

    // Setas andam pelos nós (passo +1/-1; Home/End: as pontas)
    pub(super) fn andar_nos(&mut self, ui: &mut Ui, passo: i64) -> bool {
        let (nos, atual) = self.nos_em_ordem(ui);
        if nos.is_empty() {
            return false;
        }
        let ultimo = nos.len() as i64 - 1;
        let novo = match (atual, passo) {
            (_, i64::MIN) => 0,
            (_, i64::MAX) => ultimo,
            (None, p) if p < 0 => ultimo,
            (None, _) => 0,
            (Some(i), p) => (i as i64 + p).clamp(0, ultimo),
        } as usize;
        let id = nos[novo].0.clone();
        self.selecionar_no(ui, &id)
    }

    // Enter: abre o nó selecionado (como o clique)
    pub(super) fn abrir_selecionado(&mut self, ui: &mut Ui) -> bool {
        let (nos, atual) = self.nos_em_ordem(ui);
        let Some(i) = atual else { return false };
        let id = nos[i].0.clone();
        self.clicou_no(ui, &id);
        true
    }

    // Para o MCP de QA: o lugar aberto e os nós à mostra
    pub fn qa_nos(&self, ui: &Ui) -> serde_json::Value {
        let (nos, selecionado) = self.nos_em_ordem(ui);
        let local = match self.local_atual() {
            Local::Geral => "geral".to_string(),
            Local::Pasta(p) => format!("pasta:{p}"),
            Local::Arquivo(a) => format!("arquivo:{a}"),
        };
        serde_json::json!({
            "local": local,
            "pode_voltar": self.data.historico.pode_voltar(),
            "pode_avancar": self.data.historico.pode_avancar(),
            "selecionado": selecionado.map(|i| nos[i].0.clone()),
            "nos": nos.iter().map(|(id, titulo, sub)| serde_json::json!({ "id": id, "titulo": titulo, "subtitulo": sub })).collect::<Vec<_>>(),
        })
    }

    // Para o MCP de QA: abre o nó pelo id (como o clique) e devolve o lugar novo
    pub fn qa_abrir_no(&mut self, ui: &mut Ui, id: &str) -> Result<serde_json::Value, String> {
        let (nos, _) = self.nos_em_ordem(ui);
        if !nos.iter().any(|n| n.0 == id) {
            return Err(format!("o nó \"{id}\" não está no grafo à mostra (veja qa_nos)."));
        }
        self.clicou_no(ui, id);
        Ok(self.qa_nos(ui))
    }
    // #endregion

    // #region Mostrar o lugar
    // Mostra só o grafo do lugar atual e acerta filtro, detalhes, trilha e botões
    fn mostrar_atual(&mut self, ui: &mut Ui) {
        let Some((local, nivel)) = self.data.historico.atual() else { return };
        let (local, grafo) = (local.clone(), nivel.grafo);
        let grafos: Vec<NodeGraph> = self.data.historico.guardados().map(|n| n.grafo).collect();
        for g in grafos {
            let _ = ui.set_prop(g.id(), "visible", g == grafo);
        }
        if let Some(projeto) = self.data.projeto.as_ref() {
            let (titulo, texto) = match &local {
                Local::Geral => ("Raiz do projeto", format!("{}\n{}", analise::resumo(projeto), grafo::detalhes_pasta(projeto, "."))),
                Local::Pasta(p) => ("Pasta", grafo::detalhes_pasta(projeto, p)),
                Local::Arquivo(a) => ("Arquivo", grafo::detalhes_arquivo(projeto, a)),
            };
            self.lblDetalhes.set_text(ui, titulo);
            self.memDetalhes.set_text(ui, texto);
        }
        let filtro = self.edtFiltro.text(ui);
        self.filtrar(ui, filtro);
        // O foco no grafo: as teclas de navegação (Backspace, Alt+←/→) já valem
        ui.set_focus(grafo.id());
        self.atualizar_navegacao(ui);
    }

    // Botões Voltar/Avançar/Visão geral e a trilha clicável
    fn atualizar_navegacao(&mut self, ui: &mut Ui) {
        let historico = &self.data.historico;
        let (voltar, avancar) = (historico.pode_voltar(), historico.pode_avancar());
        let na_raiz = historico.atual().is_none_or(|(l, _)| *l == Local::Geral);
        self.btnVoltar.set_enabled(ui, voltar);
        self.btnAvancar.set_enabled(ui, avancar);
        self.btnVisaoGeral.set_enabled(ui, !na_raiz);
        let antigos = std::mem::take(&mut self.data.trilha);
        ui.free_many(&antigos);
        let Some(projeto) = self.data.projeto.as_ref() else { return };
        let itens = navegacao::trilha(&self.local_atual(), &projeto.nome);
        let painel = self.pnlTrilha.id();
        let dono = self.form.id();
        let ultimo = itens.len() - 1;
        for (i, (rotulo, local)) in itens.into_iter().enumerate() {
            if i > 0 {
                if let Ok(sep) = ui.create("Label", Some(painel)) {
                    let _ = ui.set_prop(sep, "text", "›");
                    let _ = ui.set_prop(sep, "width", 14.0);
                    let _ = ui.set_prop(sep, "height", 30.0);
                    self.data.trilha.push(sep);
                }
            }
            let Ok(botao) = ui.create("Button", Some(painel)) else { continue };
            let largura = (rotulo.chars().count() as f64 * 7.6 + 28.0).clamp(48.0, 420.0);
            let _ = ui.set_prop(botao, "text", rotulo.as_str());
            let _ = ui.set_prop(botao, "name", format!("btnTrilha{i}").as_str());
            let _ = ui.set_prop(botao, "width", largura);
            let _ = ui.set_prop(botao, "height", 30.0);
            let _ = ui.set_prop(botao, "style", if i == ultimo { "secondary" } else { "ghost" });
            let _ = ui.set_prop(botao, "enabled", i != ultimo);
            ui.on(botao, "on_click", move |ui, _, _| {
                let local = local.clone();
                ui.with_form::<FrmDiagram>(dono, move |form, ui| form.ir_para(ui, local));
            });
            self.data.trilha.push(botao);
        }
    }
    // #endregion

    // #region Grafos
    // Cria o grafo de um lugar novo (no mesmo painel, com o mesmo clique)
    fn criar_grafo(&mut self, ui: &mut Ui) -> Option<NodeGraph> {
        let id = ui.create("NodeGraph", Some(self.pnlGrafos.id())).ok()?;
        let _ = ui.set_prop(id, "align", "client");
        let dono = self.form.id();
        ouvir_tamanho(ui, dono, id);
        ui.on(id, "on_node_click", move |ui, _, args| {
            let no = args.text().unwrap_or_default().to_string();
            ui.with_form::<FrmDiagram>(dono, move |form, ui| form.clicou_no(ui, &no));
        });
        Some(NodeGraph { id })
    }

    // Solta o grafo de um lugar que saiu do histórico (o do form fica, vazio)
    fn soltar(&mut self, ui: &mut Ui, nivel: Nivel) {
        if nivel.grafo == self.grfDiagrama {
            let _ = ui.set_prop(nivel.grafo.id(), "visible", true);
        } else {
            ui.free(nivel.grafo.id());
        }
    }

    // Passa o diagrama para o grafo (nós em ciclo em vermelho)
    pub(super) fn pintar(&self, ui: &mut Ui, grafo: NodeGraph, diagrama: &Diagrama) {
        let nos: Vec<GraphNode> = diagrama
            .nos
            .iter()
            .map(|no| {
                let em_ciclo = self.data.em_ciclo.contains(&no.id);
                GraphNode {
                    id: no.id.clone(),
                    title: no.titulo.clone(),
                    subtitle: match (em_ciclo, no.subtitulo.is_empty()) {
                        (true, true) => "em ciclo".into(),
                        (true, false) => format!("{} · em ciclo", no.subtitulo),
                        _ => no.subtitulo.clone(),
                    },
                    icon: match no.tipo {
                        TipoNo::Pasta => "material:folder".into(),
                        TipoNo::Arquivo | TipoNo::Externo => "material:description".into(),
                    },
                    color: Color::from_hex(match no.tipo {
                        _ if em_ciclo => "#EF4444",
                        TipoNo::Pasta => "#3B82F6",
                        TipoNo::Arquivo => "#10B981",
                        TipoNo::Externo => "#9CA3AF",
                    }),
                    x: no.x,
                    y: no.y,
                    width: Some(280.0),
                    ..GraphNode::default()
                }
            })
            .collect();
        let cabos: Vec<GraphCable> = diagrama
            .ligacoes
            .iter()
            .enumerate()
            .map(|(i, l)| GraphCable {
                id: format!("c{i}"),
                from: l.de.clone(),
                to: l.para.clone(),
                label: if l.quantidade > 1 { l.quantidade.to_string() } else { String::new() },
                ..GraphCable::default()
            })
            .collect();
        grafo.set_cables(ui, &[]);
        grafo.set_nodes(ui, &nos);
        grafo.set_cables(ui, &cabos);
        enquadrar_longe_dos_botoes(ui, grafo.id());
        let mut pendentes = self.data.a_enquadrar.borrow_mut();
        if !pendentes.contains(&grafo.id()) {
            pendentes.push(grafo.id());
        }
    }

    // O grafo mudou de tamanho: o primeiro depois de repintado é enquadrado de novo (a pintura
    // pode ter vindo antes do layout, com o tamanho de nascença do controle)
    fn redimensionou(&mut self, ui: &mut Ui, grafo: ComponentId) {
        let estava = {
            let mut pendentes = self.data.a_enquadrar.borrow_mut();
            let antes = pendentes.len();
            pendentes.retain(|g| *g != grafo);
            pendentes.len() != antes
        };
        if estava {
            enquadrar_longe_dos_botoes(ui, grafo);
        }
    }
    // #endregion
}

// Liga o `on_resize` do grafo ao form
fn ouvir_tamanho(ui: &mut Ui, dono: ComponentId, grafo: ComponentId) {
    ui.on(grafo, "on_resize", move |ui, _, _| {
        ui.with_form::<FrmDiagram>(dono, move |form, ui| form.redimensionou(ui, grafo));
    });
}

// Enquadra os nós sem deixar a coluna da esquerda sob os botões de zoom: o `fit` do NodeGraph
// usa margem fixa de 40 px, e os botões ocupam até x = 42. Um gesto afasta a vista ancorado na
// borda direita, e a esquerda passa a começar depois dos botões (ver docs/bugs-aylis.md)
fn enquadrar_longe_dos_botoes(ui: &mut Ui, grafo: ComponentId) {
    const MARGEM: f32 = 40.0;
    const LIVRE: f32 = 54.0;
    let Some(area) = ui.absolute_rect(grafo) else { return };
    if area.width <= 2.0 * MARGEM + LIVRE || area.height <= 0.0 {
        return;
    }
    let Some(g) = ui.get_mut::<aylis::controls::NodeGraph>(grafo) else { return };
    if g.nodes().is_empty() {
        return;
    }
    g.fit();
    let fator = ((area.width - MARGEM - LIVRE) / (area.width - 2.0 * MARGEM)).min(1.0);
    let gesto = aylis::prelude::GestureEvent {
        center: aylis::prelude::PointF::new(area.x + area.width - MARGEM, area.y + area.height / 2.0),
        scale: 1.0,
        delta_scale: fator,
        ..Default::default()
    };
    let raiz = ui.root_of(grafo);
    ui.gesture(raiz, gesto);
}

// Centraliza o nó na vista, mantendo o zoom: o NodeGraph não expõe a posição da vista, então
// enquadra tudo (posição conhecida pela conta do `fit`), e um gesto leva o nó ao centro e
// volta ao zoom de antes
fn trazer_para_a_vista(ui: &mut Ui, grafo: ComponentId, id: &str) {
    let Some(area) = ui.absolute_rect(grafo) else { return };
    let Some(g) = ui.get_mut::<aylis::controls::NodeGraph>(grafo) else { return };
    let caixa = |n: &aylis::controls::GraphNode| (n.position.x, n.position.y, n.width, if n.level.is_some() { 84.0 } else { 72.0 });
    let Some(no) = g.nodes().iter().find(|n| n.id == id).map(caixa) else { return };
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for (x, y, w, h) in g.nodes().iter().map(caixa) {
        (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + w), y1.max(y + h));
    }
    let zoom_antes = g.zoom();
    g.fit();
    let z = g.zoom();
    let pan = (area.width / 2.0 - (x0 + x1) / 2.0 * z, area.height / 2.0 - (y0 + y1) / 2.0 * z);
    let na_tela = ((no.0 + no.2 / 2.0) * z + pan.0, (no.1 + no.3 / 2.0) * z + pan.1);
    let centro = (area.width / 2.0, area.height / 2.0);
    let gesto = aylis::prelude::GestureEvent {
        center: aylis::prelude::PointF::new(area.x + centro.0, area.y + centro.1),
        pan: aylis::prelude::PointF::new(centro.0 - na_tela.0, centro.1 - na_tela.1),
        scale: 1.0,
        delta_scale: zoom_antes / z,
        ..Default::default()
    };
    let raiz = ui.root_of(grafo);
    ui.gesture(raiz, gesto);
}
