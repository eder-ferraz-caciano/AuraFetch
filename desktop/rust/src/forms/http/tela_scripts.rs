//! A aba Scripts (requisição e pasta): os editores de antes e de depois, os exemplos prontos,
//! a chave do workspace e a fila de scripts no envio.

#[allow(unused_imports)]
use super::*;
use crate::modulos::http::exemplos_script::{self, EXEMPLOS};
use crate::modulos::http::script_fila::{self, Fase};

/// Os componentes da aba Scripts de um lugar (requisição ou pasta).
struct Aba {
    pre: crate::generated::CodeEditor,
    pos: crate::generated::CodeEditor,
    exemplo: crate::generated::ComboBox,
    fases: crate::generated::TabControl,
    ligar: crate::generated::Button,
    aviso: crate::generated::Label,
}

impl FrmHttp {
    // #region Mostrar
    // Os componentes da aba da requisição ou da pasta
    fn aba_scripts(&self, pasta: bool) -> Aba {
        if pasta {
            Aba {
                pre: self.memPrePasta,
                pos: self.memPosPasta,
                exemplo: self.cmbExemploPasta,
                fases: self.tabScriptsFasePasta,
                ligar: self.btnLigarScriptsPasta,
                aviso: self.lblScriptsAvisoPasta,
            }
        } else {
            Aba {
                pre: self.memPre,
                pos: self.memPos,
                exemplo: self.cmbExemplo,
                fases: self.tabScriptsFase,
                ligar: self.btnLigarScripts,
                aviso: self.lblScriptsAviso,
            }
        }
    }

    // Os scripts estão ligados no workspace do nó aberto?
    pub(super) fn scripts_ligados(&self) -> bool {
        self.data
            .atual
            .as_deref()
            .is_some_and(|id| script_fila::ligados(&self.data.banco, id))
    }

    // Enche a aba com os scripts do nó aberto
    pub(super) fn mostrar_scripts(&mut self, ui: &mut Ui, pasta: bool, pre: &str, pos: &str) {
        let aba = self.aba_scripts(pasta);
        aba.pre.set_text(ui, pre);
        aba.pos.set_text(ui, pos);
        aba.exemplo.set_items(ui, &exemplos_script::itens_combo());
        aba.exemplo.set_item_index(ui, 0);
        self.mostrar_chave_scripts(ui);
    }

    // O aviso e o botão de ligar, nas duas abas
    pub(super) fn mostrar_chave_scripts(&mut self, ui: &mut Ui) {
        let ligados = self.scripts_ligados();
        for pasta in [false, true] {
            let aba = self.aba_scripts(pasta);
            aba.ligar.set_text(
                ui,
                if ligados { "Desligar scripts" } else { "Ligar scripts no workspace" },
            );
            aba.aviso.set_text(
                ui,
                if ligados {
                    "Ligados neste workspace: rodam isolados (sem rede, arquivos nem processos, até 30 s), primeiro os das pastas, da raiz para dentro, depois o da requisição."
                } else {
                    "Desligados neste workspace: o que estiver escrito aqui não roda até você ligar."
                },
            );
        }
    }
    // #endregion

    // #region Corpos dos eventos
    // Mudou um dos editores de script
    pub(super) fn gravar_script(&mut self, ui: &mut Ui, pasta: bool, fase: Fase, texto: String) {
        let novo = Some(texto).filter(|t| !t.trim().is_empty());
        let mudou = if pasta {
            self.alterar_pasta(|c| match fase {
                Fase::Antes => troca(&mut c.pre_request_script, novo),
                Fase::Depois => troca(&mut c.post_response_script, novo),
            })
        } else {
            self.alterar(|r| match fase {
                Fase::Antes => troca(&mut r.pre_request_script, novo),
                Fase::Depois => troca(&mut r.post_response_script, novo),
            })
        };
        if mudou {
            self.agendar_gravacao(ui);
        }
    }

