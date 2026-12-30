//! Tela do Fluxos: projetos com tabelas, ações e fluxos num SQLite local; as visões (misto,
//! tabelas, fluxos e um fluxo só), o passo a passo das ações e dos fluxos, as propostas de
//! mudança (como está × como vai ficar) e o MCP para a IA propor.

#[allow(unused_imports)]
use aylis::prelude::*;

use crate::generated::FrmFluxos;
use crate::modulos::fluxos::canvas::{CanvasFluxos, Destaque};
use crate::modulos::fluxos::comparar;
use crate::modulos::fluxos::dados::{
    Banco, areas, auditoria, config, fluxos, layout, projetos, propostas, tabelas,
};
use crate::modulos::fluxos::modelo::{
    Acao, Area, EstadoProposta, Fluxo, Mudanca, Projeto, ProjetoCompleto, Proposta, Tabela, Visao,
};
use crate::modulos::fluxos::{importar, importar_json, seed, texto, visoes};

// #region Estado
/// O que o passo a passo está percorrendo.
#[derive(Clone, Debug, PartialEq)]
enum Roteiro {
    Acao(i64),
    Fluxo(i64),
}

/// Um passo: o nó que pulsa, o destaque nas tabelas e o texto do painel.
#[derive(Clone, Debug)]
struct Passo {
    no: Option<String>,
    destaque: Destaque,
    texto: String,
}

/// O que a confirmação vai fazer.
#[derive(Clone, Debug)]
enum Confirmar {
    ApagarProjeto(i64),
    ApagarTabela(String),
    ApagarAcao(i64),
    ApagarFluxo(i64),
    Aceitar(i64),
    Recusar(i64),
    Exemplo,
    ApagarArea(i64),
}

/// Uma linha da lista de tabelas por área.
#[derive(Clone, Debug, PartialEq)]
enum LinhaTabelas {
    /// O cabeçalho de uma área (pelo nome; vazio: "Sem área").
    Area(String),
    Tabela(String),
}

