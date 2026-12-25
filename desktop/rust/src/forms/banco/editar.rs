//! A aba Editar: a tabela escolhida em texto (um campo por linha), criar, alterar, renomear e
//! excluir tabelas sem banco nenhum.

#[allow(unused_imports)]
use super::*;

use aylis::prelude::handles::Handle;

use crate::modulos::banco::edicao;

impl FrmBanco {
    // #region Editor
    // Põe a tabela no editor
    pub(super) fn abrir_no_editor(&mut self, ui: &mut Ui, id: &str) {
        let Some(d) = self.diagrama(ui) else { return };
        self.edtNomeTabela.set_text(ui, edicao::nome_para_texto(&d, id));
        self.memColunas.set_text(ui, edicao::para_texto(&d, id));
        self.data.editando = Some(id.to_string());
        self.btnExcluirTabela.set_enabled(ui, true);
        self.btnAplicar.set_text(ui, "Aplicar");
    }

    // Esvazia o editor
    pub(super) fn limpar_editor(&mut self, ui: &mut Ui) {
        self.data.editando = None;
        self.edtNomeTabela.set_text(ui, "");
        self.memColunas.set_text(ui, "");
        self.btnExcluirTabela.set_enabled(ui, false);
        self.btnAplicar.set_text(ui, "Criar tabela");
    }

    // Editor pronto para uma tabela nova (com um id de exemplo)
    pub(super) fn nova_tabela(&mut self, ui: &mut Ui) {
        if self.diagrama(ui).is_none() {
            let diagrama = crate::modulos::banco::modelo::Diagrama { nome: "Novo diagrama".into(), versao: crate::modulos::banco::modelo::Diagrama::VERSAO, ..Default::default() };
            self.carregar(ui, diagrama, String::new(), "do zero");
        }
        self.com_canvas(ui, |c| c.selecionar(None, false));
        self.limpar_editor(ui);
        let nome = self.diagrama(ui).map(|d| d.nome_livre("tabela")).unwrap_or_else(|| "tabela_1".into());
        self.edtNomeTabela.set_text(ui, nome);
        self.memColunas.set_text(ui, "id serial pk\n");
        self.abrir_editor(ui);
        self.edtNomeTabela.set_focus(ui);
    }
    // #endregion

    // #region Gravar
    // Aplica o editor no diagrama (cria, altera ou renomeia)
    pub(super) fn aplicar_edicao(&mut self, ui: &mut Ui) {
        let nome = self.edtNomeTabela.text(ui);
        let texto = self.memColunas.text(ui);
        let antigo = self.data.editando.clone();
        // Com o Postgres lido aberto: os campos novos ou mudados são conferidos no servidor
        let atual = self.diagrama(ui).unwrap_or_default();
        let mut provisorio = atual.clone();
        if let (Some((db, _)), Ok(id)) = (self.data.validador.as_ref(), edicao::aplicar(&mut provisorio, antigo.as_deref(), &nome, &texto)) {
            let velha = antigo.as_deref().and_then(|a| atual.tabela(a));
            let mudados: Vec<&crate::modulos::banco::modelo::Coluna> = provisorio
                .tabela(&id)
                .map(|t| t.colunas.iter().filter(|c| velha.and_then(|v| v.coluna(&c.nome)).is_none_or(|v| v.tipo != c.tipo || v.padrao != c.padrao)).collect())
                .unwrap_or_default();
            if let Err(erro) = crate::modulos::banco::conexao::conferir_no_servidor(db, &mudados) {
                self.lblStatus.set_text(ui, format!("⚠ {erro}"));
                return;
            }
        }
        let resultado = self.com_canvas(ui, |c| {
            let mut d = c.diagrama().clone();
            let r = edicao::aplicar(&mut d, antigo.as_deref(), &nome, &texto);
            let mudou = c.diagrama() != &d;
            if let Ok(id) = &r {
                if mudou {
                    c.definir(d);
                }
                c.selecionar(Some(id.clone()), antigo.is_none());
            }
            r.map(|id| (id, mudou))
        });
        match resultado {
            Some(Ok((id, false))) => self.lblStatus.set_text(ui, format!("Nada mudou em {id}.")),
            Some(Ok((id, true))) => {
                if self.estVazio.visible(ui) {
                    crate::compartilhado::estados::mostrar(ui, self.estVazio.id(), self.pnlDesenho.id(), crate::compartilhado::estados::Estado::Pronto);
                }
                self.atualizar_schemas(ui);
                self.atualizar_lista(ui);
                self.abrir_no_editor(ui, &id);
                self.salvar_visao(ui);
                let acao = if antigo.is_some() { "alterada" } else { "criada" };
                self.lblStatus.set_text(ui, format!("Tabela {id} {acao}. Gere o DDL ou salve o diagrama em JSON."));
            }
            Some(Err(erro)) => self.lblStatus.set_text(ui, format!("⚠ {erro}")),
            None => {}
        }
    }

    // Exclui a tabela do editor (e as FKs dela)
    pub(super) fn excluir_tabela(&mut self, ui: &mut Ui) {
        let Some(id) = self.data.editando.clone() else { return };
        self.com_canvas(ui, |c| {
            c.alterar(|d| {
                d.tabelas.retain(|t| t.id() != id);
                d.ligacoes.retain(|l| l.de != id && l.para != id);
            });
            c.selecionar(None, false);
        });
        self.limpar_editor(ui);
        self.atualizar_lista(ui);
        self.salvar_visao(ui);
        if let Some(id) = self.data.canvas {
            ui.set_focus(id);
        }
        self.lblStatus.set_text(ui, format!("Tabela {id} excluída do diagrama (o banco não é alterado; Ctrl+Z desfaz)."));
    }
    // #endregion

    // #region Ida e volta
    // Abre a aba Editar lembrando de onde se veio
    pub(super) fn abrir_editor(&mut self, ui: &mut Ui) {
        let atual = self.tabLateral.tab_index(ui);
        if atual != ABA_EDITAR {
            self.data.aba_anterior = Some(atual);
        }
        self.tabLateral.set_tab_index(ui, ABA_EDITAR);
    }

    // Volta à aba de antes (Tabelas, se o editor foi aberto direto) e devolve o foco ao diagrama
    pub(super) fn voltar_da_edicao(&mut self, ui: &mut Ui) {
        let aba = self.data.aba_anterior.take().unwrap_or(ABA_TABELAS);
        self.tabLateral.set_tab_index(ui, aba);
        if let Some(id) = self.data.canvas {
            ui.set_focus(id);
        }
    }
    // #endregion
}

const ABA_TABELAS: i64 = 1;
const ABA_EDITAR: i64 = 2;
