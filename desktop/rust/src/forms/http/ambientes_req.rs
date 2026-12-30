//! Ambiente por requisição e por pasta: o seletor na barra da URL, o padrão da pasta, os
//! valores da pasta só para um ambiente e a faixa vermelha de produção.

#[allow(unused_imports)]
use super::*;

impl FrmHttp {
    // #region Seletores
    // O texto do "Herdar" com o ambiente que viria e de onde
    fn rotulo_herdar(&self, id_herdado_de: &str) -> String {
        match montagem::ambiente_efetivo(&self.data.banco, id_herdado_de) {
            Some((a, origem)) => {
                let de = match origem {
                    montagem::OrigemAmbiente::Pasta => "da pasta",
                    _ => "do workspace",
                };
                format!("Herdar ({} {de})", a.name)
            }
            None => "Herdar (sem ambiente)".into(),
        }
    }

    // Enche um combo com "Herdar (…)" e os ambientes do workspace e marca o escolhido
    fn encher_combo_ambiente(
        &self,
        ui: &mut Ui,
        combo: crate::generated::ComboBox,
        herdar: String,
        escolhido: Option<&str>,
    ) {
        let ambientes = self.ambientes();
        let mut itens = vec![herdar];
        itens.extend(ambientes.iter().map(|a| {
            if a.e_producao() {
                format!("{} ● produção", a.name)
            } else {
                a.name.clone()
            }
        }));
        combo.set_items(ui, &itens);
        let indice = escolhido
            .and_then(|e| ambientes.iter().position(|a| a.id == e))
            .map_or(0, |i| i + 1);
        combo.set_item_index(ui, indice as i64);
    }

    // O seletor da requisição aberta e a faixa de produção
    pub(super) fn mostrar_ambiente_req(&mut self, ui: &mut Ui) {
        let Some(id) = self.data.atual.clone() else {
            return;
        };
        let escolhido = self.requisicao_atual().and_then(|r| r.environment_id.clone());
        // O "Herdar" mostra o que viria sem a escolha desta requisição
        let herdar = match self.pai_de(&id) {
            Some(pai) => self.rotulo_herdar(&pai),
            None => "Herdar".into(),
        };
        self.encher_combo_ambiente(ui, self.cmbAmbienteReq, herdar, escolhido.as_deref());
        self.atualizar_faixa_producao(ui);
    }

    // A faixa vermelha quando a requisição aberta roda em produção
    pub(super) fn atualizar_faixa_producao(&mut self, ui: &mut Ui) {
        let producao = self
            .data
            .atual
            .as_deref()
            .filter(|_| self.requisicao_atual().is_some())
            .and_then(|id| montagem::ambiente_efetivo(&self.data.banco, id))
            .filter(|(a, _)| a.e_producao());
        match producao {
            Some((a, _)) => {
                self.lblFaixaProd.set_text(
                    ui,
                    format!(
                        "PRODUÇÃO · \"{}\" · POST, PUT, PATCH e DELETE pedem confirmação antes de enviar",
                        a.name
                    ),
                );
                self.pnlFaixaProd.set_visible(ui, true);
            }
            None => self.pnlFaixaProd.set_visible(ui, false),
        }
    }

    // O padrão da pasta aberta e o combo dos valores por ambiente
    pub(super) fn mostrar_ambiente_pasta(&mut self, ui: &mut Ui, no: &No) {
        let escolhido = no.folder_config.as_ref().and_then(|c| c.environment_id.clone());
        let herdar = match self.pai_de(&no.id) {
            Some(pai) => self.rotulo_herdar(&pai),
            None => "Herdar".into(),
        };
        self.encher_combo_ambiente(ui, self.cmbAmbientePasta, herdar, escolhido.as_deref());
        let mut itens = vec!["Todos os ambientes".to_string()];
        itens.extend(self.ambientes().iter().map(|a| format!("Só em {}", a.name)));
        self.cmbVarPastaAmbiente.set_items(ui, &itens);
        self.cmbVarPastaAmbiente.set_item_index(ui, 0);
        self.mostrar_variaveis_pasta(ui);
    }

    // O ambiente escolhido no combo "Valores para" (None: todos)
    pub(super) fn ambiente_das_variaveis_pasta(&self, ui: &Ui) -> Option<Ambiente> {
        let i = self.cmbVarPastaAmbiente.item_index(ui);
        (i > 0).then(|| self.ambientes().get(i as usize - 1).cloned()).flatten()
    }

    // As variáveis da pasta no editor: as gerais ou as só de um ambiente
    pub(super) fn mostrar_variaveis_pasta(&mut self, ui: &mut Ui) {
        let Some(no) = self
            .data
            .atual
            .as_deref()
            .and_then(|id| modelo::achar(&self.data.banco.collection, id))
            .cloned()
        else {
            return;
        };
        let c = no.folder_config.unwrap_or_default();
        let lista = match self.ambiente_das_variaveis_pasta(ui) {
            None => c.variables.unwrap_or_default(),
            Some(a) => c
                .environment_overrides
                .unwrap_or_default()
                .into_iter()
                .find(|o| o.id == a.id || o.name == a.name)
                .map(|o| o.variables)
                .unwrap_or_default(),
        };
        self.memVariaveisPasta
            .set_text(ui, pares::escrever_variaveis(&lista));
    }

    // Gravou o editor de variáveis da pasta: na lista certa (geral ou do ambiente)
    pub(super) fn gravar_variaveis_pasta(&mut self, ui: &mut Ui, texto: &str) -> bool {
        let ambiente = self.ambiente_das_variaveis_pasta(ui);
        self.alterar_pasta(|c| match &ambiente {
            None => {
                let novas = pares::ler_variaveis(texto, c.variables.as_deref().unwrap_or_default());
                troca(&mut c.variables, Some(novas))
            }
            Some(a) => {
                let sobre = c.environment_overrides.get_or_insert_with(Vec::new);
                let pos = match sobre.iter().position(|o| o.id == a.id || o.name == a.name) {
                    Some(p) => p,
                    None => {
                        sobre.push(Ambiente {
                            id: a.id.clone(),
                            name: a.name.clone(),
                            variables: Vec::new(),
                            production: None,
                        });
                        sobre.len() - 1
                    }
                };
                let novas = pares::ler_variaveis(texto, &sobre[pos].variables);
                let mudou = troca(&mut sobre[pos].variables, novas);
                sobre.retain(|o| !o.variables.is_empty());
                if sobre.is_empty() {
                    c.environment_overrides = None;
                }
                mudou
            }
        })
    }
    // #endregion

    // #region Produção
    // Envio que muda dados em produção ainda não confirmado? Pede e devolve true (não envia)
    pub(super) fn pedir_confirmacao_producao(&mut self, ui: &mut Ui, id: &str, r: &Requisicao) -> bool {
        if !montagem::metodo_altera(&r.method) {
            return false;
        }
        let Some((a, _)) = montagem::ambiente_efetivo(&self.data.banco, id).filter(|(a, _)| a.e_producao())
        else {
            return false;
        };
        if self.data.producao_confirmada.as_deref() == Some(id) {
            self.data.producao_confirmada = None;
            return false;
        }
        let pergunta = format!(
            "Enviar {} para PRODUÇÃO (\"{}\")? Isso pode mudar dados reais.",
            r.method.to_uppercase(),
            a.name
        );
        self.confirmar(ui, Acao::EnviarEmProducao(id.to_string()), &pergunta, "Enviar em produção");
        true
    }
    // #endregion
}
