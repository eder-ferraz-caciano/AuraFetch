//! A aba Tabelas: a lista com o filtro por nome/prefixo e por schema, mostrar e ocultar
//! tabelas e mostrar só as chaves de uma tabela.

#[allow(unused_imports)]
use super::*;

use crate::compartilhado::estados::{self, Estado};
use aylis::prelude::handles::Handle;
use crate::modulos::banco::modelo::{Diagrama, Tabela};

impl FrmBanco {
    // #region Filtro
    // O schema escolhido no seletor ("" = todos)
    fn schema_escolhido(&self, ui: &Ui) -> String {
        if self.cmbSchema.item_index(ui) <= 0 {
            return String::new();
        }
        // Pelo índice nos schemas do diagrama (o item da lista pode ter o `;` trocado)
        let schemas: Vec<String> = self.diagrama(ui).map(|d| d.schemas()).unwrap_or_default().into_iter().filter(|s| !s.is_empty()).collect();
        schemas.get(self.cmbSchema.item_index(ui) as usize - 1).cloned().unwrap_or_default()
    }

    // A tabela passa no filtro (schema e nome/prefixo)
    fn passa(&self, ui: &Ui, t: &Tabela) -> bool {
        let schema = self.schema_escolhido(ui);
        let filtro = self.edtFiltro.text(ui).trim().to_lowercase();
        (schema.is_empty() || t.schema == schema) && (filtro.is_empty() || t.nome.to_lowercase().contains(&filtro))
    }

    // Os schemas do diagrama no seletor (só aparece com mais de um)
    pub(super) fn atualizar_schemas(&mut self, ui: &mut Ui) {
        let schemas = self.diagrama(ui).map(|d| d.schemas()).unwrap_or_default();
        let mut itens = vec!["Todos os schemas".to_string()];
        itens.extend(schemas.iter().filter(|s| !s.is_empty()).map(|s| crate::compartilhado::texto::item_de_lista(s)));
        let varios = itens.len() > 2;
        self.cmbSchema.set_items(ui, &itens);
        self.cmbSchema.set_item_index(ui, 0);
        self.cmbSchema.set_visible(ui, varios);
    }

    // Refaz a lista: ● visível, ○ oculta, ◐ só chaves
    pub(super) fn atualizar_lista(&mut self, ui: &mut Ui) {
        let Some(d) = self.diagrama(ui) else { return };
        // Diagrama sem tabelas (depois de Novo ou de excluir a última): o estado vazio explica
        if d.tabelas.is_empty() {
            estados::mostrar(
                ui,
                self.estVazio.id(),
                self.pnlDesenho.id(),
                Estado::Vazio { titulo: "Diagrama vazio", texto: "Escreva os campos na aba Editar e clique em Aplicar, ou importe um .sql.", icone: "material:schema" },
            );
        } else if self.estVazio.visible(ui) {
            estados::mostrar(ui, self.estVazio.id(), self.pnlDesenho.id(), Estado::Pronto);
        }
        let mostrar_schema = d.schemas().iter().filter(|s| !s.is_empty()).count() > 1;
        let mut ids = Vec::new();
        let mut rotulos = Vec::new();
        let mut ordenadas: Vec<&Tabela> = d.tabelas.iter().filter(|t| self.passa(ui, t)).collect();
        ordenadas.sort_by(|a, b| crate::compartilhado::texto::ordem_natural(&a.id(), &b.id()));
        for t in ordenadas {
            let marca = if t.oculta { "○" } else if t.compacta { "◐" } else { "●" };
            // O nome que se repete (em schemas diferentes) vai com o schema na frente
            let repetido = d.tabelas.iter().filter(|o| o.nome.eq_ignore_ascii_case(&t.nome)).count() > 1;
            let nome = if mostrar_schema || repetido { if t.schema.is_empty() { nome_sem_schema(&d, &t.nome) } else { t.id() } } else { t.nome.clone() };
            let tipo = if t.view { " · view" } else { "" };
            rotulos.push(crate::compartilhado::texto::item_de_lista(&format!("{marca}  {nome}  ({}){tipo}", t.colunas.len())));
            ids.push(t.id());
        }
        let visiveis = d.tabelas.iter().filter(|t| !t.oculta).count();
        self.lblContagem.set_text(
            ui,
            format!("{visiveis}/{} visíveis · {} na lista · ● ◐ só chaves ○ oculta", d.tabelas.len(), ids.len()),
        );
        let selecionada = self.com_canvas(ui, |c| c.selecionada().map(str::to_string)).flatten();
        self.lstTabelas.set_items(ui, &rotulos);
        let indice = selecionada.and_then(|s| ids.iter().position(|i| *i == s)).map_or(-1, |i| i as i64);
        self.lstTabelas.set_item_index(ui, indice);
        self.data.lista = ids;
    }
    // #endregion

