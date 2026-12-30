//! O diagrama na tela: cria o componente, liga os eventos dele à tela e mantém a lista, o
//! status, o zoom e o layout salvo em dia.

#[allow(unused_imports)]
use super::*;

use aylis::prelude::handles::Handle;

use crate::compartilhado::estados::{self, Estado};
use crate::modulos::banco::diagrama_er::DiagramaEr;
use crate::modulos::banco::modelo::{Diagrama, Opcoes};
use crate::modulos::banco::{layout, visao};

/// O texto do painel Conexão quando não há mensagem de leitura.
pub(super) const AJUDA_CONEXAO: &str = "Só consultas ao catálogo (information_schema / pg_catalog), numa sessão em modo READ ONLY. A senha nunca vai para arquivo.";

impl FrmBanco {
    // #region Componente
    // Cria o DiagramaEr dentro do painel e liga seleção, duplo clique, arrasto e zoom
    pub(super) fn criar_canvas(&mut self, ui: &mut Ui) {
        let Ok(id) = ui.create("DiagramaEr", Some(self.pnlDesenho.id())) else {
            self.lblStatus.set_text(ui, "Não foi possível criar o diagrama (o componente DiagramaEr não está registrado).");
            return;
        };
        let _ = ui.set_prop(id, "align", "client");
        let _ = ui.set_prop(id, "name", "dgrDiagrama");
        self.data.canvas = Some(id);
        let dono = self.form.id();
        ui.on(id, "on_select", move |ui, _, args| {
            let escolhida = args.text().filter(|t| !t.is_empty()).map(str::to_string);
            ui.with_form::<FrmBanco>(dono, move |form, ui| form.tabela_escolhida(ui, escolhida));
        });
        ui.on(id, "on_open", move |ui, _, args| {
            let id = args.text().map(str::to_string);
            ui.with_form::<FrmBanco>(dono, move |form, ui| {
                form.tabela_escolhida(ui, id);
                form.abrir_editor(ui);
                form.memColunas.set_focus(ui);
            });
        });
        ui.on(id, "on_moved", move |ui, _, _| {
            ui.with_form::<FrmBanco>(dono, |form, ui| form.salvar_visao(ui));
        });
        ui.on(id, "on_zoom", move |ui, _, _| {
            ui.with_form::<FrmBanco>(dono, |form, ui| form.mostrar_zoom(ui));
        });
    }

    // Mexe no diagrama e pede a repintura
    pub(super) fn com_canvas<R>(&self, ui: &mut Ui, mudanca: impl FnOnce(&mut DiagramaEr) -> R) -> Option<R> {
        let id = self.data.canvas?;
        let resultado = ui.get_mut::<DiagramaEr>(id).map(mudanca);
        ui.damage(id);
        resultado
    }

    // Uma cópia do diagrama atual
    pub(super) fn diagrama(&self, ui: &Ui) -> Option<Diagrama> {
        ui.get::<DiagramaEr>(self.data.canvas?).map(|c| c.diagrama().clone())
    }
    // #endregion