/// O estado do form.
#[derive(Default)]
pub struct Data {
    banco: Option<Banco>,
    /// O último aviso, que o resumo do diagrama mantém na frente.
    aviso: Option<String>,
    projetos: Vec<Projeto>,
    projeto: Option<ProjetoCompleto>,
    /// As visões na ordem do `cmbVisao`.
    visoes: Vec<Visao>,
    canvas: Option<ComponentId>,
    canvas_depois: Option<ComponentId>,
    /// Os ids na ordem das listas.
    acoes: Vec<i64>,
    fluxos: Vec<i64>,
    propostas: Vec<Proposta>,
    /// A tabela no editor (`None`: nova).
    tabela: Option<i64>,
    acao: Option<i64>,
    fluxo: Option<i64>,
    proposta: Option<i64>,
    /// A visão desenhada agora (o `on_change` do combo que chega depois não a refaz).
    visao_mostrada: Option<Visao>,
    roteiro: Option<Roteiro>,
    passos: Vec<Passo>,
    /// O passo mostrado (`None`: a ação inteira, antes do primeiro passo).
    passo: Option<usize>,
    /// A área no editor.
    area: Option<i64>,
    /// As linhas do `lstTabelas`, na ordem.
    linhas_tabelas: Vec<LinhaTabelas>,
    /// O filtro "mostrar só a área" (pelo nome) e os nomes na ordem do `cmbArea`.
    filtro: Option<String>,
    areas_filtro: Vec<String>,
    // As mães possíveis no editor (sem a própria área e as filhas dela)
    maes: Vec<String>,
    // O resultado da busca em foco (Enter anda)
    busca_i: i64,
    // A seleção da lista de tabelas vale (falso depois de remontar a lista)
    selecao_valida: bool,
}
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmFluxos {
    // #region Abertura
    // Na primeira vez: abre o SQLite, semeia o exemplo e cria os dois diagramas
    pub fn frmFluxos_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        if self.data.banco.is_some() {
            return;
        }
        let aberto = Banco::caminho_padrao().and_then(|c| Banco::abrir(&c));
        let banco = match aberto {
            Ok(b) => b,
            Err(e) => {
                self.avisar(ui, format!("Não foi possível abrir o banco do Fluxos: {e}"));
                return;
            }
        };
        if let Ok(db) = banco.db() {
            let _ = seed::semear_se_vazio(&db);
        }
        self.data.banco = Some(banco);
        self.data.canvas = self.criar_canvas(ui, self.pnlAntes.id, "dgrFluxos");
        self.data.canvas_depois = self.criar_canvas(ui, self.pnlDepois.id, "dgrDepois");
        self.preparar_qa(ui);
        self.carregar_projetos(ui, None);
        self.mostrar_mcp(ui);
        let dono = self.form.id;
        ui.on(self.form.id, "on_resize", move |ui, _, _| {
            ui.with_form::<FrmFluxos>(dono, move |form, ui| form.redimensionou(ui));
        });
        ui.on(self.tabLateral.id, "on_change", move |ui, _, _| {
            ui.with_form::<FrmFluxos>(dono, move |form, ui| form.trocou_aba(ui));
        });
    }

    // Saiu da aba Propostas: a comparação desliga (ela só faz sentido lá)
    fn trocou_aba(&mut self, ui: &mut Ui) {
        if self.tabLateral.tab_index(ui) != 2 && self.cmbComparar.item_index(ui) > 0 {
            self.cmbComparar.set_item_index(ui, 0);
            self.mostrar_visao(ui, false);
        }
    }

    // A janela mudou de tamanho: o painel lateral encolhe junto (o diagrama nunca fica com
    // menos de ~60% da largura)
    fn redimensionou(&mut self, ui: &mut Ui) {
        let Some(r) = ui.absolute_rect(self.form.id) else {
            return;
        };
        // As cinco abas (com a contagem de propostas) cabem a partir de ~390 px; numa janela
        // estreita o diagrama cede
        let largura = (r.width * 0.36).clamp(390.0, 440.0) as f64;
        if (self.pnlLateral.width(ui) - largura).abs() > 1.0 {
            self.pnlLateral.set_width(ui, largura);
        }
        // Vista enquadrada que ninguém mexeu: reenquadra no tamanho novo (depois do layout)
        let dono = self.form.id;
        ui.poster().post(move |ui| {
            ui.with_form::<FrmFluxos>(dono, |form, ui| {
                let refez = form
                    .com_canvas(ui, form.data.canvas, |c| {
                        if c.enquadrado {
                            c.enquadrar();
                        }
                        c.enquadrado
                    })
                    .unwrap_or(false);
                if refez {
                    form.zoom_mudou(ui, true);
                }
            });
        });
    }

    // O campo de QA aparece só com AURAFETCH_QA (os diálogos de nome leem dele)
    fn preparar_qa(&mut self, ui: &mut Ui) {
        let qa = std::env::var_os("AURAFETCH_QA").is_some();
        self.edtQa.set_visible(ui, qa);
    }

    // Cria um CanvasFluxos dentro do painel e liga seleção, arrasto e zoom
    fn criar_canvas(&mut self, ui: &mut Ui, pai: ComponentId, nome: &str) -> Option<ComponentId> {
        let Ok(id) = ui.create("CanvasFluxos", Some(pai)) else {
            self.avisar(ui, "Não foi possível criar o diagrama (o componente CanvasFluxos não está registrado).");
            return None;
        };
        let _ = ui.set_prop(id, "align", "client");
        let _ = ui.set_prop(id, "name", nome);
        let dono = self.form.id;
        let principal = nome == "dgrFluxos";
        ui.on(id, "on_select", move |ui, _, args| {
            let chave = args.text().unwrap_or_default().to_string();
            ui.with_form::<FrmFluxos>(dono, move |form, ui| {
                form.no_escolhido(ui, &chave, principal)
            });
        });
        ui.on(id, "on_moved", move |ui, _, args| {
            let chave = args.text().unwrap_or_default().to_string();
            if principal {
                ui.with_form::<FrmFluxos>(dono, move |form, ui| form.movido(ui, &chave));
            }
        });
        ui.on(id, "on_area", move |ui, _, args| {
            let pedido = args.text().unwrap_or_default().to_string();
            if principal {
                ui.with_form::<FrmFluxos>(dono, move |form, ui| form.pedido_de_area(ui, &pedido));
            }
        });
        ui.on(id, "on_zoom", move |ui, _, _| {
            ui.with_form::<FrmFluxos>(dono, move |form, ui| form.zoom_mudou(ui, principal));
        });
        Some(id)
    }

    // Mexe num diagrama e pede a repintura
    fn com_canvas<R>(
        &self,
        ui: &mut Ui,
        id: Option<ComponentId>,
        mudanca: impl FnOnce(&mut CanvasFluxos) -> R,
    ) -> Option<R> {
        let id = id?;
        let r = ui.get_mut::<CanvasFluxos>(id).map(mudanca);
        ui.damage(id);
        r
    }

    // Uma conexão do banco do Fluxos
    fn db(&self) -> Result<aylis::db::Db, String> {
        self.data
            .banco
            .as_ref()
            .ok_or("O banco do Fluxos não abriu.")?
            .db()
    }
    // #endregion

    // #region Projetos
    // Lê os projetos e escolhe um (o dado, o atual ou o primeiro)
    fn carregar_projetos(&mut self, ui: &mut Ui, escolher: Option<i64>) {
        let lidos = self.db().and_then(|db| projetos::listar(&db));
        let lista = match lidos {
            Ok(l) => l,
            Err(e) => return self.erro(ui, &e),
        };
        let atual = escolher.or_else(|| self.data.projeto.as_ref().map(|p| p.projeto.id));
        let nomes: Vec<String> = lista.iter().map(|p| p.nome.clone()).collect();
        self.cmbProjeto.set_items(ui, &nomes);
        let indice = atual
            .and_then(|id| lista.iter().position(|p| p.id == id))
            .or(if lista.is_empty() { None } else { Some(0) });
        self.data.projetos = lista;
        match indice {
            Some(i) => {
                self.cmbProjeto.set_item_index(ui, i as i64);
                let id = self.data.projetos[i].id;
                self.abrir_projeto(ui, id);
            }
            None => {
                self.data.projeto = None;
                self.cmbProjeto.set_item_index(ui, -1);
                self.com_canvas(ui, self.data.canvas, |c| c.definir(Default::default()));
                self.avisar(
                    ui,
                    "Nenhum projeto. Clique em Novo projeto (ou Recriar exemplo, na aba Importar).",
                );
                self.atualizar_listas(ui);
            }
        }
        let tem = self.data.projeto.is_some();
        self.btnRenomearProjeto.set_enabled(ui, tem);
        self.btnApagarProjeto.set_enabled(ui, tem);
        self.btnOrganizar.set_enabled(ui, tem);
        self.btnSalvarLayout.set_enabled(ui, tem);
        self.btnEnquadrar.set_enabled(ui, tem);
    }

    // Carrega o projeto do banco, mantendo a visão escolhida quando ela ainda existe
    fn abrir_projeto(&mut self, ui: &mut Ui, id: i64) {
        let visao_antes = self.visao_atual(ui);
        let lido = self.db().and_then(|db| projetos::carregar(&db, id));
        let p = match lido {
            Ok(p) => p,
            Err(e) => return self.erro(ui, &e),
        };
        let mesmo = self
            .data
            .projeto
            .as_ref()
            .is_some_and(|a| a.projeto.id == id);
        self.data.projeto = Some(p);
        self.preencher_visoes(ui, if mesmo { visao_antes } else { None });
        if !mesmo {
            self.data.tabela = None;
            self.data.acao = None;
            self.data.fluxo = None;
            self.data.proposta = None;
            self.limpar_passo(ui);
            self.limpar_editores(ui);
            // A senha do banco não passa de um projeto para outro
            self.edtSenha.set_text(ui, "");
            // A mensagem do projeto anterior não vale para este
            self.data.aviso = None;
        }
        self.atualizar_listas(ui);
        self.mostrar_visao(ui, !mesmo);
    }

    // O projeto escolhido no combo
    pub fn cmbProjeto_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        let i = self.cmbProjeto.item_index(ui);
        if let Some(p) = usize::try_from(i)
            .ok()
            .and_then(|i| self.data.projetos.get(i))
        {
            let id = p.id;
            if self.data.projeto.as_ref().map(|x| x.projeto.id) != Some(id) {
                self.abrir_projeto(ui, id);
            }
        }
    }

    // Novo projeto: pergunta o nome (no modo QA, o texto do campo de QA responde)
    pub fn btnNovoProjeto_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let qa = self.texto_qa(ui);
        if !qa.is_empty() {
            self.criar_projeto(ui, &qa);
            return;
        }
        let dono = self.form.id;
        prompt(
            ui,
            "Novo projeto",
            "Nome do projeto (ex.: Manejo Animal):",
            "",
            move |ui, nome| {
                let Some(nome) = nome else { return };
                ui.with_form::<FrmFluxos>(dono, move |form, ui| form.criar_projeto(ui, &nome));
            },
        );
    }

    // Cria o projeto com o nome dado
    fn criar_projeto(&mut self, ui: &mut Ui, nome: &str) {
        match self.db().and_then(|db| projetos::criar(&db, nome, "")) {
            Ok(id) => {
                self.carregar_projetos(ui, Some(id));
                self.avisar(ui,
                    format!(
                        "Projeto \"{}\" criado. Crie tabelas na aba Tabelas, ou importe de um banco ou de um JSON.",
                        nome.trim()
                    ),
                );
            }
            Err(e) => self.erro(ui, &e),
        }
    }

    // Renomeia o projeto atual (no modo QA, o texto do campo de QA responde)
    pub fn btnRenomearProjeto_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(p) = self.data.projeto.as_ref().map(|p| p.projeto.clone()) else {
            return;
        };
        let qa = self.texto_qa(ui);
        if !qa.is_empty() {
            self.renomear_projeto(ui, &p, &qa);
            return;
        }
        let dono = self.form.id;
        prompt(
            ui,
            "Renomear projeto",
            "Novo nome:",
            &p.nome.clone(),
            move |ui, nome| {
                let Some(nome) = nome else { return };
                ui.with_form::<FrmFluxos>(dono, move |form, ui| {
                    form.renomear_projeto(ui, &p, &nome)
                });
            },
        );
    }

    // Grava o nome novo do projeto
    fn renomear_projeto(
        &mut self,
        ui: &mut Ui,
        p: &crate::modulos::fluxos::modelo::Projeto,
        nome: &str,
    ) {
        match self
            .db()
            .and_then(|db| projetos::renomear(&db, p.id, nome, &p.descricao))
        {
            Ok(()) => {
                self.data.projeto = None;
                self.carregar_projetos(ui, Some(p.id));
                self.avisar(ui, "Projeto renomeado.");
            }
            Err(e) => self.erro(ui, &e),
        }
    }

    // Apaga o projeto (com confirmação)
    pub fn btnApagarProjeto_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(p) = self.data.projeto.as_ref() else {
            return;
        };
        let texto = format!(
            "Apagar o projeto \"{}\" com {} tabela(s), {} ação(ões) e {} fluxo(s)? Não dá para desfazer.",
            p.projeto.nome,
            p.tabelas.len(),
            p.acoes.len(),
            p.fluxos.len()
        );
        let id = p.projeto.id;
        self.confirmar(ui, &texto, Confirmar::ApagarProjeto(id));
    }

    // O texto do campo de QA (vazio fora do modo QA)
    fn texto_qa(&self, ui: &Ui) -> String {
        if self.edtQa.visible(ui) {
            self.edtQa.text(ui)
        } else {
            String::new()
        }
    }
    // #endregion

    // #region Visões
    // As visões do projeto no combo (mantém a escolhida se ainda existe)
    fn preencher_visoes(&mut self, ui: &mut Ui, manter: Option<Visao>) {
        let Some(p) = &self.data.projeto else { return };
        let mut visoes = vec![Visao::Misto, Visao::Tabelas, Visao::Fluxos];
        let mut nomes = vec![
            "Diagrama completo (fluxo + tabelas)".to_string(),
            "Tabelas".to_string(),
            "Todos os fluxos".to_string(),
        ];
        for f in &p.fluxos {
            visoes.push(Visao::Fluxo(f.id));
            nomes.push(format!("Fluxo: {}", f.nome));
        }
        let i = manter
            .and_then(|v| visoes.iter().position(|x| *x == v))
            .unwrap_or(0);
        self.data.visoes = visoes;
        self.cmbVisao.set_items(ui, &nomes);
        self.cmbVisao.set_item_index(ui, i as i64);
    }

    // A visão escolhida
    fn visao_atual(&self, ui: &Ui) -> Option<Visao> {
        usize::try_from(self.cmbVisao.item_index(ui))
            .ok()
            .and_then(|i| self.data.visoes.get(i).copied())
    }

    // Trocou a visão
    pub fn cmbVisao_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        if self.visao_atual(ui) == self.data.visao_mostrada {
            return;
        }
        self.data.aviso = None;
        self.limpar_passo(ui);
        self.mostrar_visao(ui, true);
        // A visão de um fluxo já prepara o passo a passo dele
        if let Some(Visao::Fluxo(id)) = self.visao_atual(ui) {
            self.iniciar_fluxo(ui, id);
        }
    }

    // Monta a cena da visão atual (e a comparação, se houver) e mostra
    fn mostrar_visao(&mut self, ui: &mut Ui, enquadrar: bool) {
        let (Some(p), Some(visao)) = (self.data.projeto.clone(), self.visao_atual(ui)) else {
            return;
        };
        self.data.visao_mostrada = Some(visao);
        let posicoes = self
            .db()
            .and_then(|db| layout::ler(&db, p.projeto.id, &visao.chave()))
            .unwrap_or_default();
        let modo = self.cmbComparar.item_index(ui);
        let proposta = self
            .data
            .proposta
            .and_then(|id| self.data.propostas.iter().find(|x| x.id == id))
            .cloned();
        let comparacao = match (&proposta, modo) {
            (Some(pr), 1 | 2) => match propostas::aplicar(&p, &pr.mudancas) {
                Ok(depois) => Some((comparar::comparar(&p, &depois, &pr.mudancas), depois)),
                Err(e) => {
                    self.avisar(
                        ui,
                        format!("A proposta não se aplica mais ao schema de agora: {e}"),
                    );
                    None
                }
            },
            _ => None,
        };
        let lado_a_lado = comparacao.is_some() && modo == 1;
        let (base, marcas_antes) = match (&comparacao, modo) {
            (Some((cmp, depois)), 2) => (
                comparar::sobreposto(depois, cmp),
                comparar::marcas(cmp, None),
            ),
            (Some((cmp, _)), _) => (p.clone(), comparar::marcas(cmp, Some(false))),
            _ => (p.clone(), Default::default()),
        };
        let filtro = self.data.filtro.clone();
        let cena = match visoes::montar_com(&base, visao, &posicoes, filtro.as_deref()) {
            Ok(c) => c,
            Err(e) => return self.erro(ui, &e),
        };
        let sem_rota = cena.ligacoes.iter().filter(|l| l.pontos.len() < 2).count();
        let resumo = self.resumo(&base, &cena, sem_rota);
        let rotulo = if lado_a_lado {
            "Como está"
        } else if comparacao.is_some() {
            "Sobreposta: como vai ficar"
        } else {
            ""
        };
        // As tabelas que a proposta muda de área, para o lado "como vai ficar"
        let movidas: Vec<(String, String)> = proposta
            .as_ref()
            .filter(|_| comparacao.is_some())
            .map(|pr| {
                pr.mudancas
                    .iter()
                    .filter_map(|m| match m {
                        Mudanca::MoverTabela { tabela, area } => {
                            Some((tabela.clone(), area.trim().to_string()))
                        }
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default();
        let novas_antes = match (&comparacao, modo) {
            (Some((_, depois)), 2) => comparar::areas_novas(&p, depois),
            _ => Vec::new(),
        };
        self.com_canvas(ui, self.data.canvas, |c| {
            c.definir(cena);
            if modo == 2 {
                c.levar_tabelas_para(&movidas);
            }
            c.marcar(marcas_antes);
            c.marcar_areas(novas_antes);
            c.rotulo = rotulo.to_string();
        });
        // O outro lado da comparação
        self.pnlDepois.set_visible(ui, lado_a_lado);
        if lado_a_lado && let Some((cmp, depois)) = &comparacao {
            let largura = ui
                .bounds(self.pnlDesenho.id)
                .map(|b| b.width / 2.0)
                .unwrap_or(400.0);
            self.pnlDepois.set_width(ui, largura as f64);
            let cena_depois =
                visoes::montar_com(depois, visao, &posicoes, filtro.as_deref()).unwrap_or_default();
            let novas = comparar::areas_novas(&p, depois);
            let marcas = comparar::marcas(cmp, Some(true));
            let vista = self.com_canvas(ui, self.data.canvas, |c| c.vista());
            self.com_canvas(ui, self.data.canvas_depois, |c| {
                c.definir(cena_depois);
                c.levar_tabelas_para(&movidas);
                c.marcar(marcas);
                c.marcar_areas(novas);
                c.rotulo = "Como vai ficar".into();
                if let Some(v) = vista {
                    c.definir_vista(v);
                }
            });
        }
        // O que acabou de acontecer fica sozinho no status (o resumo volta no próximo desenho)
        let status = self.data.aviso.take().unwrap_or(resumo);
        self.lblStatus.set_text(ui, status);
        if enquadrar {
            let dono = self.form.id;
            ui.poster().post(move |ui| {
                ui.with_form::<FrmFluxos>(dono, |form, ui| {
                    // Lado a lado, o "como vai ficar" (que tem as tabelas novas) manda na vista
                    if form.pnlDepois.visible(ui) {
                        form.com_canvas(ui, form.data.canvas_depois, |c| c.enquadrar());
                        let vista = form.com_canvas(ui, form.data.canvas_depois, |c| c.vista());
                        if let Some(v) = vista {
                            form.com_canvas(ui, form.data.canvas, |c| c.definir_vista(v));
                        }
                    } else {
                        form.com_canvas(ui, form.data.canvas, |c| c.enquadrar());
                    }
                    form.zoom_mudou(ui, true);
                });
            });
        }
    }

    // A linha de status da visão
    fn resumo(&self, p: &ProjetoCompleto, cena: &visoes::Cena, sem_rota: usize) -> String {
        let tabelas = cena
            .nos
            .iter()
            .filter(|n| matches!(n.tipo, visoes::TipoNo::Tabela(_)))
            .count();
        // Sem tabelas (visão só de fluxos), o resumo fala dos passos
        let mut s = if tabelas == 0 {
            let passos = cena
                .nos
                .iter()
                .filter(|n| matches!(n.tipo, visoes::TipoNo::Passo { .. }))
                .count();
            format!(
                "{} · {} passo(s) de {} fluxo(s), um fluxo por linha. Clique num passo para ver a ação.",
                p.projeto.nome,
                passos,
                p.fluxos.len()
            )
        } else {
            format!(
                "{} · {} tabela(s) na visão de {} · {} ligação(ões). Passe o mouse num campo FK para ver as ligações; clique numa tabela ou ação.",
                p.projeto.nome,
                tabelas,
                p.tabelas.len(),
                cena.ligacoes.len()
            )
        };
        if sem_rota > 0 {
            s.push_str(&format!(" {sem_rota} ligação(ões) sem caminho livre (cards encostados): afaste os cards ou clique em Organizar."));
        }
        s
    }

    // Refaz o layout automático da visão (esquece as posições gravadas)
    pub fn btnOrganizar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let (Some(p), Some(v)) = (
            self.data.projeto.as_ref().map(|p| p.projeto.id),
            self.visao_atual(ui),
        ) else {
            return;
        };
        if let Err(e) = self.db().and_then(|db| layout::limpar(&db, p, &v.chave())) {
            return self.erro(ui, &e);
        }
        self.mostrar_visao(ui, true);
        self.gravar_layout(ui, false);
        self.avisar(ui, "Layout refeito e gravado.");
    }

    // Grava as posições da visão
    pub fn btnSalvarLayout_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.gravar_layout(ui, true);
    }

    // Grava o layout atual (avisa, se pedido)
    fn gravar_layout(&mut self, ui: &mut Ui, avisar: bool) {
        // Na comparação, a cena mostra o "depois": não grava por cima do layout real
        if self.cmbComparar.item_index(ui) == 2 && self.data.proposta.is_some() {
            if avisar {
                self.avisar(
                    ui,
                    "Na visão sobreposta o layout não é gravado (volte para Só o atual).",
                );
            }
            return;
        }
        let (Some(p), Some(v)) = (
            self.data.projeto.as_ref().map(|p| p.projeto.id),
            self.visao_atual(ui),
        ) else {
            return;
        };
        let Some(posicoes) = self.com_canvas(ui, self.data.canvas, |c| c.cena().posicoes()) else {
            return;
        };
        match self
            .db()
            .and_then(|db| layout::gravar(&db, p, &v.chave(), &posicoes))
        {
            Ok(()) if avisar => self.avisar(
                ui,
                format!("Layout da visão gravado ({} posições).", posicoes.len()),
            ),
            Ok(()) => {}
            Err(e) => self.erro(ui, &e),
        }
    }

    // Mostra o diagrama inteiro
    pub fn btnEnquadrar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.com_canvas(ui, self.data.canvas, |c| c.enquadrar());
        let vista = self.com_canvas(ui, self.data.canvas, |c| c.vista());
        if let Some(v) = vista {
            self.com_canvas(ui, self.data.canvas_depois, |c| c.definir_vista(v));
        }
        self.zoom_mudou(ui, true);
    }

    // O zoom mudou: atualiza o rótulo e, na comparação, o outro lado acompanha
    fn zoom_mudou(&mut self, ui: &mut Ui, principal: bool) {
        let (de, para) = if principal {
            (self.data.canvas, self.data.canvas_depois)
        } else {
            (self.data.canvas_depois, self.data.canvas)
        };
        if let Some(v) = self.com_canvas(ui, de, |c| c.vista()) {
            self.lblZoom.set_text(ui, format!("{:.0}%", v.0 * 100.0));
            if self.pnlDepois.visible(ui) {
                self.com_canvas(ui, para, |c| c.definir_vista(v));
            }
        }
    }

    // Busca nos cards
    pub fn edtBusca_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, value: String) {
        self.com_canvas(ui, self.data.canvas, |c| c.buscar(&value));
        let achados = self
            .com_canvas(ui, self.data.canvas, |c| c.encontrados())
            .unwrap_or_default();
        let texto = value.trim();
        if texto.is_empty() {
            self.avisar(ui, "Busca limpa.");
        } else if achados.is_empty() {
            self.avisar(ui, format!("Nenhum card com \"{texto}\"."));
        } else {
            self.avisar(
                ui,
                format!(
                    "{} card(s) com \"{texto}\" (Enter: próximo).",
                    achados.len()
                ),
            );
        }
        self.data.busca_i = 0;
        // Sem achados, o destaque da busca anterior sai
        let primeiro = achados.first().cloned();
        let centralizar = primeiro.is_some();
        self.com_canvas(ui, self.data.canvas, |c| {
            c.selecionar(primeiro.clone(), centralizar)
        });
        // O painel mostra o primeiro achado (a tabela abre na aba Tabelas)
        if let Some(p) = primeiro {
            let aviso = self.data.aviso.clone();
            self.no_escolhido(ui, &p, true);
            if let Some(a) = aviso {
                self.avisar(ui, a);
            }
        }
        self.zoom_mudou(ui, true);
    }

    // Clicou num card do diagrama
    fn no_escolhido(&mut self, ui: &mut Ui, chave: &str, principal: bool) {
        if !principal {
            return;
        }
        if let Some(id) = chave.strip_prefix("r:").and_then(|s| s.parse::<i64>().ok()) {
            self.escolher_area(ui, id);
        } else if let Some(t) = chave.strip_prefix("t:") {
            let nome = t.to_string();
            self.mostrar_tabela(ui, &nome);
            self.tabLateral.set_tab_index(ui, 0);
        } else if let Some(id) = chave.strip_prefix("a:").and_then(|s| s.parse::<i64>().ok()) {
            self.escolher_acao(ui, id);
            self.tabLateral.set_tab_index(ui, 1);
        } else if let Some(id) = chave.strip_prefix("p:").and_then(|s| s.parse::<i64>().ok()) {
            let achado = self.data.projeto.as_ref().and_then(|p| {
                p.fluxos.iter().find_map(|f| {
                    f.passos
                        .iter()
                        .position(|s| s.id == id)
                        .map(|i| (f.id, i, f.passos[i].acao_id))
                })
            });
            if let Some((fluxo, i, acao)) = achado {
                self.iniciar_fluxo(ui, fluxo);
                self.ir_para(ui, Some(i));
                // O editor mostra a ação do passo
                if let Some(a) = acao {
                    self.escolher_acao(ui, a);
                }
                self.tabLateral.set_tab_index(ui, 1);
            }
        } else {
            self.lblDetalhe
                .set_text(ui, "Clique numa tabela ou numa ação no diagrama.");
        }
    }
    // #endregion

    // #region Tabelas
    // Mostra a tabela no painel de detalhes e no editor
    fn mostrar_tabela(&mut self, ui: &mut Ui, nome: &str) {
        let Some(p) = &self.data.projeto else { return };
        let Some(t) = p.tabela(nome).cloned() else {
            // Tabela só da proposta (ainda não existe)
            self.lblDetalhe
                .set_text(ui, format!("{nome} (só na proposta)"));
            self.lblDetalheInfo
                .set_text(ui, "Esta tabela entra se a proposta for aceita.");
            self.lstCampos.set_items(ui, &[] as &[String]);
            return;
        };
        let usos: Vec<String> = p
            .acoes
            .iter()
            .filter(|a| a.operacoes.iter().any(|o| o.tabela == t.nome))
            .map(|a| {
                let mut letras: Vec<&str> = Vec::new();
                for o in a.operacoes.iter().filter(|o| o.tabela == t.nome) {
                    if !letras.contains(&o.operacao.letra()) {
                        letras.push(o.operacao.letra());
                    }
                }
                format!("{} ({})", a.nome, letras.join(""))
            })
            .collect();
        let referenciada: Vec<String> = p
            .tabelas
            .iter()
            .filter(|o| o.campos.iter().any(|c| c.fk_tabela == t.nome))
            .map(|o| o.nome.clone())
            .collect();
        let mut info = String::new();
        if !t.descricao.is_empty() {
            info.push_str(&t.descricao);
            info.push('\n');
        }
        info.push_str(&format!(
            "{} campo(s), {} índice(s).",
            t.campos.len(),
            t.indices.len()
        ));
        if !referenciada.is_empty() {
            info.push_str(&format!("\nReferenciada por: {}.", referenciada.join(", ")));
        }
        info.push_str(&if usos.is_empty() {
            "\nNenhuma ação usa esta tabela.".to_string()
        } else {
            format!("\nUsada por: {}.", usos.join(", "))
        });
        let linhas: Vec<String> = t
            .campos
            .iter()
            .map(|c| {
                let mut s = format!(
                    "{}{} {}{}",
                    if c.pk {
                        "PK "
                    } else if c.e_fk() {
                        "FK "
                    } else {
                        ""
                    },
                    c.nome,
                    c.tipo,
                    if c.nulo { " (nulo)" } else { "" }
                );
                if c.e_fk() {
                    s.push_str(&format!(
                        " → {}{}",
                        c.fk_tabela,
                        if c.fk_campo.is_empty() {
                            String::new()
                        } else {
                            format!(".{}", c.fk_campo)
                        }
                    ));
                }
                if !c.padrao.is_empty() {
                    s.push_str(&format!(" = {}", c.padrao));
                }
                if !c.descricao.is_empty() {
                    s.push_str(&format!(" — {}", c.descricao));
                }
                s
            })
            .chain(t.indices.iter().map(|i| {
                format!(
                    "{} {} ({})",
                    if i.unico { "UNIQUE" } else { "INDEX" },
                    i.nome,
                    i.campos.join(", ")
                )
            }))
            .collect();
        self.lblDetalhe.set_text(ui, &t.nome);
        self.lblDetalheInfo.set_text(ui, info);
        self.lstCampos.set_items(ui, &linhas);
        self.data.tabela = Some(t.id);
        self.lblEditarTabela
            .set_text(ui, format!("Editar tabela {}", t.nome));
        self.edtNomeTabela.set_text(ui, &t.nome);
        self.edtDescTabela.set_text(ui, &t.descricao);
        self.memCampos
            .set_text(ui, texto::campos_para_texto(&t.campos));
        self.memIndices
            .set_text(ui, texto::indices_para_texto(&t.indices));
        self.btnApagarTabela.set_enabled(ui, true);
        let chave = format!("t:{}", t.nome);
        self.com_canvas(ui, self.data.canvas, |c| {
            if c.selecionado() != Some(chave.as_str()) {
                c.selecionar(Some(chave), true);
            }
        });
    }

    // Clique num campo da lista: destaca a tabela ligada pela FK
    pub fn lstCampos_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ListBox,
        value: String,
    ) {
        if let Some((_, alvo)) = value.split_once(" → ") {
            let tabela = alvo
                .split(['.', ' '])
                .next()
                .unwrap_or_default()
                .to_string();
            self.avisar(ui, format!("FK para {tabela}."));
        }
    }

    // Editor vazio para uma tabela nova
    pub fn btnNovaTabela_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if self.data.projeto.is_none() {
            return self.erro(ui, "Crie ou escolha um projeto antes.");
        }
        self.data.tabela = None;
        self.lblEditarTabela.set_text(ui, "Nova tabela");
        self.edtNomeTabela.set_text(ui, "");
        self.edtDescTabela.set_text(ui, "");
        self.memCampos.set_text(
            ui,
            "id serial pk\nnome varchar(120)\ncriado_em timestamp default=now()",
        );
        self.memIndices.set_text(ui, "");
        self.btnApagarTabela.set_enabled(ui, false);
        self.tabLateral.set_tab_index(ui, 0);
        self.edtNomeTabela.set_focus(ui);
    }

    // Grava a tabela do editor (nova ou a escolhida)
    pub fn btnSalvarTabela_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(p) = self.data.projeto.clone() else {
            return self.erro(ui, "Crie ou escolha um projeto antes.");
        };
        let r = (|| -> Result<String, String> {
            let campos = texto::texto_para_campos(&self.memCampos.text(ui))?;
            if campos.is_empty() {
                return Err("A tabela precisa de pelo menos um campo.".into());
            }
            let nome = self.edtNomeTabela.text(ui).trim().to_string();
            for c in campos.iter().filter(|c| c.e_fk()) {
                if c.fk_tabela != nome && p.tabela(&c.fk_tabela).is_none() {
                    return Err(format!(
                        "O campo {} aponta para a tabela {}, que não existe no projeto.",
                        c.nome, c.fk_tabela
                    ));
                }
                let alvo = if c.fk_tabela == nome {
                    Some(&campos)
                } else {
                    p.tabela(&c.fk_tabela).map(|t| &t.campos)
                };
                if !c.fk_campo.is_empty()
                    && !alvo.is_some_and(|v| v.iter().any(|x| x.nome == c.fk_campo))
                {
                    return Err(format!(
                        "O campo {} aponta para {}.{}, que não existe.",
                        c.nome, c.fk_tabela, c.fk_campo
                    ));
                }
            }
            let indices = texto::texto_para_indices(&self.memIndices.text(ui), &campos)?;
            let t = Tabela {
                id: self.data.tabela.unwrap_or(0),
                schema: String::new(),
                nome: nome.clone(),
                descricao: self.edtDescTabela.text(ui),
                campos,
                indices,
                area: String::new(),
            };
            let db = self.db()?;
            match self.data.tabela {
                Some(id) => {
                    let schema = p
                        .tabelas
                        .iter()
                        .find(|x| x.id == id)
                        .map(|x| x.schema.clone())
                        .unwrap_or_default();
                    tabelas::salvar(&db, p.projeto.id, id, &Tabela { schema, ..t })?;
                }
                None => {
                    tabelas::criar(&db, p.projeto.id, &t)?;
                }
            }
            Ok(nome)
        })();
        match r {
            Ok(nome) => {
                self.abrir_projeto(ui, p.projeto.id);
                self.mostrar_tabela(ui, &nome);
                self.avisar(ui, format!("Tabela {nome} gravada."));
            }
            Err(e) => self.erro(ui, &e),
        }
    }

    // Apaga a tabela do editor (confirma)
    pub fn btnApagarTabela_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(t) = self
            .data
            .tabela
            .and_then(|id| {
                self.data
                    .projeto
                    .as_ref()?
                    .tabelas
                    .iter()
                    .find(|t| t.id == id)
            })
            .cloned()
        else {
            return;
        };
        self.confirmar(ui, &format!("Apagar a tabela {}? As operações das ações sobre ela saem e as FKs para ela deixam de ser FK.", t.nome), Confirmar::ApagarTabela(t.nome));
    }
    // #endregion

    // #region Ações
    // As listas de ações, fluxos e propostas
    fn atualizar_listas(&mut self, ui: &mut Ui) {
        let (acoes, fluxos): (Vec<Acao>, Vec<Fluxo>) = self
            .data
            .projeto
            .as_ref()
            .map(|p| (p.acoes.clone(), p.fluxos.clone()))
            .unwrap_or_default();
        self.data.acoes = acoes.iter().map(|a| a.id).collect();
        let nomes: Vec<String> = acoes
            .iter()
            .map(|a| format!("{}  ·  {} tabela(s)", a.nome, a.tabelas().len()))
            .collect();
        self.lstAcoes.set_items(ui, &nomes);
        self.data.fluxos = fluxos.iter().map(|f| f.id).collect();
        let nomes: Vec<String> = fluxos
            .iter()
            .map(|f| format!("{}  ·  {} passo(s)", f.nome, f.passos.len()))
            .collect();
        self.lstFluxos.set_items(ui, &nomes);
        if let Some(i) = self
            .data
            .acao
            .and_then(|id| self.data.acoes.iter().position(|x| *x == id))
        {
            self.lstAcoes.set_item_index(ui, i as i64);
        }
        if let Some(i) = self
            .data
            .fluxo
            .and_then(|id| self.data.fluxos.iter().position(|x| *x == id))
        {
            self.lstFluxos.set_item_index(ui, i as i64);
        }
        self.atualizar_propostas(ui);
        self.atualizar_areas(ui);
    }

    // Escolheu uma ação na lista
    pub fn lstAcoes_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ListBox,
        _value: String,
    ) {
        let i = self.lstAcoes.item_index(ui);
        if let Some(&id) = usize::try_from(i).ok().and_then(|i| self.data.acoes.get(i)) {
            if self.data.acao != Some(id) && self.data.roteiro != Some(Roteiro::Acao(id)) {
                self.escolher_acao(ui, id);
            }
        }
    }

    // Mostra a ação: o editor e, no diagrama, tudo o que ela faz (antes do passo 1)
    fn escolher_acao(&mut self, ui: &mut Ui, id: i64) {
        let Some(a) = self.data.projeto.as_ref().and_then(|p| p.acao(id)).cloned() else {
            return;
        };
        self.data.acao = Some(id);
        self.edtNomeAcao.set_text(ui, &a.nome);
        self.memOperacoes
            .set_text(ui, texto::operacoes_para_texto(&a));
        self.lblEditarAcao
            .set_text(ui, format!("Editar ação {}", a.nome));
        if let Some(i) = self.data.acoes.iter().position(|x| *x == id) {
            self.lstAcoes.set_item_index(ui, i as i64);
        }
        // Na visão sem as tabelas, vai para a completa
        if matches!(self.visao_atual(ui), Some(Visao::Fluxos)) {
            self.cmbVisao.set_item_index(ui, 0);
            self.mostrar_visao(ui, false);
        }
        self.data.roteiro = Some(Roteiro::Acao(id));
        self.data.passos = a
            .grupos()
            .into_iter()
            .enumerate()
            .map(|(i, (t, ops))| {
                let mut d = Destaque::new();
                for o in &ops {
                    d.entry(t.clone())
                        .or_default()
                        .entry(o.campo.clone())
                        .or_default()
                        .push(o.operacao);
                }
                let campos: Vec<String> = ops
                    .iter()
                    .map(|o| {
                        if o.campo.is_empty() {
                            format!("{} (linha inteira)", o.operacao.sigla())
                        } else {
                            format!("{} {}", o.operacao.sigla(), o.campo)
                        }
                    })
                    .collect();
                Passo {
                    no: Some(format!("a:{id}")),
                    destaque: d,
                    texto: format!(
                        "{} · passo {} de {}: {}\n{}",
                        a.nome,
                        i + 1,
                        a.grupos().len(),
                        t,
                        campos.join(", ")
                    ),
                }
            })
            .collect();
        self.ir_para(ui, None);
    }

    // Editor vazio para uma ação nova
    pub fn btnNovaAcao_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if self.data.projeto.is_none() {
            return self.erro(ui, "Crie ou escolha um projeto antes.");
        }
        self.data.acao = None;
        self.lblEditarAcao.set_text(ui, "Nova ação");
        self.edtNomeAcao.set_text(ui, "");
        self.memOperacoes.set_text(ui, "");
        self.lstAcoes.set_item_index(ui, -1);
        self.edtNomeAcao.set_focus(ui);
    }

    // Grava a ação do editor
    pub fn btnSalvarAcao_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(p) = self.data.projeto.clone() else {
            return self.erro(ui, "Crie ou escolha um projeto antes.");
        };
        let r = (|| -> Result<i64, String> {
            let operacoes = texto::texto_para_operacoes(&self.memOperacoes.text(ui), &p)?;
            let nome = self.edtNomeAcao.text(ui);
            if nome.trim().is_empty() {
                return Err("Dê um nome à ação.".into());
            }
            let db = self.db()?;
            db.transaction(|db| -> Result<i64, String> {
                let id = match self.data.acao {
                    Some(id) => id,
                    None => fluxos::criar_acao(db, p.projeto.id, &nome, "")?,
                };
                let descricao = p.acao(id).map(|a| a.descricao.clone()).unwrap_or_default();
                fluxos::salvar_acao(
                    db,
                    p.projeto.id,
                    &Acao {
                        id,
                        nome: nome.clone(),
                        descricao,
                        operacoes,
                    },
                )?;
                Ok(id)
            })
        })();
        match r {
            Ok(id) => {
                self.data.acao = Some(id);
                self.abrir_projeto(ui, p.projeto.id);
                self.escolher_acao(ui, id);
                self.avisar(ui, "Ação gravada.");
            }
            Err(e) => self.erro(ui, &e),
        }
    }

    // Apaga a ação do editor (confirma)
    pub fn btnApagarAcao_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(a) = self
            .data
            .acao
            .and_then(|id| self.data.projeto.as_ref()?.acao(id))
            .cloned()
        else {
            return self.erro(ui, "Escolha uma ação na lista.");
        };
        self.confirmar(
            ui,
            &format!(
                "Apagar a ação \"{}\"? Os passos de fluxo que a usam ficam sem ação.",
                a.nome
            ),
            Confirmar::ApagarAcao(a.id),
        );
    }
    // #endregion

    // #region Fluxos
    // Escolheu um fluxo: vai para a visão dele e começa o passo a passo
    pub fn lstFluxos_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ListBox,
        _value: String,
    ) {
        let i = self.lstFluxos.item_index(ui);
        if let Some(&id) = usize::try_from(i)
            .ok()
            .and_then(|i| self.data.fluxos.get(i))
        {
            // O mesmo fluxo já escolhido é o eco de recarregar a lista: não troca a visão
            if self.data.fluxo != Some(id) && self.data.roteiro != Some(Roteiro::Fluxo(id)) {
                self.iniciar_fluxo(ui, id);
            }
        }
    }

    // Prepara o passo a passo do fluxo (e a visão dele)
    fn iniciar_fluxo(&mut self, ui: &mut Ui, id: i64) {
        let Some(p) = self.data.projeto.clone() else {
            return;
        };
        let Some(f) = p.fluxo(id).cloned() else {
            return;
        };
        self.data.fluxo = Some(id);
        self.edtNomeFluxo.set_text(ui, &f.nome);
        self.memPassos
            .set_text(ui, texto::passos_para_texto(&f.passos, &p));
        if let Some(i) = self.data.fluxos.iter().position(|x| *x == id) {
            self.lstFluxos.set_item_index(ui, i as i64);
        }
        let visao = self.visao_atual(ui);
        if !matches!(visao, Some(Visao::Fluxo(x)) if x == id)
            && !matches!(visao, Some(Visao::Fluxos))
        {
            if let Some(i) = self.data.visoes.iter().position(|v| *v == Visao::Fluxo(id)) {
                self.cmbVisao.set_item_index(ui, i as i64);
                self.mostrar_visao(ui, true);
            }
        }
        self.data.roteiro = Some(Roteiro::Fluxo(id));
        let total = f.passos.len();
        self.data.passos = f
            .passos
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let acao = s.acao_id.and_then(|a| p.acao(a));
                let mut d = Destaque::new();
                let mut linhas = Vec::new();
                if let Some(a) = acao {
                    for (t, ops) in a.grupos() {
                        for o in &ops {
                            d.entry(t.clone())
                                .or_default()
                                .entry(o.campo.clone())
                                .or_default()
                                .push(o.operacao);
                        }
                        let mut letras: Vec<&str> = Vec::new();
                        for o in &ops {
                            if !letras.contains(&o.operacao.sigla()) {
                                letras.push(o.operacao.sigla());
                            }
                        }
                        linhas.push(format!("{t}: {}", letras.join("/")));
                    }
                }
                let nome = acao
                    .map(|a| a.nome.clone())
                    .unwrap_or_else(|| "(sem ação)".into());
                Passo {
                    no: Some(format!("p:{}", s.id)),
                    destaque: d,
                    texto: format!(
                        "{} · passo {} de {}: {}\n{}",
                        f.nome,
                        i + 1,
                        total,
                        nome,
                        linhas.join(" · ")
                    ),
                }
            })
            .collect();
        self.ir_para(ui, None);
        // A descrição do fluxo aparece no status
        if !f.descricao.trim().is_empty() {
            self.avisar(ui, format!("{}: {}", f.nome, f.descricao.trim()));
        }
    }

    // Editor vazio para um fluxo novo
    pub fn btnNovoFluxo_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if self.data.projeto.is_none() {
            return self.erro(ui, "Crie ou escolha um projeto antes.");
        }
        self.data.fluxo = None;
        self.edtNomeFluxo.set_text(ui, "");
        self.memPassos.set_text(ui, "");
        self.lstFluxos.set_item_index(ui, -1);
        self.edtNomeFluxo.set_focus(ui);
    }

    // Grava o fluxo do editor
    pub fn btnSalvarFluxo_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(p) = self.data.projeto.clone() else {
            return self.erro(ui, "Crie ou escolha um projeto antes.");
        };
        let r = (|| -> Result<i64, String> {
            let passos = texto::texto_para_passos(&self.memPassos.text(ui), &p)?;
            let nome = self.edtNomeFluxo.text(ui);
            if nome.trim().is_empty() {
                return Err("Dê um nome ao fluxo.".into());
            }
            let db = self.db()?;
            db.transaction(|db| -> Result<i64, String> {
                let id = match self.data.fluxo {
                    Some(id) => id,
                    None => fluxos::criar_fluxo(db, p.projeto.id, &nome, "")?,
                };
                let descricao = p.fluxo(id).map(|f| f.descricao.clone()).unwrap_or_default();
                fluxos::salvar_fluxo(
                    db,
                    p.projeto.id,
                    &Fluxo {
                        id,
                        nome: nome.clone(),
                        descricao,
                        passos,
                    },
                )?;
                Ok(id)
            })
        })();
        match r {
            Ok(id) => {
                self.data.fluxo = Some(id);
                self.data.roteiro = None;
                self.abrir_projeto(ui, p.projeto.id);
                self.iniciar_fluxo(ui, id);
                self.avisar(ui, "Fluxo gravado.");
            }
            Err(e) => self.erro(ui, &e),
        }
    }

    // Apaga o fluxo do editor (confirma)
    pub fn btnApagarFluxo_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(f) = self
            .data
            .fluxo
            .and_then(|id| self.data.projeto.as_ref()?.fluxo(id))
            .cloned()
        else {
            return self.erro(ui, "Escolha um fluxo na lista.");
        };
        self.confirmar(
            ui,
            &format!(
                "Apagar o fluxo \"{}\" ({} passos)? As ações continuam.",
                f.nome,
                f.passos.len()
            ),
            Confirmar::ApagarFluxo(f.id),
        );
    }
    // #endregion

    // #region Passo a passo
    // Vai a um passo (`None`: tudo de uma vez) e anima
    fn ir_para(&mut self, ui: &mut Ui, passo: Option<usize>) {
        let total = self.data.passos.len();
        let passo = passo.filter(|i| *i < total);
        self.data.passo = passo;
        let (destaque, no, texto) = match passo {
            Some(i) => {
                let p = &self.data.passos[i];
                (p.destaque.clone(), p.no.clone(), p.texto.clone())
            }
            None => {
                // Tudo junto: a soma dos passos
                let mut d = Destaque::new();
                for p in &self.data.passos {
                    for (t, campos) in &p.destaque {
                        for (c, ops) in campos {
                            d.entry(t.clone())
                                .or_default()
                                .entry(c.clone())
                                .or_default()
                                .extend(ops.iter().copied());
                        }
                    }
                }
                let nome = match &self.data.roteiro {
                    Some(Roteiro::Acao(id)) => self
                        .data
                        .projeto
                        .as_ref()
                        .and_then(|p| p.acao(*id))
                        .map(|a| format!("Ação \"{}\"", a.nome)),
                    Some(Roteiro::Fluxo(id)) => self
                        .data
                        .projeto
                        .as_ref()
                        .and_then(|p| p.fluxo(*id))
                        .map(|f| format!("Fluxo \"{}\"", f.nome)),
                    None => None,
                }
                .unwrap_or_default();
                let no = match &self.data.roteiro {
                    Some(Roteiro::Acao(id)) => Some(format!("a:{id}")),
                    _ => None,
                };
                (
                    d,
                    no,
                    if total == 0 && nome.is_empty() {
                        "Escolha uma ação ou um fluxo para o passo a passo.".to_string()
                    } else if total == 0 {
                        format!("{nome}: nenhum passo ainda.")
                    } else {
                        format!(
                            "{nome}: tudo o que faz, em {total} passo(s). Clique em Próximo para ver um por vez."
                        )
                    },
                )
            }
        };
        self.lblPasso.set_text(ui, texto);
        self.com_canvas(ui, self.data.canvas, |c| c.destacar(destaque, no));
        // O passo pode ter mudado o zoom: o rótulo acompanha
        self.zoom_mudou(ui, true);
        self.tmrAnim.set_enabled(ui, true);
        self.btnAnterior.set_enabled(ui, passo.is_some());
        self.btnProximo
            .set_enabled(ui, total > 0 && passo.is_none_or(|i| i + 1 < total));
        self.btnTocar.set_enabled(ui, total > 0);
    }

    // Passo anterior
    pub fn btnAnterior_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.tmrPasso.set_enabled(ui, false);
        self.btnTocar.set_text(ui, "Tocar");
        let anterior = match self.data.passo {
            Some(0) | None => None,
            Some(i) => Some(i - 1),
        };
        self.ir_para(ui, anterior);
    }

    // Próximo passo
    pub fn btnProximo_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.proximo(ui);
    }

    // Avança um passo (false: já estava no último)
    fn proximo(&mut self, ui: &mut Ui) -> bool {
        let seguinte = self.data.passo.map_or(0, |i| i + 1);
        if seguinte >= self.data.passos.len() {
            return false;
        }
        self.ir_para(ui, Some(seguinte));
        true
    }

    // Tocar/parar: avança sozinho
    pub fn btnTocar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if self.tmrPasso.enabled(ui) {
            self.tmrPasso.set_enabled(ui, false);
            self.btnTocar.set_text(ui, "Tocar");
            return;
        }
        if self.data.passos.is_empty() {
            return;
        }
        // No fim, recomeça
        if self
            .data
            .passo
            .is_some_and(|i| i + 1 >= self.data.passos.len())
        {
            self.data.passo = None;
        }
        self.proximo(ui);
        self.tmrPasso.set_enabled(ui, true);
        self.btnTocar.set_text(ui, "Parar");
    }

    // O tempo do Tocar
    pub fn tmrPasso_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        if !self.proximo(ui) {
            self.tmrPasso.set_enabled(ui, false);
            self.btnTocar.set_text(ui, "Tocar");
        }
    }

    // Repinta enquanto a animação do passo corre
    pub fn tmrAnim_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        let animando = self
            .com_canvas(ui, self.data.canvas, |c| c.animando())
            .unwrap_or(false);
        if !animando {
            self.tmrAnim.set_enabled(ui, false);
            // Uma última pintura no estado final
            if let Some(id) = self.data.canvas {
                ui.damage(id);
            }
        }
    }

    // Tira o destaque
    pub fn btnLimparPasso_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.limpar_passo(ui);
        // Na visão de um fluxo, o passo a passo dele fica pronto para recomeçar
        if let Some(Visao::Fluxo(id)) = self.visao_atual(ui) {
            self.iniciar_fluxo(ui, id);
        }
    }

    // Sem roteiro nem destaque
    fn limpar_passo(&mut self, ui: &mut Ui) {
        self.tmrPasso.set_enabled(ui, false);
        self.btnTocar.set_text(ui, "Tocar");
        self.data.roteiro = None;
        self.data.passos.clear();
        self.data.passo = None;
        self.lblPasso.set_text(
            ui,
            "Escolha uma ação ou um fluxo para ver o que cada passo faz.",
        );
        self.com_canvas(ui, self.data.canvas, |c| c.destacar(Destaque::new(), None));
        self.btnAnterior.set_enabled(ui, false);
        self.btnProximo.set_enabled(ui, false);
        self.btnTocar.set_enabled(ui, false);
        self.lstAcoes.set_item_index(ui, -1);
        self.lstFluxos.set_item_index(ui, -1);
    }

    // ← e → no diagrama: passo anterior e próximo (Ctrl+F busca)
    pub fn frmFluxos_keyDown(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Form,
        value: KeyEvent,
    ) -> Result<(), String> {
        let raiz = ui.root_of(self.form.id);
        let digitando = ui
            .focused(raiz)
            .and_then(|f| ui.class_name(f))
            .is_some_and(|c| matches!(c, "Edit" | "Memo" | "CodeEditor" | "ComboBox" | "ListBox"));
        if value.modifiers.ctrl && matches!(value.key, Key::Char('f' | 'F')) {
            self.edtBusca.set_focus(ui);
            ui.suppress_key();
            return Ok(());
        }
        if digitando || self.data.passos.is_empty() || value.modifiers.ctrl || value.modifiers.alt {
            return Ok(());
        }
        match value.key {
            Key::PageDown => {
                self.proximo(ui);
            }
            Key::PageUp => {
                let anterior = self.data.passo.and_then(|i| i.checked_sub(1));
                self.ir_para(ui, anterior);
            }
            _ => return Ok(()),
        }
        ui.suppress_key();
        Ok(())
    }
    // #endregion

    // #region Propostas
    // A lista de propostas do projeto
    fn atualizar_propostas(&mut self, ui: &mut Ui) {
        let lidas = match (&self.data.projeto, self.db()) {
            (Some(p), Ok(db)) => propostas::listar(&db, p.projeto.id).unwrap_or_default(),
            _ => Vec::new(),
        };
        let nomes: Vec<String> = lidas
            .iter()
            .map(|p| {
                format!(
                    "#{} [{}] {} ({})",
                    p.id,
                    p.estado.texto(),
                    texto::sem_emoji(&p.titulo),
                    p.origem
                )
            })
            .collect();
        self.data.propostas = lidas;
        self.lstPropostas.set_items(ui, &nomes);
        let pendentes = self
            .data
            .propostas
            .iter()
            .filter(|p| p.estado == EstadoProposta::Pendente)
            .count();
        self.tabPropostas.set_caption(
            ui,
            if pendentes > 0 {
                format!("Propostas ({pendentes})")
            } else {
                "Propostas".into()
            },
        );
        match self
            .data
            .proposta
            .and_then(|id| self.data.propostas.iter().position(|p| p.id == id))
        {
            Some(i) => self.lstPropostas.set_item_index(ui, i as i64),
            None => self.data.proposta = None,
        }
        self.mostrar_proposta(ui);
    }

    // Escolheu uma proposta
    pub fn lstPropostas_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ListBox,
        _value: String,
    ) {
        let i = self.lstPropostas.item_index(ui);
        let id = usize::try_from(i)
            .ok()
            .and_then(|i| self.data.propostas.get(i))
            .map(|p| p.id);
        if id == self.data.proposta {
            return;
        }
        self.data.proposta = id;
        self.mostrar_proposta(ui);
        // Escolheu: já mostra lado a lado
        if id.is_some() && self.cmbComparar.item_index(ui) == 0 {
            self.cmbComparar.set_item_index(ui, 1);
        }
        self.mostrar_visao(ui, false);
    }

    // O resumo e os botões da proposta escolhida
    fn mostrar_proposta(&mut self, ui: &mut Ui) {
        let p = self
            .data
            .proposta
            .and_then(|id| self.data.propostas.iter().find(|p| p.id == id))
            .cloned();
        match p {
            Some(p) => {
                self.lblProposta.set_text(
                    ui,
                    format!(
                        "#{} {} — {}",
                        p.id,
                        texto::sem_emoji(&p.titulo),
                        p.estado.texto()
                    ),
                );
                let mut s = String::new();
                if !p.justificativa.is_empty() {
                    s.push_str(&format!("{}\n\n", p.justificativa));
                }
                s.push_str(&format!(
                    "Origem: {} · criada em {}\n",
                    p.origem, p.criada_em
                ));
                for (i, m) in p.mudancas.iter().enumerate() {
                    // Mudar de área diz de onde sai (o diff no desenho marca a tabela de amarelo)
                    let linha = match m {
                        Mudanca::MoverTabela { tabela, area } => {
                            let de = self
                                .data
                                .projeto
                                .as_ref()
                                .and_then(|x| x.tabela(tabela))
                                .map(|t| t.area.clone())
                                .unwrap_or_default();
                            let de = if de.is_empty() {
                                "(sem área)".to_string()
                            } else {
                                de
                            };
                            let para = if area.is_empty() {
                                "(sem área)".to_string()
                            } else {
                                area.clone()
                            };
                            // Fora de pendente, o schema já é o de depois: só o destino
                            if p.estado == EstadoProposta::Pendente {
                                format!("área de {tabela}: {de} → {para}")
                            } else {
                                format!("área de {tabela} → {para}")
                            }
                        }
                        outra => outra.resumo(),
                    };
                    // O editor não quebra linha: quebra aqui, pela largura do painel
                    s.push_str(&quebrar(&format!("{}. {linha}", i + 1), 46));
                    s.push('\n');
                }
                self.memProposta.set_text(ui, s);
                let pendente = p.estado == EstadoProposta::Pendente;
                self.btnAceitar.set_enabled(ui, pendente);
                self.btnRecusar.set_enabled(ui, pendente);
            }
            None => {
                self.lblProposta.set_text(ui, "Nenhuma proposta escolhida.");
                self.memProposta.set_text(ui, "");
                self.btnAceitar.set_enabled(ui, false);
                self.btnRecusar.set_enabled(ui, false);
            }
        }
    }

    // Trocou o modo de comparação
    pub fn cmbComparar_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        if self.cmbComparar.item_index(ui) > 0 && self.data.proposta.is_none() {
            self.avisar(ui, "Escolha uma proposta na lista para comparar.");
        }
        // Na comparação, o foco antigo não esmaece a tabela nova; e tudo cabe na vista
        self.com_canvas(ui, self.data.canvas, |c| c.selecionar(None, false));
        self.mostrar_visao(ui, true);
    }

    // Aceita a proposta (confirma: aplica no schema)
    pub fn btnAceitar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(p) = self
            .data
            .proposta
            .and_then(|id| self.data.propostas.iter().find(|p| p.id == id))
            .cloned()
        else {
            return;
        };
        if p.estado != EstadoProposta::Pendente {
            return self.avisar(
                ui,
                format!(
                    "A proposta #{} não está pendente ({}): nada a fazer.",
                    p.id,
                    p.estado.texto()
                ),
            );
        }
        self.confirmar(ui, &format!("Aceitar a proposta #{} \"{}\"? As {} mudança(s) serão aplicadas no schema do projeto.", p.id, texto::sem_emoji(&p.titulo), p.mudancas.len()), Confirmar::Aceitar(p.id));
    }

    // Recusa a proposta (nada muda)
    pub fn btnRecusar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(p) = self
            .data
            .proposta
            .and_then(|id| self.data.propostas.iter().find(|p| p.id == id))
            .cloned()
        else {
            return;
        };
        if p.estado != EstadoProposta::Pendente {
            return self.avisar(
                ui,
                format!(
                    "A proposta #{} não está pendente ({}): nada a fazer.",
                    p.id,
                    p.estado.texto()
                ),
            );
        }
        self.confirmar(
            ui,
            &format!(
                "Recusar a proposta #{} \"{}\"? Nada muda no schema.",
                p.id,
                texto::sem_emoji(&p.titulo)
            ),
            Confirmar::Recusar(p.id),
        );
    }

    // Uma proposta feita aqui (o mesmo JSON de mudanças do MCP), já enviada
    pub fn btnCriarProposta_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(p) = self.data.projeto.clone() else {
            return self.erro(ui, "Crie ou escolha um projeto antes.");
        };
        let r = (|| -> Result<i64, String> {
            let texto = self.memNovaProposta.text(ui);
            if texto.trim().is_empty() {
                // O exemplo usa uma tabela deste projeto
                let tabela = p
                    .tabelas
                    .first()
                    .map(|t| t.nome.clone())
                    .unwrap_or_else(|| "minha_tabela".into());
                return Err(format!(
                    "Escreva as mudanças em JSON, por exemplo:\n[{{\"tipo\": \"novo_campo\", \"tabela\": \"{tabela}\", \"campo\": {{\"nome\": \"observacao\", \"tipo\": \"text\", \"nulo\": true}}}}]"
                ));
            }
            let mudancas: Vec<Mudanca> = serde_json::from_str(&texto)
                .map_err(|e| format!("JSON das mudanças inválido: {}", texto::erro_json(&e)))?;
            let db = self.db()?;
            let id = propostas::criar(
                &db,
                &p,
                &self.edtTituloProposta.text(ui),
                "",
                "ui",
                &mudancas,
            )?;
            propostas::enviar(&db, id)?;
            Ok(id)
        })();
        match r {
            Ok(id) => {
                self.data.proposta = Some(id);
                self.atualizar_propostas(ui);
                self.cmbComparar.set_item_index(ui, 1);
                self.mostrar_visao(ui, false);
                self.avisar(ui, format!("Proposta #{id} criada (pendente)."));
            }
            Err(e) => self.erro(ui, &e),
        }
    }
    // #endregion

    // #region Importar
    // Trocou o tipo de banco: a porta padrão acompanha (se ainda era a do outro)
    pub fn cmbTipo_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        let mysql = self.cmbTipo.item_index(ui) == 1;
        let porta = self.edtPorta.text(ui);
        match (mysql, porta.trim()) {
            (true, "5432" | "") => self.edtPorta.set_text(ui, "3306"),
            (false, "3306" | "") => self.edtPorta.set_text(ui, "5432"),
            _ => {}
        }
    }

    // Lê as tabelas de um banco (só leitura, em segundo plano) e grava no projeto
    pub fn btnImportar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(projeto) = self.data.projeto.as_ref().map(|p| p.projeto.id) else {
            return self.erro(ui, "Crie ou escolha um projeto antes.");
        };
        // O resultado da tentativa anterior sai
        self.lblImportar.set_text(ui, "");
        use crate::modulos::banco::conexao::{Conexao, TipoBanco};
        let tipo = if self.cmbTipo.item_index(ui) == 1 {
            TipoBanco::Mysql
        } else {
            TipoBanco::Postgres
        };
        let host = match crate::compartilhado::rede::ler_host(&self.edtHost.text(ui)) {
            Ok(h) => h,
            Err(e) => return self.erro_importar(ui, &e),
        };
        let porta = match self.edtPorta.text(ui).trim().parse::<u16>() {
            Ok(p) if p > 0 => p,
            _ => return self.erro_importar(ui, "A porta precisa ser um número de 1 a 65535."),
        };
        let banco = self.edtBanco.text(ui).trim().to_string();
        if banco.is_empty() {
            return self.erro_importar(ui, "Diga o nome do banco.");
        }
        let conexao = Conexao {
            tipo,
            host,
            porta,
            banco,
            usuario: self.edtUsuario.text(ui).trim().to_string(),
            lembrar_senha: false,
        };
        let senha = self.edtSenha.text(ui);
        // O nome do projeto (a auditoria não fica com só um número)
        let nome_projeto = self
            .data
            .projeto
            .as_ref()
            .map(|p| p.projeto.nome.clone())
            .unwrap_or_default();
        self.btnImportar.set_enabled(ui, false);
        self.lblImportar
            .set_text(ui, "Lendo o catálogo (só leitura)…");
        let dono = self.form.id;
        // A senha volta só para ser tirada de uma mensagem de erro antes da auditoria
        let senha_log = senha.clone();
        ui.background(
            dono,
            move || importar::ler_do_banco(&conexao, &senha),
            move |ui, r| {
                ui.with_form::<FrmFluxos>(dono, move |form, ui| {
                    form.fim_importacao(ui, projeto, &nome_projeto, &senha_log, r)
                });
            },
        );
    }

    // A leitura terminou: grava no projeto (se ele ainda é o aberto)
    fn fim_importacao(
        &mut self,
        ui: &mut Ui,
        projeto: i64,
        nome_projeto: &str,
        senha: &str,
        r: Result<Vec<Tabela>, String>,
    ) {
        self.btnImportar.set_enabled(ui, true);
        let gravado = r.and_then(|t| {
            if t.is_empty() {
                return Err("O banco não tem tabelas (ou o usuário não as enxerga).".into());
            }
            importar::gravar(&self.db()?, projeto, &t)
        });
        match gravado {
            Ok(resumo) => {
                let texto = format!(
                    "Importadas: {} tabela(s) nova(s), {} atualizada(s).",
                    resumo.novas, resumo.atualizadas
                );
                // A importação pela tela também fica na auditoria
                if let Ok(db) = self.db() {
                    let _ = auditoria::registrar(&db, "ui", "importar_banco", nome_projeto, &texto);
                }
                self.lblImportar.set_text(ui, &texto);
                self.avisar(ui, texto);
                if self
                    .data
                    .projeto
                    .as_ref()
                    .is_some_and(|p| p.projeto.id == projeto)
                {
                    self.abrir_projeto(ui, projeto);
                    self.mostrar_visao(ui, true);
                }
            }
            Err(e) => {
                let e = texto::erro_do_sistema(&e);
                // A tentativa que falhou também fica na auditoria (sem a senha, se vier no erro)
                if let Ok(db) = self.db() {
                    let limpo = if senha.is_empty() {
                        e.clone()
                    } else {
                        e.replace(senha, "••••••")
                    };
                    let _ = auditoria::registrar(
                        &db,
                        "ui",
                        "importar_banco",
                        nome_projeto,
                        &format!("falhou: {limpo}"),
                    );
                }
                self.lblImportar.set_text(ui, format!("Não importou: {e}"));
                self.erro(ui, &e);
            }
        }
    }

    // Um erro da importação do banco: embaixo do botão e no diálogo
    fn erro_importar(&mut self, ui: &mut Ui, e: &str) {
        self.lblImportar.set_text(ui, format!("Não importou: {e}"));
        self.erro(ui, e);
    }

    // Grava de novo o exemplo (confirma)
    pub fn btnExemplo_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.confirmar(ui, &format!("Recriar o projeto \"{}\" com os dados fictícios? Se ele existir, é apagado e gravado de novo.", seed::NOME), Confirmar::Exemplo);
    }
    // #endregion

    // #region MCP
    // Liga ou desliga o MCP do Fluxos
    pub fn chkMcp_change(&mut self, ui: &mut Ui, _sender: crate::generated::CheckBox, value: bool) {
        let r = self.db().and_then(|db| {
            config::gravar(&db, config::MCP_LIGADO, if value { "1" } else { "0" })?;
            auditoria::registrar(
                &db,
                "ui",
                if value { "ligar_mcp" } else { "desligar_mcp" },
                "",
                "",
            )
        });
        if let Err(e) = r {
            return self.erro(ui, &e);
        }
        self.mostrar_mcp(ui);
    }

    // O estado do MCP, a configuração para o cliente e o log
    fn mostrar_mcp(&mut self, ui: &mut Ui) {
        let Ok(db) = self.db() else { return };
        let ligado = config::mcp_ligado(&db).unwrap_or(false);
        if self.chkMcp.checked(ui) != ligado {
            self.chkMcp.set_checked(ui, ligado);
        }
        self.lblMcp.set_text(
            ui,
            if ligado {
                "Ligado. O cliente de IA abre o AuraFetch com --mcp-fluxos (stdio, sem rede). Ele lê projetos, visões, fluxos e ações e cria propostas; aplicar, só você, na aba Propostas."
            } else {
                "Desligado: o --mcp-fluxos recusa e sai. Ligue para a IA ler e propor mudanças (nada é aplicado sem você)."
            },
        );
        let exe = std::env::current_exe()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| "aura_fetch".into());
        let arquivo = self
            .data
            .banco
            .as_ref()
            .map(|b| b.caminho().display().to_string())
            .unwrap_or_default();
        let config = serde_json::json!({"mcpServers": {"aurafetch-fluxos": {"command": exe, "args": ["--mcp-fluxos", "--banco", arquivo]}}});
        self.memMcpConfig.set_text(
            ui,
            serde_json::to_string_pretty(&config).unwrap_or_default(),
        );
        let linhas: Vec<String> = auditoria::ultimos(&db, 200)
            .unwrap_or_default()
            .iter()
            .map(|r| {
                // Uma linha por registro: quebras e ";" viram " · "
                let limpar = |t: &str| t.replace(['\n', '\r'], " ").replace("; ", " · ");
                let resultado: String = limpar(&r.resultado).chars().take(120).collect();
                let mut linha = format!("{} · {} · {}", r.quando, r.origem, r.ferramenta);
                let args: String = limpar(&r.argumentos).chars().take(60).collect();
                if r.origem == "ui" && !args.trim().is_empty() {
                    linha.push_str(" · ");
                    linha.push_str(&args);
                }
                if !resultado.trim().is_empty() {
                    linha.push_str(" · ");
                    linha.push_str(&resultado);
                }
                linha
            })
            .collect();
        self.lstAuditoria.set_items(ui, &linhas);
    }

    // Relê o log (e as propostas que a IA possa ter criado)
    pub fn btnAtualizarLog_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.mostrar_mcp(ui);
        self.atualizar_propostas(ui);
    }

    // Uma linha do log: o texto inteiro no status
    pub fn lstAuditoria_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ListBox,
        value: String,
    ) {
        self.avisar(ui, value);
    }
    // #endregion

    // #region QA
    // A ferramenta qa_fluxos do MCP de QA: estado e operação do diagrama
    pub fn qa_fluxos(
        &mut self,
        ui: &mut Ui,
        a: &serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        let lado = if a["lado"].as_str() == Some("depois") {
            self.data.canvas_depois
        } else {
            self.data.canvas
        };
        let no = a["no"].as_str().unwrap_or("").to_string();
        let existe = |form: &Self, ui: &mut Ui, no: &str| {
            form.com_canvas(ui, lado, |c| c.cena().no(no).is_some())
                .unwrap_or(false)
        };
        match a["acao"].as_str().unwrap_or("estado") {
            "estado" => {}
            "clicar" => {
                if !existe(self, ui, &no) {
                    return Err(format!(
                        "no: \"{no}\" não está na visão (veja acao=estado)."
                    ));
                }
                self.com_canvas(ui, lado, |c| c.selecionar(Some(no.clone()), false));
                self.no_escolhido(ui, &no, lado == self.data.canvas);
            }
            "hover" => {
                let campo = a["campo"].as_str().unwrap_or("").to_string();
                let ok = self
                    .com_canvas(ui, lado, |c| {
                        c.cena().no(&no).is_some_and(|n| n.linha(&campo).is_some())
                    })
                    .unwrap_or(false);
                if !ok {
                    return Err(format!(
                        "no/campo: \"{no}\".\"{campo}\" não existe na visão."
                    ));
                }
                self.com_canvas(ui, lado, |c| c.definir_hover(Some((no, campo))));
            }
            "sair" => {
                self.com_canvas(ui, lado, |c| c.definir_hover(None));
            }
            "arrastar" => {
                let (Some(x), Some(y)) = (a["x"].as_f64(), a["y"].as_f64()) else {
                    return Err("x e y: o ponto do diagrama.".into());
                };
                if !self
                    .com_canvas(ui, lado, |c| c.mover(&no, x as f32, y as f32))
                    .unwrap_or(false)
                {
                    return Err(format!("no: \"{no}\" não está na visão."));
                }
                if lado == self.data.canvas {
                    self.movido(ui, &no);
                }
            }
            "mover_area" | "tamanho_area" => {
                let (Some(x), Some(y)) = (a["x"].as_f64(), a["y"].as_f64()) else {
                    return Err("x e y: o canto de cima (mover_area) ou a largura e a altura (tamanho_area).".into());
                };
                let mover = a["acao"] == "mover_area";
                let ok = self
                    .com_canvas(ui, lado, |c| {
                        if mover {
                            c.mover_area(&no, x as f32, y as f32)
                        } else {
                            c.redimensionar_area(&no, x as f32, y as f32)
                        }
                    })
                    .unwrap_or(false);
                if !ok {
                    return Err(format!("no: a área aberta \"{no}\" não está na visão."));
                }
                if lado == self.data.canvas {
                    let chave = if mover {
                        no.clone()
                    } else {
                        format!("tamanho:{no}")
                    };
                    self.movido(ui, &chave);
                }
            }
            "alternar" => self.pedido_de_area(ui, &format!("alternar:{no}")),
            outra => {
                return Err(format!(
                    "acao desconhecida: {outra} (estado, clicar, hover, sair, arrastar, mover_area, tamanho_area, alternar)."
                ));
            }
        }
        let cena = self
            .com_canvas(ui, lado, |c| (c.cena().clone(), c.estado_qa()))
            .ok_or("o diagrama não existe.")?;
        let (cena, estado) = cena;
        let nos: Vec<serde_json::Value> = cena.nos.iter().map(|n| serde_json::json!({"no": n.chave, "titulo": n.titulo, "x": n.x, "y": n.y, "largura": n.largura, "altura": n.altura, "linhas": n.linhas.iter().map(|l| &l.texto).collect::<Vec<_>>()})).collect();
        let ligacoes: Vec<serde_json::Value> = cena
            .ligacoes
            .iter()
            .enumerate()
            .map(|(i, l)| {
                let tipo = match &l.tipo {
                    visoes::TipoLigacao::Fk { campo, ref_campo } => format!("fk {campo} → {ref_campo}"),
                    visoes::TipoLigacao::Operacao(o) => format!("operacao {}", o.iter().map(|x| x.sigla()).collect::<Vec<_>>().join("/")),
                    visoes::TipoLigacao::Sequencia => "sequencia".into(),
                };
                serde_json::json!({"i": i, "de": l.de, "para": l.para, "tipo": tipo, "cor": visoes::PALETA[l.cor % visoes::PALETA.len()], "pontos": l.pontos})
            })
            .collect();
        Ok(
            serde_json::json!({"visao": self.visao_atual(ui).map(|v| v.chave()), "estado": estado, "nos": nos, "ligacoes": ligacoes}),
        )
    }
    // #endregion

    // #region Confirmação e erros
    // Pergunta antes de uma ação que não se desfaz
    // (no modo QA, "sim" no campo de QA confirma sem a caixa, que o QA não alcança)
    fn confirmar(&mut self, ui: &mut Ui, texto: &str, acao: Confirmar) {
        if self.texto_qa(ui).trim() == "sim" {
            self.executar(ui, acao);
            return;
        }
        // No modo QA o diálogo abriria numa janela fora do alcance: recusa e explica
        if self.edtQa.visible(ui) {
            self.lblStatus.set_text(
                ui,
                format!(
                    "{texto} (modo QA: escreva sim no campo de QA para confirmar; nada foi feito)"
                ),
            );
            return;
        }
        let dono = self.form.id;
        message_dlg(
            ui,
            texto,
            DlgKind::Confirmation,
            &[ModalResult::Yes, ModalResult::No],
            move |ui, r| {
                if r == ModalResult::Yes {
                    ui.with_form::<FrmFluxos>(dono, move |form, ui| form.executar(ui, acao));
                }
            },
        );
    }

    // Faz o que foi confirmado
    fn executar(&mut self, ui: &mut Ui, acao: Confirmar) {
        let Some(projeto) = self.data.projeto.as_ref().map(|p| p.projeto.id).or(
            if matches!(acao, Confirmar::Exemplo) {
                Some(0)
            } else {
                None
            },
        ) else {
            return;
        };
        // As tabelas que a proposta aceita muda de área
        let movidas: Vec<(String, String)> = match &acao {
            Confirmar::Aceitar(id) => self
                .data
                .propostas
                .iter()
                .find(|p| p.id == *id)
                .map(|p| {
                    p.mudancas
                        .iter()
                        .filter_map(|m| match m {
                            Mudanca::MoverTabela { tabela, area } => {
                                Some((tabela.clone(), area.trim().to_string()))
                            }
                            _ => None,
                        })
                        .collect()
                })
                .unwrap_or_default(),
            _ => Vec::new(),
        };
        // A mãe da área que vai ser apagada (para encolher depois)
        let mae_apagada = match &acao {
            Confirmar::ApagarArea(id) => self.data.projeto.as_ref().and_then(|p| {
                let a = p.areas.iter().find(|a| a.id == *id)?;
                p.area(&a.pai).map(|m| format!("r:{}", m.id))
            }),
            _ => None,
        };
        let r = self.db().and_then(|db| -> Result<String, String> {
            Ok(match &acao {
                Confirmar::ApagarProjeto(id) => {
                    projetos::apagar(&db, *id)?;
                    "Projeto apagado.".into()
                }
                Confirmar::ApagarTabela(nome) => {
                    tabelas::apagar(&db, projeto, nome)?;
                    format!("Tabela {nome} apagada.")
                }
                Confirmar::ApagarAcao(id) => {
                    fluxos::apagar_acao(&db, projeto, *id)?;
                    "Ação apagada.".into()
                }
                Confirmar::ApagarArea(id) => {
                    areas::apagar(&db, projeto, *id)?;
                    "Área apagada (as tabelas dela ficaram sem área).".into()
                }
                Confirmar::ApagarFluxo(id) => {
                    fluxos::apagar_fluxo(&db, projeto, *id)?;
                    "Fluxo apagado.".into()
                }
                Confirmar::Aceitar(id) => {
                    propostas::aceitar(&db, *id)?;
                    format!("Proposta #{id} aceita: o schema foi atualizado.")
                }
                Confirmar::Recusar(id) => {
                    propostas::recusar(&db, *id)?;
                    format!("Proposta #{id} recusada.")
                }
                Confirmar::Exemplo => {
                    if let Some(p) = projetos::por_nome(&db, seed::NOME)? {
                        projetos::apagar(&db, p.id)?;
                    }
                    let id = seed::gravar(&db, &seed::exemplo())?;
                    self.data.projeto = None;
                    self.carregar_projetos(ui, Some(id));
                    return Ok("Exemplo recriado.".into());
                }
            })
        });
        match r {
            Ok(msg) => {
                match acao {
                    Confirmar::ApagarProjeto(_) => {
                        self.data.projeto = None;
                        self.edtSenha.set_text(ui, "");
                        self.carregar_projetos(ui, None);
                    }
                    Confirmar::ApagarTabela(_) => {
                        self.data.tabela = None;
                        self.limpar_editores(ui);
                        self.abrir_projeto(ui, projeto);
                    }
                    Confirmar::ApagarAcao(_) => {
                        self.data.acao = None;
                        self.limpar_passo(ui);
                        self.abrir_projeto(ui, projeto);
                    }
                    Confirmar::ApagarFluxo(_) => {
                        self.data.fluxo = None;
                        self.limpar_passo(ui);
                        self.abrir_projeto(ui, projeto);
                    }
                    Confirmar::ApagarArea(_) => {
                        self.data.area = None;
                        // O editor não fica com o nome da área apagada
                        self.edtNomeArea.set_text(ui, "");
                        self.edtCorArea.set_text(ui, "");
                        self.abrir_projeto(ui, projeto);
                        // A mãe da área apagada volta ao tamanho do que sobrou nela
                        if let Some(m) = mae_apagada.clone() {
                            self.com_canvas(ui, self.data.canvas, |c| c.encolher_area(&m));
                            self.gravar_layout(ui, false);
                        }
                    }
                    Confirmar::Aceitar(_) | Confirmar::Recusar(_) => {
                        self.cmbComparar.set_item_index(ui, 0);
                        self.abrir_projeto(ui, projeto);
                        // Aceita: a tabela que mudou de área vai para dentro da área nova
                        if !movidas.is_empty() {
                            self.com_canvas(ui, self.data.canvas, |c| {
                                c.levar_tabelas_para(&movidas)
                            });
                            self.gravar_layout(ui, false);
                        }
                        self.mostrar_mcp(ui);
                    }
                    Confirmar::Exemplo => {}
                }
                self.avisar(ui, msg);
            }
            Err(e) => self.erro(ui, &e),
        }
    }

    // Limpa os editores de tabela, ação e fluxo
    fn limpar_editores(&mut self, ui: &mut Ui) {
        self.lblDetalhe
            .set_text(ui, "Clique numa tabela ou numa ação no diagrama.");
        self.lblDetalheInfo.set_text(ui, "");
        self.lstCampos.set_items(ui, &[] as &[String]);
        self.lblEditarTabela.set_text(ui, "Editar tabela");
        for e in [
            self.edtNomeTabela.id,
            self.edtDescTabela.id,
            self.edtNomeAcao.id,
            self.edtNomeFluxo.id,
        ] {
            let _ = ui.set_prop(e, "text", "");
        }
        self.memCampos.set_text(ui, "");
        self.memIndices.set_text(ui, "");
        self.memOperacoes.set_text(ui, "");
        self.memPassos.set_text(ui, "");
        self.btnApagarTabela.set_enabled(ui, false);
        self.lblEditarAcao.set_text(ui, "Nova ação");
        self.edtNomeArea.set_text(ui, "");
        self.edtCorArea.set_text(ui, "");
        self.data.area = None;
    }

    // Um aviso na barra de status; a próxima atualização do diagrama o mantém na frente
    fn avisar(&mut self, ui: &mut Ui, texto: impl Into<String>) {
        let texto = texto.into();
        self.lblStatus.set_text(ui, texto.as_str());
        self.data.aviso = Some(texto);
    }

    // Mostra um erro ao usuário
    fn erro(&mut self, ui: &mut Ui, texto: &str) {
        self.lblStatus.set_text(ui, texto);
        message_dlg(ui, texto, DlgKind::Error, &[ModalResult::Ok], |_, _| {});
    }
    // #endregion

    // #region Áreas
    // A lista de tabelas por área (as filhas recuadas), os combos de área e o filtro
    fn atualizar_areas(&mut self, ui: &mut Ui) {
        let Some(p) = self.data.projeto.clone() else {
            self.data.linhas_tabelas.clear();
            self.lstTabelas.set_items(ui, &[] as &[String]);
            return;
        };
        // As áreas em árvore: mães e, embaixo, as filhas
        let mut ordem: Vec<(usize, &Area)> = Vec::new();
        fn descer<'a>(
            p: &'a ProjetoCompleto,
            pai: &str,
            nivel: usize,
            ordem: &mut Vec<(usize, &'a Area)>,
        ) {
            for a in p.areas.iter().filter(|a| a.pai == pai) {
                if ordem.iter().any(|(_, x)| x.id == a.id) || nivel > p.areas.len() {
                    continue;
                }
                ordem.push((nivel, a));
                descer(p, &a.nome, nivel + 1, ordem);
            }
        }
        descer(&p, "", 0, &mut ordem);
        // As que têm mãe que não existe mais entram na raiz
        for a in &p.areas {
            if !ordem.iter().any(|(_, x)| x.id == a.id) {
                ordem.push((0, a));
            }
        }
        let mut linhas = Vec::new();
        let mut textos = Vec::new();
        for (nivel, a) in &ordem {
            let recuo = "    ".repeat(*nivel);
            let seta = if a.recolhida { "▸" } else { "▾" };
            let n = visoes::contagem(&p, &a.nome);
            textos.push(format!("{recuo}{seta} {}  ·  {n}", a.nome));
            linhas.push(LinhaTabelas::Area(a.nome.clone()));
            // Recolhida, a lista também esconde as tabelas (como o desenho)
            if a.recolhida {
                continue;
            }
            for t in p.tabelas.iter().filter(|t| t.area == a.nome) {
                textos.push(format!("{recuo}      {}", t.nome));
                linhas.push(LinhaTabelas::Tabela(t.nome.clone()));
            }
        }
        let soltas: Vec<&Tabela> = p
            .tabelas
            .iter()
            .filter(|t| p.area(&t.area).is_none())
            .collect();
        if !soltas.is_empty() {
            textos.push(format!("Sem área  ·  {}", soltas.len()));
            linhas.push(LinhaTabelas::Area(String::new()));
            for t in soltas {
                textos.push(format!("      {}", t.nome));
                linhas.push(LinhaTabelas::Tabela(t.nome.clone()));
            }
        }
        self.data.linhas_tabelas = linhas;
        // Esvazia antes: a seleção múltipla não pode sobrar em linhas que mudaram de lugar
        self.lstTabelas.set_items(ui, &[] as &[String]);
        self.lstTabelas.set_items(ui, &textos);
        self.lstTabelas.set_item_index(ui, -1);
        self.data.selecao_valida = false;
        // Os combos: filtro, destino e mãe
        let nomes: Vec<String> = ordem.iter().map(|(_, a)| a.nome.clone()).collect();
        if self
            .data
            .filtro
            .as_ref()
            .is_some_and(|f| !nomes.contains(f))
        {
            self.data.filtro = None;
        }
        let mut itens = vec!["Todas as áreas".to_string()];
        itens.extend(nomes.iter().map(|n| format!("Só: {n}")));
        self.cmbArea.set_items(ui, &itens);
        let i = self
            .data
            .filtro
            .as_ref()
            .and_then(|f| nomes.iter().position(|n| n == f))
            .map_or(0, |i| i + 1);
        self.cmbArea.set_item_index(ui, i as i64);
        self.data.areas_filtro = nomes.clone();
        let mut destino = vec!["(sem área)".to_string()];
        destino.extend(nomes.iter().cloned());
        let antes = self.cmbAreaDestino.item_index(ui);
        self.cmbAreaDestino.set_items(ui, &destino);
        self.cmbAreaDestino
            .set_item_index(ui, antes.clamp(0, destino.len() as i64 - 1));
        self.data.maes = nomes;
        self.cmbAreaMae
            .set_items(ui, &maes_do_combo(&self.data.maes));
        match self
            .data
            .area
            .and_then(|id| p.areas.iter().find(|a| a.id == id))
            .cloned()
        {
            Some(a) => self.mostrar_area(ui, &a),
            None => {
                self.data.area = None;
                self.cmbAreaMae.set_item_index(ui, 0);
                self.lblEditarArea.set_text(ui, "Nova área");
                self.btnSalvarArea.set_enabled(ui, false);
                self.btnRecolherArea.set_enabled(ui, false);
                self.btnApagarArea.set_enabled(ui, false);
            }
        }
    }

    // Põe a área no editor
    fn mostrar_area(&mut self, ui: &mut Ui, a: &Area) {
        self.data.area = Some(a.id);
        self.lblEditarArea.set_text(ui, format!("Área {}", a.nome));
        self.edtNomeArea.set_text(ui, &a.nome);
        self.edtCorArea.set_text(ui, &a.cor);
        // Mães possíveis: nem a própria, nem uma filha (em qualquer nível)
        let projeto = self.data.projeto.clone();
        self.data.maes = self
            .data
            .areas_filtro
            .iter()
            .filter(|n| {
                **n != a.nome
                    && !projeto.as_ref().is_some_and(|p| {
                        let mut atual = p.area(n).map(|x| x.pai.clone());
                        let mut passos = 0;
                        while let Some(m) = atual.filter(|m| !m.is_empty()) {
                            if m == a.nome || passos > p.areas.len() {
                                return true;
                            }
                            passos += 1;
                            atual = p.area(&m).map(|x| x.pai.clone());
                        }
                        false
                    })
            })
            .cloned()
            .collect();
        self.cmbAreaMae
            .set_items(ui, &maes_do_combo(&self.data.maes));
        let i = self
            .data
            .maes
            .iter()
            .position(|n| *n == a.pai)
            .map_or(0, |i| i + 1);
        self.cmbAreaMae.set_item_index(ui, i as i64);
        self.btnRecolherArea
            .set_text(ui, if a.recolhida { "Abrir" } else { "Recolher" });
        self.btnSalvarArea.set_enabled(ui, true);
        self.btnRecolherArea.set_enabled(ui, true);
        self.btnApagarArea.set_enabled(ui, true);
    }

    // Escolheu uma área (no diagrama ou na lista)
    fn escolher_area(&mut self, ui: &mut Ui, id: i64) {
        let Some(a) = self
            .data
            .projeto
            .as_ref()
            .and_then(|p| p.areas.iter().find(|a| a.id == id))
            .cloned()
        else {
            return;
        };
        self.mostrar_area(ui, &a);
        self.tabLateral.set_tab_index(ui, 0);
    }

    // O nome da área escolhida no combo de mãe (vazio: nenhuma)
    fn mae_escolhida(&self, ui: &Ui) -> String {
        usize::try_from(self.cmbAreaMae.item_index(ui) - 1)
            .ok()
            .and_then(|i| self.data.maes.get(i).cloned())
            .unwrap_or_default()
    }

    // As tabelas escolhidas na lista (Ctrl+clique para várias)
    fn tabelas_escolhidas(&self, ui: &Ui) -> Vec<String> {
        // Depois de remontar a lista, só conta o que o usuário escolher de novo
        if !self.data.selecao_valida {
            return Vec::new();
        }
        let indices: Vec<usize> = ui
            .get::<aylis::controls::ListBox>(self.lstTabelas.id)
            .map(|l| l.selected_indices())
            .unwrap_or_default();
        indices
            .into_iter()
            .filter_map(|i| match self.data.linhas_tabelas.get(i) {
                Some(LinhaTabelas::Tabela(t)) => Some(t.clone()),
                _ => None,
            })
            .collect()
    }

    // Recarrega o projeto mostrando o aviso
    fn depois_de_mudar(&mut self, ui: &mut Ui, aviso: String) {
        if let Some(id) = self.data.projeto.as_ref().map(|p| p.projeto.id) {
            self.abrir_projeto(ui, id);
        }
        self.avisar(ui, aviso);
        let status = self.data.aviso.clone().unwrap_or_default();
        self.lblStatus.set_text(ui, status);
    }

    // O filtro "mostrar só a área"
    pub fn cmbArea_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        let filtro = usize::try_from(self.cmbArea.item_index(ui) - 1)
            .ok()
            .and_then(|i| self.data.areas_filtro.get(i).cloned());
        if filtro == self.data.filtro {
            return;
        }
        self.data.filtro = filtro.clone();
        self.limpar_passo(ui);
        self.mostrar_visao(ui, true);
        // O status diz o que a vista mostra agora
        let aviso = match filtro {
            Some(a) => format!("Mostrando só a área {a}."),
            None => String::from("Mostrando todas as áreas."),
        };
        self.avisar(ui, aviso);
    }

    // Clicou numa linha da lista: a tabela abre no editor; o cabeçalho, a área
    pub fn lstTabelas_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ListBox,
        _value: String,
    ) {
        self.data.selecao_valida = true;
        let i = self.lstTabelas.item_index(ui);
        match usize::try_from(i)
            .ok()
            .and_then(|i| self.data.linhas_tabelas.get(i))
            .cloned()
        {
            Some(LinhaTabelas::Tabela(t)) => {
                self.mostrar_tabela(ui, &t);
                let chave = format!("t:{t}");
                self.com_canvas(ui, self.data.canvas, |c| {
                    if c.cena().no(&chave).is_some() {
                        c.selecionar(Some(chave), true);
                    }
                });
                self.zoom_mudou(ui, true);
            }
            Some(LinhaTabelas::Area(nome)) if !nome.is_empty() => {
                if let Some(id) = self
                    .data
                    .projeto
                    .as_ref()
                    .and_then(|p| p.area(&nome))
                    .map(|a| a.id)
                {
                    self.escolher_area(ui, id);
                }
            }
            _ => {}
        }
    }

    // Leva as tabelas escolhidas para a área do combo (e, no desenho, para dentro dela)
    pub fn btnEnviarArea_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(projeto) = self.data.projeto.as_ref().map(|p| p.projeto.id) else {
            return self.erro(ui, "Crie ou escolha um projeto antes.");
        };
        let escolhidas = self.tabelas_escolhidas(ui);
        if escolhidas.is_empty() {
            return self.erro(
                ui,
                "Escolha uma ou mais tabelas na lista (Ctrl+clique para várias).",
            );
        }
        let destino = usize::try_from(self.cmbAreaDestino.item_index(ui) - 1)
            .ok()
            .and_then(|i| self.data.areas_filtro.get(i).cloned())
            .unwrap_or_default();
        let r = self
            .db()
            .and_then(|db| areas::mover_tabelas(&db, projeto, &escolhidas, &destino));
        match r {
            Ok(n) => {
                self.levar_cards(ui, &escolhidas, &destino);
                let aviso = if destino.is_empty() {
                    format!("{n} tabela(s) saíram de área.")
                } else {
                    format!("{n} tabela(s) foram para a área {destino}.")
                };
                self.depois_de_mudar(ui, aviso);
            }
            Err(e) => self.erro(ui, &e),
        }
    }

    // No desenho, leva os cards para dentro da área (ou para fora da que estavam) e grava
    fn levar_cards(&mut self, ui: &mut Ui, tabelas: &[String], destino: &str) {
        let Some(p) = self.data.projeto.clone() else {
            return;
        };
        let chave_destino = p.area(destino).map(|a| format!("r:{}", a.id));
        let chaves: Vec<String> = tabelas.iter().map(|t| format!("t:{t}")).collect();
        let movidos = self
            .com_canvas(ui, self.data.canvas, |c| {
                c.levar_para_area(&chaves, chave_destino.as_deref())
            })
            .unwrap_or(false);
        if movidos {
            self.gravar_layout(ui, false);
        }
    }

    // Cria uma área com o nome do campo (as tabelas escolhidas na lista já entram nela)
    pub fn btnNovaArea_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(projeto) = self.data.projeto.as_ref().map(|p| p.projeto.id) else {
            return self.erro(ui, "Crie ou escolha um projeto antes.");
        };
        let qa = self.texto_qa(ui);
        let mut nome = self.edtNomeArea.text(ui);
        if !qa.is_empty() {
            nome = qa;
        }
        let atual = self.data.area.and_then(|id| {
            self.data
                .projeto
                .as_ref()?
                .areas
                .iter()
                .find(|a| a.id == id)
                .cloned()
        });
        if nome.trim().is_empty() || atual.as_ref().is_some_and(|a| a.nome == nome.trim()) {
            self.data.area = None;
            self.edtNomeArea.set_text(ui, "");
            self.edtCorArea.set_text(ui, "");
            self.cmbAreaMae.set_item_index(ui, 0);
            self.lblEditarArea.set_text(ui, "Nova área");
            return self.avisar(ui, "Escreva o nome da nova área e clique em Nova de novo.");
        }
        let cor = self.edtCorArea.text(ui);
        let mae = self.mae_escolhida(ui);
        let escolhidas = self.tabelas_escolhidas(ui);
        let r = self.db().and_then(|db| {
            let id = areas::criar(&db, projeto, &nome, &cor, &mae)?;
            if !escolhidas.is_empty() {
                areas::mover_tabelas(&db, projeto, &escolhidas, nome.trim())?;
            }
            Ok(id)
        });
        match r {
            Ok(id) => {
                self.data.area = Some(id);
                if let Some(pid) = self.data.projeto.as_ref().map(|p| p.projeto.id) {
                    self.abrir_projeto(ui, pid);
                }
                if !escolhidas.is_empty() {
                    self.levar_cards(ui, &escolhidas, nome.trim());
                }
                // Com mãe: o retângulo nasce dentro dela
                if !mae.is_empty() {
                    let m = self
                        .data
                        .projeto
                        .as_ref()
                        .and_then(|p| p.area(&mae))
                        .map(|m| format!("r:{}", m.id));
                    if let Some(m) = m {
                        let chave = format!("r:{id}");
                        self.com_canvas(ui, self.data.canvas, |c| c.por_dentro(&chave, &m));
                        self.gravar_layout(ui, false);
                    }
                }
                let aviso = format!(
                    "Área {} criada{}.",
                    nome.trim(),
                    if escolhidas.is_empty() {
                        String::from(": arraste tabelas para dentro dela")
                    } else {
                        format!(" com {} tabela(s)", escolhidas.len())
                    }
                );
                self.depois_de_mudar(ui, aviso);
            }
            Err(e) => self.erro(ui, &e),
        }
    }

    // Grava nome, cor e mãe da área do editor
    pub fn btnSalvarArea_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(projeto) = self.data.projeto.as_ref().map(|p| p.projeto.id) else {
            return;
        };
        let Some(atual) = self.data.area.and_then(|id| {
            self.data
                .projeto
                .as_ref()?
                .areas
                .iter()
                .find(|a| a.id == id)
                .cloned()
        }) else {
            return self.erro(ui, "Escolha uma área (no diagrama ou na lista) antes.");
        };
        let nova = Area {
            nome: self.edtNomeArea.text(ui).trim().to_string(),
            cor: self.edtCorArea.text(ui).trim().to_string(),
            pai: self.mae_escolhida(ui),
            ..atual
        };
        let mudou_mae = nova.pai != atual.pai && !nova.pai.is_empty();
        match self.db().and_then(|db| areas::salvar(&db, projeto, &nova)) {
            Ok(()) => {
                // Nova mãe: o retângulo vai para dentro dela no desenho
                if mudou_mae {
                    let mae = self
                        .data
                        .projeto
                        .as_ref()
                        .and_then(|p| p.area(&nova.pai))
                        .map(|m| format!("r:{}", m.id));
                    let chave = format!("r:{}", nova.id);
                    if let Some(mae) = mae {
                        self.com_canvas(ui, self.data.canvas, |c| c.por_dentro(&chave, &mae));
                        self.gravar_layout(ui, false);
                    }
                }
                self.depois_de_mudar(ui, format!("Área {} gravada.", nova.nome))
            }
            Err(e) => {
                // O editor volta ao que está gravado
                self.mostrar_area(ui, &atual);
                self.erro(ui, &e)
            }
        }
    }

    // Recolhe ou abre a área do editor
    pub fn btnRecolherArea_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if let Some(id) = self.data.area {
            self.alternar_area(ui, id);
        }
    }

    // Apaga a área do editor (confirma)
    pub fn btnApagarArea_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(a) = self.data.area.and_then(|id| {
            self.data
                .projeto
                .as_ref()?
                .areas
                .iter()
                .find(|a| a.id == id)
                .cloned()
        }) else {
            return;
        };
        let n = self
            .data
            .projeto
            .as_ref()
            .map(|p| p.tabelas.iter().filter(|t| t.area == a.nome).count())
            .unwrap_or(0);
        self.confirmar(
            ui,
            &format!("Apagar a área \"{}\"? As {n} tabela(s) dela ficam sem área (nenhuma tabela é apagada).", a.nome),
            Confirmar::ApagarArea(a.id),
        );
    }

    // Recolhe ou abre a área (os cards guardam o lugar antes)
    fn alternar_area(&mut self, ui: &mut Ui, id: i64) {
        let Some((projeto, a)) = self.data.projeto.as_ref().and_then(|p| {
            p.areas
                .iter()
                .find(|a| a.id == id)
                .map(|a| (p.projeto.id, a.clone()))
        }) else {
            return;
        };
        self.gravar_layout(ui, false);
        let nova = Area {
            recolhida: !a.recolhida,
            ..a
        };
        match self.db().and_then(|db| areas::salvar(&db, projeto, &nova)) {
            Ok(()) => {
                self.data.area = Some(id);
                let aviso = if nova.recolhida {
                    format!("Área {} recolhida.", nova.nome)
                } else {
                    format!("Área {} aberta.", nova.nome)
                };
                self.depois_de_mudar(ui, aviso);
            }
            Err(e) => self.erro(ui, &e),
        }
    }

    // O diagrama pediu algo da área ("alternar:r:<id>")
    fn pedido_de_area(&mut self, ui: &mut Ui, pedido: &str) {
        if let Some(id) = pedido
            .strip_prefix("alternar:r:")
            .and_then(|n| n.parse::<i64>().ok())
        {
            self.alternar_area(ui, id);
        }
    }

    // Soltou um card ou uma área: grava o layout e acerta quem está dentro de quem
    fn movido(&mut self, ui: &mut Ui, chave: &str) {
        self.gravar_layout(ui, false);
        // Só o tamanho: quem está dentro de quem não muda; a mãe acompanha (encolhe ao que
        // sobrou e cresce se a filha precisar)
        if let Some(filha) = chave.strip_prefix("tamanho:") {
            let filha = filha.to_string();
            let mexeu = self
                .com_canvas(ui, self.data.canvas, |c| {
                    let mae = c.cena().area(&filha).and_then(|a| a.mae.clone());
                    if let Some(m) = &mae {
                        c.encolher_area(m);
                        c.conter_filha(&filha);
                    }
                    mae.is_some()
                })
                .unwrap_or(false);
            if mexeu {
                self.gravar_layout(ui, false);
            }
            return;
        }
        let Some(p) = self.data.projeto.clone() else {
            return;
        };
        // Na comparação, a cena não é o projeto de agora
        if self.cmbComparar.item_index(ui) > 0 {
            return;
        }
        let Some((cena, dentro)) = self.com_canvas(ui, self.data.canvas, |c| {
            let dentro = if c.cena().area(chave).is_some() {
                c.mae_da_area(chave)
            } else {
                c.area_do_no(chave)
            };
            (c.cena().clone(), dentro)
        }) else {
            return;
        };
        let nome_de = |r: &Option<String>| -> String {
            r.as_ref()
                .and_then(|r| cena.area(r))
                .map(|a| a.nome.clone())
                .unwrap_or_default()
        };
        let novo = nome_de(&dentro);
        // A área de agora só sai se está à vista (senão, soltar fora dela não diz nada)
        let visivel = |nome: &str| nome.is_empty() || cena.areas.iter().any(|a| a.nome == nome);
        // A área que sai da mãe: a mãe antiga encolhe depois
        let mae_antiga = chave
            .strip_prefix("r:")
            .and_then(|n| n.parse::<i64>().ok())
            .and_then(|id| p.areas.iter().find(|a| a.id == id))
            .filter(|a| !a.pai.is_empty() && a.pai != novo)
            .and_then(|a| p.area(&a.pai))
            .map(|m| format!("r:{}", m.id));
        let r = self.db().and_then(|db| -> Result<Option<String>, String> {
            if let Some(t) = chave.strip_prefix("t:") {
                let atual = p.tabela(t).map(|t| t.area.clone()).unwrap_or_default();
                if atual == novo || (!visivel(&atual) && novo.is_empty()) {
                    return Ok(None);
                }
                areas::mover_tabelas(&db, p.projeto.id, &[t.to_string()], &novo)?;
                Ok(Some(if novo.is_empty() {
                    format!("{t} saiu da área {atual}.")
                } else {
                    format!("{t} entrou na área {novo}.")
                }))
            } else if let Some(id) = chave.strip_prefix("r:").and_then(|n| n.parse::<i64>().ok()) {
                let Some(a) = p.areas.iter().find(|a| a.id == id).cloned() else {
                    return Ok(None);
                };
                if a.pai == novo || (!visivel(&a.pai) && novo.is_empty()) {
                    return Ok(None);
                }
                let nome = a.nome.clone();
                areas::salvar(
                    &db,
                    p.projeto.id,
                    &Area {
                        pai: novo.clone(),
                        ..a
                    },
                )?;
                Ok(Some(if novo.is_empty() {
                    format!("A área {nome} saiu de dentro de outra.")
                } else {
                    format!("A área {nome} agora fica dentro de {novo}.")
                }))
            } else {
                Ok(None)
            }
        });
        match r {
            Ok(Some(aviso)) => {
                self.depois_de_mudar(ui, aviso);
                if let Some(m) = mae_antiga {
                    self.com_canvas(ui, self.data.canvas, |c| c.encolher_area(&m));
                    self.gravar_layout(ui, false);
                }
            }
            Ok(None) => {}
            Err(e) => self.erro(ui, &e),
        }
        // A área não coube onde foi solta: o status diz por que mudou de lugar
        if chave.starts_with("r:")
            && self
                .com_canvas(ui, self.data.canvas, |c| std::mem::take(&mut c.ajustou))
                .unwrap_or(false)
        {
            self.avisar(
                ui,
                "A área não coube onde foi solta (cobria outra área ou card, ou ficava longe demais do resto) e foi para o lugar livre mais perto.",
            );
        }
    }
    // #endregion

    // #region Importar JSON
    // O arquivo escolhido vai para o campo (e já importa)
    pub fn dlgJson_select(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::OpenDialog,
        value: Vec<String>,
    ) {
        if let Some(caminho) = value.into_iter().next() {
            self.edtArquivoJson.set_text(ui, &caminho);
            self.importar_json(ui);
        }
    }

    // Abre a escolha do arquivo
    pub fn btnEscolherJson_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.dlgJson.execute(ui);
    }

    // Importa o arquivo do campo
    pub fn btnImportarJson_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.importar_json(ui);
    }

    // Lê o JSON, importa no projeto com o nome dele (cria se não houver) e abre o projeto
    fn importar_json(&mut self, ui: &mut Ui) {
        self.lblImportarJson.set_text(ui, "");
        let caminho = self.edtArquivoJson.text(ui).trim().to_string();
        if caminho.is_empty() {
            return self.erro(ui, "Escolha o arquivo .json do projeto.");
        }
        let r = std::fs::metadata(&caminho)
            .map_err(|e| format!("Não deu para abrir {caminho}: {e}"))
            .and_then(|m| {
                if m.len() > 20 * 1024 * 1024 {
                    Err("O arquivo passa de 20 MB.".to_string())
                } else {
                    std::fs::read_to_string(&caminho)
                        .map_err(|e| format!("Não deu para ler {caminho}: {e}"))
                }
            })
            .and_then(|texto| importar_json::ler(&texto));
        let d = match r {
            Ok(d) => d,
            Err(e) => return self.falha_json(ui, &e),
        };
        // Outro projeto aberto: pergunta para onde vai (o do arquivo, o aberto ou nada)
        let aberto = self
            .data
            .projeto
            .as_ref()
            .map(|p| (p.projeto.id, p.projeto.nome.clone()));
        let Some((id_aberto, nome_aberto)) =
            aberto.filter(|(_, n)| n.trim().to_lowercase() != d.projeto.nome.trim().to_lowercase())
        else {
            return self.gravar_json(ui, &caminho, d, None);
        };
        let pergunta = format!(
            "O arquivo é do projeto \"{}\", mas o aberto é \"{nome_aberto}\".\n\nSim: importar no projeto do arquivo (\"{}\").\nNão: importar no projeto aberto (\"{nome_aberto}\").\nCancelar: não importar.",
            d.projeto.nome, d.projeto.nome
        );
        if self.edtQa.visible(ui) {
            // Modo QA: "arquivo" ou "aberto" no campo de QA respondem; outra coisa cancela
            match self.texto_qa(ui).trim() {
                "arquivo" => return self.gravar_json(ui, &caminho, d, None),
                "aberto" => return self.gravar_json(ui, &caminho, d, Some(id_aberto)),
                _ => {
                    let t = format!(
                        "{pergunta} (modo QA: escreva arquivo ou aberto no campo de QA; nada foi importado)"
                    );
                    self.lblImportarJson.set_text(ui, &t);
                    return self.lblStatus.set_text(ui, t);
                }
            }
        }
        let dono = self.form.id;
        message_dlg(
            ui,
            &pergunta,
            DlgKind::Confirmation,
            &[ModalResult::Yes, ModalResult::No, ModalResult::Cancel],
            move |ui, r| {
                let destino = match r {
                    ModalResult::Yes => None,
                    ModalResult::No => Some(id_aberto),
                    _ => return,
                };
                ui.with_form::<FrmFluxos>(dono, move |form, ui| {
                    form.gravar_json(ui, &caminho, d, destino)
                });
            },
        );
    }

    // Grava o JSON lido: no projeto do arquivo (`None`) ou num projeto escolhido; fica na auditoria
    fn gravar_json(
        &mut self,
        ui: &mut Ui,
        caminho: &str,
        d: importar_json::Documento,
        destino: Option<i64>,
    ) {
        let r = self.db().and_then(|db| {
            let resumo = match destino {
                Some(id) => importar_json::importar_em(&db, id, &d)?,
                None => importar_json::importar(&db, &d)?,
            };
            let _ = auditoria::registrar(
                &db,
                "ui",
                "importar_json",
                &format!(
                    "{} ← {}",
                    projetos::carregar(&db, resumo.projeto)
                        .map(|p| p.projeto.nome)
                        .unwrap_or_default(),
                    std::path::Path::new(caminho)
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default()
                ),
                &resumo.texto(),
            );
            Ok(resumo)
        });
        match r {
            Ok(resumo) => {
                self.carregar_projetos(ui, Some(resumo.projeto));
                let texto = format!("Importado: {}", resumo.texto());
                self.lblImportarJson.set_text(ui, &texto);
                self.avisar(ui, texto);
                self.mostrar_mcp(ui);
            }
            Err(e) => self.falha_json(ui, &e),
        }
    }

    // O import de JSON falhou: a mensagem fica no painel e no diálogo
    fn falha_json(&mut self, ui: &mut Ui, e: &str) {
        let e = texto::erro_do_sistema(e);
        self.lblImportarJson.set_text(ui, &e);
        message_dlg(ui, &e, DlgKind::Error, &[ModalResult::Ok], |_, _| {});
        // No status, só a primeira linha (a lista inteira fica no painel de importar)
        let primeira = e.lines().next().unwrap_or_default();
        let resto = e.lines().count().saturating_sub(1);
        let status = if resto > 0 {
            format!("{primeira} (lista completa na aba Importar)")
        } else {
            primeira.to_string()
        };
        self.lblStatus.set_text(ui, status);
    }
    // #endregion

    /// `on_key_down`: `Err(mensagem)` recusa (o `?` repassa); `ui.suppress_key()` engole a tecla.
    // Enter vai para o próximo resultado da busca; Shift+Enter, para o anterior
    pub fn edtBusca_keyDown(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Edit,
        value: aylis::prelude::KeyEvent,
    ) -> Result<(), String> {
        if value.key != aylis::prelude::Key::Enter {
            return Ok(());
        }
        let passo: i64 = if value.modifiers.shift { -1 } else { 1 };
        ui.suppress_key();
        let dono = self.form.id;
        ui.poster().post(move |ui| {
            ui.with_form::<FrmFluxos>(dono, move |form, ui| form.proximo_achado(ui, passo));
        });
        Ok(())
    }

    // Seleciona e centraliza o resultado seguinte (ou anterior) da busca
    fn proximo_achado(&mut self, ui: &mut Ui, passo: i64) {
        let achados = self
            .com_canvas(ui, self.data.canvas, |c| c.encontrados())
            .unwrap_or_default();
        if achados.is_empty() {
            return;
        }
        let n = achados.len() as i64;
        let i = (self.data.busca_i + passo).rem_euclid(n);
        self.data.busca_i = i;
        let alvo = achados[i as usize].clone();
        self.com_canvas(ui, self.data.canvas, |c| {
            c.selecionar(Some(alvo.clone()), true)
        });
        self.no_escolhido(ui, &alvo, true);
        self.zoom_mudou(ui, true);
        self.avisar(ui, format!("Resultado {} de {n}.", i + 1));
    }
}

// Quebra o texto em linhas de até `largura` caracteres (pelas palavras; as seguintes recuadas)
fn quebrar(texto: &str, largura: usize) -> String {
    let mut linhas: Vec<String> = Vec::new();
    let mut atual = String::new();
    for palavra in texto.split(' ') {
        if !atual.is_empty() && atual.chars().count() + 1 + palavra.chars().count() > largura {
            linhas.push(std::mem::take(&mut atual));
            atual.push_str("   ");
        }
        if !atual.is_empty() && !atual.ends_with("   ") {
            atual.push(' ');
        }
        atual.push_str(palavra);
    }
    linhas.push(atual);
    linhas.join("\n")
}

// Os itens do combo de mãe: "(nenhuma)" e as possíveis
fn maes_do_combo(maes: &[String]) -> Vec<String> {
    let mut v = vec!["(nenhuma)".to_string()];
    v.extend(maes.iter().cloned());
    v
}