    // #region Mostrar e ocultar
    // Oculta as tabelas fora do filtro (as filtradas ficam visíveis)
    pub(super) fn mostrar_so_filtradas(&mut self, ui: &mut Ui) {
        let Some(d) = self.diagrama(ui) else { return };
        let visiveis: Vec<String> = d.tabelas.iter().filter(|t| self.passa(ui, t)).map(Tabela::id).collect();
        if visiveis.is_empty() {
            self.lblStatus.set_text(ui, "Nenhuma tabela passa no filtro: nada foi ocultado.");
            return;
        }
        self.com_canvas(ui, |c| {
            c.alterar(|d| d.tabelas.iter_mut().for_each(|t| t.oculta = !visiveis.contains(&t.id())));
            c.enquadrar();
        });
        self.depois_de_mudar(ui);
    }

    // Mostra todas as tabelas
    pub(super) fn mostrar_todas(&mut self, ui: &mut Ui) {
        self.com_canvas(ui, |c| {
            c.alterar(|d| d.tabelas.iter_mut().for_each(|t| t.oculta = false));
            c.enquadrar();
        });
        self.depois_de_mudar(ui);
    }

    // Oculta ou mostra a tabela escolhida
    pub(super) fn alternar_oculta(&mut self, ui: &mut Ui) {
        let Some(id) = self.escolhida(ui) else {
            self.lblStatus.set_text(ui, "Escolha uma tabela na lista (ou clique nela no diagrama).");
            return;
        };
        self.com_canvas(ui, |c| {
            c.alterar(|d| alternar(d, &id, |t| t.oculta = !t.oculta));
            c.selecionar(None, false);
        });
        self.depois_de_mudar(ui);
    }

    // Só as chaves na tabela escolhida; sem escolha, em todas (ou volta tudo)
    pub(super) fn alternar_compacta(&mut self, ui: &mut Ui) {
        let escolhida = self.escolhida(ui);
        self.com_canvas(ui, |c| {
            c.alterar(|d| match &escolhida {
                Some(id) => alternar(d, id, |t| t.compacta = !t.compacta),
                None => {
                    let todas = d.tabelas.iter().all(|t| t.compacta);
                    d.tabelas.iter_mut().for_each(|t| t.compacta = !todas);
                }
            })
        });
        self.depois_de_mudar(ui);
    }

    // A tabela escolhida no diagrama ou na lista
    fn escolhida(&self, ui: &mut Ui) -> Option<String> {
        let no_diagrama = self.com_canvas(ui, |c| c.selecionada().map(str::to_string)).flatten();
        no_diagrama.or_else(|| usize::try_from(self.lstTabelas.item_index(ui)).ok().and_then(|i| self.data.lista.get(i)).cloned())
    }

    // Depois de mostrar/ocultar: lista, status e layout salvo
    fn depois_de_mudar(&mut self, ui: &mut Ui) {
        self.atualizar_lista(ui);
        self.mudar_opcoes(ui, |_| {});
    }
    // #endregion
}

// #region Auxiliares
// Muda uma tabela do diagrama pelo id
fn alternar(d: &mut Diagrama, id: &str, mudanca: impl FnOnce(&mut Tabela)) {
    if let Some(t) = d.tabela_mut(id) {
        mudanca(t);
    }
}
// #endregion

// O nome de uma tabela sem schema quando outra tem o mesmo nome: no Postgres (e no .sql sem
// banco definido) ela está no public; nos outros, o nome sozinho
fn nome_sem_schema(d: &crate::modulos::banco::modelo::Diagrama, nome: &str) -> String {
    if matches!(d.origem.as_str(), "mysql" | "sqlserver" | "sqlite") { nome.to_string() } else { format!("public.{nome}") }
}