    // #region Carregar
    // Mostra um diagrama novo: aplica o layout salvo do projeto (ou organiza) e enquadra
    pub(super) fn carregar(&mut self, ui: &mut Ui, mut diagrama: Diagrama, projeto: String, origem: &str) {
        let salvo = (!projeto.is_empty())
            .then_some(())
            .and_then(|_| self.stoBanco.read(ui, &visao::chave(&projeto), "").ok())
            .and_then(|t| serde_json::from_str::<visao::Visao>(&t).ok());
        let sem_posicao = match &salvo {
            Some(v) => visao::aplicar(&mut diagrama, v),
            None => diagrama.tabelas.len(),
        };
        if sem_posicao > 0 && diagrama.tabelas.iter().all(|t| t.x == 0.0 && t.y == 0.0) || salvo.is_none() && sem_posicao > 0 {
            layout::organizar(&mut diagrama);
        } else if sem_posicao > 0 {
            // Tabelas novas no banco: vão para a direita do que já estava arrumado
            let limites = layout::limites(&diagrama);
            let mut y = limites.y;
            let ligacoes = diagrama.todas_ligacoes();
            let ids: Vec<String> = diagrama.tabelas.iter().map(|t| t.id()).filter(|id| !salvo.as_ref().is_some_and(|v| v.cards.contains_key(id))).collect();
            for id in ids {
                if let Some(t) = diagrama.tabela_mut(&id) {
                    t.x = limites.x + limites.largura + 80.0;
                    t.y = y;
                    y += layout::caixa(t, &ligacoes, &t.nome).altura + 40.0;
                }
            }
        }
        // O diagrama veio de outra origem (arquivo, .sql, do zero): a mensagem da última
        // conexão não vale mais
        if !projeto.starts_with("db:") {
            self.lblConexao.set_text(ui, AJUDA_CONEXAO);
            self.data.validador = None;
        }
        self.data.projeto = projeto;
        self.data.editando = None;
        self.chkInferidas.set_checked(ui, diagrama.opcoes.mostrar_inferidas);
        self.chkPlural.set_checked(ui, diagrama.opcoes.plural);
        self.chkSchema.set_checked(ui, diagrama.opcoes.mostrar_schema);
        let resumo = resumo(&diagrama, origem);
        self.com_canvas(ui, |c| {
            c.definir(diagrama);
            c.selecionar(None, false);
        });
        estados::mostrar(ui, self.estVazio.id(), self.pnlDesenho.id(), Estado::Pronto);
        self.pnlZoom.set_visible(ui, true);
        self.atualizar_schemas(ui);
        self.atualizar_lista(ui);
        self.limpar_editor(ui);
        self.lblStatus.set_text(ui, resumo);
        // Enquadra depois do layout da tela (o painel acabou de aparecer)
        let dono = self.form.id();
        ui.poster().post(move |ui| {
            ui.with_form::<FrmBanco>(dono, |form, ui| {
                form.com_canvas(ui, |c| c.enquadrar());
                form.mostrar_zoom(ui);
            });
        });
        self.salvar_visao(ui);
    }

    // Um diagrama vazio para desenhar do zero, com o editor pronto para a primeira tabela
    pub(super) fn novo_diagrama(&mut self, ui: &mut Ui) {
        let diagrama = Diagrama { nome: "Novo diagrama".into(), versao: Diagrama::VERSAO, ..Default::default() };
        self.carregar(ui, diagrama, String::new(), "do zero");
        self.lblStatus.set_text(ui, "Diagrama novo (Ctrl+Z volta ao anterior): escreva os campos na aba Editar e clique em Aplicar. Salve em JSON para versionar.");
        self.nova_tabela(ui);
        self.edtNomeTabela.set_text(ui, "clientes");
        self.memColunas.set_text(ui, "id serial pk\nnome varchar(120)\nemail varchar(160) unique\ncriado_em timestamp default now()");
    }
    // #endregion

    // #region Estado da tela
    // Muda uma opção da visão (inferidas, plural, schema) e salva
    pub(super) fn mudar_opcoes(&mut self, ui: &mut Ui, mudanca: impl FnOnce(&mut Opcoes)) {
        // Os checkboxes marcados pelo próprio carregar avisam depois: sem mudança, nada a fazer
        if let Some(d) = self.diagrama(ui) {
            let mut nova = d.opcoes.clone();
            mudanca(&mut nova);
            if nova == d.opcoes {
                return;
            }
            self.com_canvas(ui, |c| c.alterar(|d| d.opcoes = nova));
        }
        if let Some(d) = self.diagrama(ui) {
            let origem = rotulo_origem(&d.origem);
            self.lblStatus.set_text(ui, resumo(&d, origem));
        }
        self.atualizar_lista(ui);
        self.salvar_visao(ui);
    }