    // Escolheu um exemplo: entra no fim do editor da fase dele, que fica à vista
    pub(super) fn inserir_exemplo(&mut self, ui: &mut Ui, pasta: bool) {
        let aba = self.aba_scripts(pasta);
        let i = aba.exemplo.item_index(ui);
        let Some(e) = usize::try_from(i - 1).ok().and_then(|i| EXEMPLOS.get(i)) else {
            return;
        };
        let (editor, indice) = match e.fase {
            Fase::Antes => (aba.pre, 0),
            Fase::Depois => (aba.pos, 1),
        };
        let atual = editor.text(ui);
        let novo = if atual.trim().is_empty() {
            e.codigo.to_string()
        } else {
            format!("{}\n\n{}", atual.trim_end(), e.codigo)
        };
        aba.fases.set_tab_index(ui, indice);
        editor.set_text(ui, novo.clone());
        self.gravar_script(ui, pasta, e.fase, novo);
        aba.exemplo.set_item_index(ui, 0);
        if !self.scripts_ligados() {
            self.aviso(ui, "⚠ Exemplo inserido, mas os scripts estão desligados neste workspace: clique em \"Ligar scripts no workspace\".");
        }
    }

    // Liga ou desliga os scripts no workspace do nó aberto
    pub(super) fn alternar_scripts(&mut self, ui: &mut Ui) {
        let ligar = !self.scripts_ligados();
        if let Some(c) = self
            .workspace_atual_mut()
            .and_then(|w| w.workspace_config.as_mut())
        {
            c.scripts_enabled = ligar.then_some(true);
        }
        self.log(ui, if ligar { "Scripts ligados neste workspace" } else { "Scripts desligados neste workspace" });
        self.mostrar_chave_scripts(ui);
        self.gravar_agora(ui);
    }
    // #endregion

    // #region Envio
    // Antes de montar: roda os scripts de antes em segundo plano e devolve true (o envio
    // continua sozinho quando terminarem); false: não há o que rodar
    pub(super) fn rodar_scripts_antes(&mut self, ui: &mut Ui, id: &str, r: &Requisicao) -> bool {
        if self.data.scripts_prontos.as_ref().is_some_and(|(i, _)| i == id)
            || !script_fila::ligados(&self.data.banco, id)
        {
            return false;
        }
        let itens = script_fila::fila(&self.data.banco, id, Fase::Antes);
        if itens.is_empty() {
            return false;
        }
        let ctx = script_fila::contexto(&self.data.banco, id);
        let ambiente_id = ctx.ambiente.as_ref().map(|a| a.id.clone());
        let pedido = script_fila::pedido_de(r);
        let nome = modelo::achar(&self.data.banco.collection, id).map(|n| n.name.clone()).unwrap_or_default();
        self.log(ui, &format!("Scripts antes do envio: {}", itens.len()));
        self.lblStatus.set_text(ui, "Rodando os scripts de antes do envio…");
        self.enviando(ui, Some(id.to_string()));
        let dono = self.form.id();
        let id = id.to_string();
        self.data.geracao += 1;
        let geracao = self.data.geracao;
        ui.background(
            dono,
            move || script_fila::rodar(ctx, &itens, Fase::Antes, &nome, Some(pedido), None),
            move |ui, (feitos, pedido)| {
                ui.with_form::<FrmHttp>(dono, move |form, ui| {
                    if form.data.geracao != geracao {
                        return;
                    }
                    form.enviando(ui, None);
                    let erro = form.registrar_scripts(ui, &id, ambiente_id.as_deref(), &feitos);
                    if let Some(erro) = erro {
                        return form.falha_antes_do_envio(ui, &erro);
                    }
                    if form.data.atual.as_deref() != Some(id.as_str()) {
                        return;
                    }
                    form.data.scripts_prontos = Some((id, pedido));
                    form.enviar_requisicao(ui);
                });
            },
        );
        true
    }