    // Grava o layout do projeto (posições, ocultas, opções)
    pub(super) fn salvar_visao(&mut self, ui: &mut Ui) {
        self.registrar(ui);
        self.gravar_visao(ui);
    }

    // Só grava o layout (sem entrar no histórico do desfazer)
    fn gravar_visao(&mut self, ui: &mut Ui) {
        if self.data.projeto.is_empty() {
            return;
        }
        let Some(d) = self.diagrama(ui) else { return };
        if let Ok(texto) = serde_json::to_string(&visao::extrair(&d)) {
            let _ = self.stoBanco.write(ui, &visao::chave(&self.data.projeto), &texto);
        }
    }

    // #endregion

    // #region Desfazer
    // Guarda o estado anterior se o diagrama mudou desde a última vez
    fn registrar(&mut self, ui: &mut Ui) {
        let Some(atual) = self.diagrama(ui) else { return };
        match self.data.ultimo.replace(atual.clone()) {
            Some(antes) if antes != atual => {
                self.data.desfazer.push(antes);
                if self.data.desfazer.len() > LIMITE_DESFAZER {
                    self.data.desfazer.remove(0);
                }
                self.data.refazer.clear();
            }
            _ => {}
        }
        self.mostrar_desfazer(ui);
    }

    // Os botões Desfazer/Refazer acompanham o histórico
    fn mostrar_desfazer(&self, ui: &mut Ui) {
        self.btnDesfazer.set_enabled(ui, !self.data.desfazer.is_empty());
        self.btnRefazer.set_enabled(ui, !self.data.refazer.is_empty());
    }

    // Ctrl+Z: volta ao estado anterior (true se havia o que desfazer)
    pub(super) fn desfazer(&mut self, ui: &mut Ui) -> bool {
        self.registrar(ui);
        let Some(antes) = self.data.desfazer.pop() else {
            self.lblStatus.set_text(ui, "Nada para desfazer.");
            return false;
        };
        if let Some(atual) = self.data.ultimo.take() {
            self.data.refazer.push(atual);
        }
        self.restaurar(ui, antes, "Desfeito (Ctrl+Shift+Z refaz).");
        true
    }

    // Ctrl+Shift+Z (ou Ctrl+Y): refaz o que foi desfeito
    pub(super) fn refazer(&mut self, ui: &mut Ui) -> bool {
        let Some(depois) = self.data.refazer.pop() else {
            self.lblStatus.set_text(ui, "Nada para refazer.");
            return false;
        };
        if let Some(atual) = self.data.ultimo.take() {
            self.data.desfazer.push(atual);
        }
        self.restaurar(ui, depois, "Refeito.");
        true
    }

    // Põe um estado do histórico no diagrama
    fn restaurar(&mut self, ui: &mut Ui, diagrama: Diagrama, aviso: &str) {
        self.data.ultimo = Some(diagrama.clone());
        let vazio = diagrama.tabelas.is_empty();
        self.com_canvas(ui, |c| {
            c.definir(diagrama);
            c.selecionar(None, false);
        });
        if !vazio && self.estVazio.visible(ui) {
            crate::compartilhado::estados::mostrar(ui, self.estVazio.id(), self.pnlDesenho.id(), crate::compartilhado::estados::Estado::Pronto);
        }
        self.limpar_editor(ui);
        self.atualizar_schemas(ui);
        self.atualizar_lista(ui);
        self.gravar_visao(ui);
        self.mostrar_desfazer(ui);
        self.lblStatus.set_text(ui, aviso);
    }
    // #endregion

    // #region Zoom
    // O zoom atual no rótulo
    pub(super) fn mostrar_zoom(&self, ui: &mut Ui) {
        if let Some(zoom) = self.com_canvas(ui, |c| c.zoom()) {
            self.lblZoom.set_text(ui, format!("{:.0}%", zoom * 100.0));
        }
    }

    // A tabela escolhida (no diagrama ou na lista): status, lista e editor
    pub(super) fn tabela_escolhida(&mut self, ui: &mut Ui, id: Option<String>) {
        let Some(d) = self.diagrama(ui) else { return };
        match id.as_deref().and_then(|i| d.tabela(i)) {
            Some(t) => {
                let ligacoes = d.todas_ligacoes();
                let id = t.id();
                let saem = ligacoes.iter().filter(|l| l.de == id).count();
                let chegam = ligacoes.iter().filter(|l| l.para == id).count();
                let comentario = if t.comentario.is_empty() { String::new() } else { format!(" — {}", t.comentario) };
                self.lblStatus.set_text(
                    ui,
                    format!("{id}: {} campo(s), referencia {saem} e é referenciada por {chegam}{comentario}. Duplo clique para editar.", t.colunas.len()),
                );
                if let Some(i) = self.data.lista.iter().position(|x| *x == id) {
                    self.lstTabelas.set_item_index(ui, i as i64);
                }
                self.abrir_no_editor(ui, &id);
            }
            // Sem seleção: só troca o texto da tabela que estava escolhida (a mensagem de
            // uma ação recente, como Novo ou Excluir, continua)
            None if self.lblStatus.text(ui).ends_with("Duplo clique para editar.") => {
                let origem = rotulo_origem(&d.origem);
                self.lblStatus.set_text(ui, resumo(&d, origem));
            }
            None => {}
        }
    }

    // Realça as tabelas que casam com a busca
    pub(super) fn buscar(&mut self, ui: &mut Ui, texto: &str) {
        let achadas = self.com_canvas(ui, |c| {
            c.buscar(texto);
            c.encontrados().len()
        });
        if !texto.trim().is_empty() {
            let n = achadas.unwrap_or(0);
            self.lblStatus.set_text(ui, format!("Busca \"{}\": {n} tabela(s). Enter vai para a próxima.", texto.trim()));
        }
    }

    // Seleciona e centraliza a próxima tabela encontrada
    pub(super) fn proxima_encontrada(&mut self, ui: &mut Ui) {
        let proxima = self.com_canvas(ui, |c| {
            let achadas = c.encontrados();
            let atual = c.selecionada().and_then(|s| achadas.iter().position(|a| a == s));
            let proxima = achadas.get(atual.map_or(0, |i| (i + 1) % achadas.len().max(1))).cloned();
            c.selecionar(proxima.clone(), true);
            proxima
        });
        if let Some(Some(id)) = proxima {
            self.tabela_escolhida(ui, Some(id));
        }
        self.mostrar_zoom(ui);
    }
    // #endregion
}

// #region Auxiliares
// O nome do banco de origem como a tela mostra ("SQLite", não "sqlite")
fn rotulo_origem(origem: &str) -> &str {
    match crate::modulos::banco::conexao::TipoBanco::de_chave(origem) {
        Some(t) => t.rotulo(),
        None if origem.is_empty() => "do zero",
        None => origem,
    }
}

// A frase do status com os números do diagrama
fn resumo(d: &Diagrama, origem: &str) -> String {
    let reais = d.ligacoes.len();
    let inferidas = if d.opcoes.mostrar_inferidas { crate::modulos::banco::inferencia::inferir(d).len() } else { 0 };
    let ocultas = d.tabelas.iter().filter(|t| t.oculta).count();
    let nome = if d.nome.is_empty() { "Diagrama" } else { d.nome.as_str() };
    let mut texto = format!("{nome} ({origem}): {} tabela(s), {reais} FK(s) reais", d.tabelas.len());
    if d.opcoes.mostrar_inferidas {
        texto.push_str(&format!(", {inferidas} inferida(s) pelo nome (tracejadas)"));
    }
    if ocultas > 0 {
        texto.push_str(&format!(", {ocultas} oculta(s)"));
    }
    texto.push_str(". Clique numa tabela para realçar as ligadas; arraste para mover; roda do mouse para zoom.");
    texto
}
// #endregion

/// Quantos passos o Ctrl+Z guarda.
const LIMITE_DESFAZER: usize = 50;