    // Depois da resposta: roda os scripts de depois em segundo plano
    pub(super) fn rodar_scripts_depois(&mut self, ui: &mut Ui, id: &str, resposta: &Resposta) {
        if !script_fila::ligados(&self.data.banco, id) {
            return;
        }
        let itens = script_fila::fila(&self.data.banco, id, Fase::Depois);
        if itens.is_empty() {
            return;
        }
        let ctx = script_fila::contexto(&self.data.banco, id);
        let ambiente_id = ctx.ambiente.as_ref().map(|a| a.id.clone());
        let pedido = modelo::achar(&self.data.banco.collection, id)
            .and_then(|n| n.request.as_ref())
            .map(script_fila::pedido_de);
        let nome = modelo::achar(&self.data.banco.collection, id).map(|n| n.name.clone()).unwrap_or_default();
        let resposta = script_fila::resposta_de(resposta);
        let dono = self.form.id();
        let id = id.to_string();
        ui.background(
            dono,
            move || script_fila::rodar(ctx, &itens, Fase::Depois, &nome, pedido, Some(resposta)),
            move |ui, (feitos, _)| {
                ui.with_form::<FrmHttp>(dono, move |form, ui| {
                    if let Some(erro) = form.registrar_scripts(ui, &id, ambiente_id.as_deref(), &feitos) {
                        form.log(ui, &format!("✖ {erro}"));
                        if form.data.atual.as_deref() == Some(id.as_str()) {
                            form.aviso(ui, &format!("⚠ {erro}"));
                        }
                    }
                    form.agendar_gravacao(ui);
                });
            },
        );
    }

    // Grava as variáveis, escreve os logs e os testes no console; devolve o erro, se parou
    fn registrar_scripts(
        &mut self,
        ui: &mut Ui,
        id: &str,
        ambiente_id: Option<&str>,
        feitos: &[script_fila::Feito],
    ) -> Option<String> {
        script_fila::gravar(&mut self.data.banco, id, ambiente_id, feitos);
        let segredos = modelo::achar(&self.data.banco.collection, id)
            .and_then(|n| n.request.clone())
            .map(|r| montagem::segredos_do_envio(&self.data.banco, id, &r))
            .unwrap_or_default();
        let mut erro = None;
        let mut placar = (0, 0);
        let mut linhas = Vec::new();
        for f in feitos {
            for l in &f.saida.logs {
                let marca = match l.tipo.as_str() {
                    "error" => "✖ ",
                    "warn" => "⚠ ",
                    "success" => "✔ ",
                    _ => "",
                };
                let texto = montagem::mascarar(&l.texto, &segredos);
                self.log(ui, &format!("  [{}] {marca}{texto}", f.origem));
            }
            for t in &f.saida.testes {
                placar.1 += 1;
                if t.ok {
                    placar.0 += 1;
                }
                let detalhe = t.erro.as_deref().map(|e| format!(" ({e})")).unwrap_or_default();
                let linha = format!("{} {}{detalhe} [{}]", if t.ok { "✔" } else { "✖" }, t.nome, f.origem);
                self.log(ui, &format!("  {linha}"));
                linhas.push(linha);
            }
            if let Some(e) = &f.saida.erro {
                erro = Some(format!("Script da {}: {e}", f.origem));
            }
        }
        if placar.1 > 0 {
            let titulo = format!("Testes dos scripts: {} de {} passaram", placar.0, placar.1);
            self.log(ui, &titulo);
            // Junto com o resultado da aba Testes deste envio (aparece lá e volta ao reabrir)
            let novo = linhas.join("\n");
            self.data.testes = Some(match self.data.testes.take() {
                Some((i, t, l)) if i == id => (i, format!("{t} · {titulo}"), format!("{l}\n{novo}")),
                _ => (id.to_string(), titulo, novo),
            });
            self.mostrar_resultado_testes(ui);
        }
        self.mostrar_ambiente_editado(ui, self.data.ambiente_editado.clone());
        erro
    }
    // #endregion
}
