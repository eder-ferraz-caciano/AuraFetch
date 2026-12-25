//! Runner: os auxiliares da tela do HTTP.

#[allow(unused_imports)]
use super::*;

impl FrmHttp {
    // Abre o Runner do nó (pasta ou workspace): o painel vai para a aba dele e é preenchido
    pub(super) fn abrir_runner(&mut self, ui: &mut Ui, no: &No) {
        let aba = if no.tipo == "folder" {
            self.tabRunnerPasta.id()
        } else {
            self.tabRunnerWorkspace.id()
        };
        let _ = ui.set_parent(self.pnlRunner.id(), Some(aba));
        let texto = if no.tipo == "folder" {
            no.folder_config.as_ref().and_then(|c| c.runner.clone())
        } else {
            no.workspace_config.as_ref().and_then(|c| c.runner.clone())
        };
        self.memRunner
            .set_text(ui, texto.clone().unwrap_or_default());
        // O primeiro item é o rótulo; os outros, as requisições daqui de dentro
        let nomes: Vec<String> = std::iter::once(ROTULO_INSERIR_PASSO.to_string())
            .chain(runner::nomes_de_requisicoes(&self.data.banco, &no.id))
            .collect();
        self.cmbRunnerPasso.set_items(ui, &nomes);
        self.cmbRunnerPasso.set_item_index(ui, 0);
        // Script antigo guardado: não roda mais, precisa virar passos
        // Script antigo guardado na pasta, ou linhas que a conversão deixou comentadas
        let antigo = no
            .folder_config
            .as_ref()
            .and_then(|c| c.setup_script.as_deref())
            .is_some_and(|t| !t.trim().is_empty())
            || texto
                .as_deref()
                .is_some_and(|t| t.contains("# não convertido:"));
        self.lblRunnerAviso.set_text(
            ui,
            if antigo {
                "⚠ Há script JavaScript antigo aqui (da pasta ou das requisições), guardado sem executar: o que ficou como \"# não convertido\" precisa ser refeito como passos do Runner."
            } else {
                ""
            },
        );
        self.lblRunnerAviso.set_visible(ui, antigo);
        self.mostrar_estado_runner(ui);
    }

    // Botão, resumo e relatório conforme o Runner do nó aberto (rodando, com relatório ou novo)
    pub(super) fn mostrar_estado_runner(&mut self, ui: &mut Ui) {
        let atual = self.data.atual.clone().unwrap_or_default();
        let rodando_aqui = self.data.execucao.as_ref().is_some_and(|e| e.dono == atual);
        let rodando_outro = self.data.execucao.is_some() && !rodando_aqui;
        self.btnRodarRunner
            .set_text(ui, if rodando_aqui { "Parar" } else { "Rodar" });
        let _ = ui.set_prop(
            self.btnRodarRunner.id(),
            "icon",
            if rodando_aqui {
                "material:stop"
            } else {
                "material:play_arrow"
            },
        );
        self.btnRodarRunner.set_enabled(ui, !rodando_outro);
        if let Some(e) = self.data.execucao.as_ref().filter(|e| e.dono == atual) {
            let texto = e.linhas.join("\n");
            self.memRelatorio.set_text(ui, texto);
            let progresso = format!("Rodando… {}/{}", e.feitos, e.total);
            self.lblRunner.set_text(ui, progresso);
            self.btnRelatorio.set_enabled(ui, false);
            return;
        }
        match self.data.relatorio.as_ref().filter(|r| r.dono == atual) {
            Some(r) => {
                let (linhas, resumo) = (r.linhas.join("\n"), runner::resumo(&r.relatorio));
                self.memRelatorio.set_text(ui, linhas);
                self.lblRunner.set_text(ui, resumo);
                self.btnRelatorio.set_enabled(ui, true);
            }
            None => {
                self.memRelatorio.set_text(ui, "");
                self.btnRelatorio.set_enabled(ui, false);
                let texto = self.memRunner.text(ui);
                self.validar_runner(ui, &texto);
                if rodando_outro {
                    self.lblRunner
                        .set_text(ui, "Outro Runner está rodando: espere ele terminar.");
                }
            }
        }
    }

    // Resume no rótulo se o texto do Runner está certo (ou a primeira linha errada)
    pub(super) fn validar_runner(&mut self, ui: &mut Ui, texto: &str) {
        let resumo = if texto.trim().is_empty() {
            "Passos declarativos: requisições, extrações e asserções. Nada de código.".to_string()
        } else {
            match runner::analisar(texto) {
                Ok(p) => format!(
                    "✔ {}{}",
                    crate::compartilhado::texto::plural(p.passos.len(), "passo", "passos"),
                    if p.repetir > 1 {
                        format!(", {} vezes", p.repetir)
                    } else {
                        String::new()
                    }
                ),
                Err(erros) => format!(
                    "✖ {}{}",
                    erros[0],
                    if erros.len() > 1 {
                        format!(" (+{})", erros.len() - 1)
                    } else {
                        String::new()
                    }
                ),
            }
        };
        self.lblRunner.set_text(ui, resumo);
    }

    // O texto tem erros (ou passos sem requisição): lista no relatório, sem rodar nada
    pub(super) fn runner_com_erros(&mut self, ui: &mut Ui, erros: &[String]) {
        self.data.relatorio = None;
        let titulo = format!(
            "✖ O Runner não rodou: {}.",
            crate::compartilhado::texto::plural(erros.len(), "erro", "erros")
        );
        self.lblRunner.set_text(ui, titulo.clone());
        let texto = std::iter::once(titulo)
            .chain(erros.iter().cloned())
            .collect::<Vec<_>>()
            .join("\n");
        self.memRelatorio.set_text(ui, texto);
        self.btnRelatorio.set_enabled(ui, false);
    }

    // Grava as variáveis na coleção, guarda o relatório e avisa
    pub(super) fn runner_terminou(
        &mut self,
        ui: &mut Ui,
        dono: String,
        relatorio: runner::Relatorio,
        gravacoes: Vec<runner::Gravacao>,
    ) {
        self.tmrRunner.set_enabled(ui, false);
        let mut linhas = self
            .data
            .execucao
            .take()
            .map(|e| e.linhas)
            .unwrap_or_default();
        for g in &gravacoes {
            runner::gravar(&mut self.data.banco, &dono, &g.variavel, &g.valor, g.escopo);
        }
        let resumo = runner::resumo(&relatorio);
        linhas.push(String::new());
        linhas.push(resumo.clone());
        self.log(ui, &format!("Runner: {resumo}"));
        if relatorio.passos_com_falha == 0 && !relatorio.interrompido {
            crate::compartilhado::avisos::sucesso(ui, "Runner", &resumo);
        } else {
            crate::compartilhado::avisos::erro(ui, "Runner", &resumo);
        }
        self.data.relatorio = Some(UltimoRelatorio {
            dono: dono.clone(),
            relatorio,
            linhas,
        });
        if !gravacoes.is_empty() {
            self.agendar_gravacao(ui);
        }
        // O nó aberto mostra as variáveis novas (o Runner fica com o relatório)
        if self.data.atual.is_some() {
            let atual = self.data.atual.clone();
            self.abrir(ui, atual);
        }
    }

    // Grava o relatório em JSON (0600: pode ter tokens extraídos)
    pub(super) fn gravar_relatorio(&mut self, ui: &mut Ui, destino: &str) {
        // Só o relatório da pasta (ou workspace) aberta: nunca o de outra
        let Some(r) = self
            .data
            .relatorio
            .as_ref()
            .filter(|r| Some(&r.dono) == self.data.atual.as_ref())
        else {
            return self.aviso_colecao(
                ui,
                "✖ Não há relatório desta pasta para exportar: rode o Runner dela primeiro.",
            );
        };
        let resultado = serde_json::to_string_pretty(&r.relatorio)
            .map_err(|e| e.to_string())
            .and_then(|t| crate::compartilhado::arquivo::gravar_privado(destino, t.as_bytes()));
        match resultado {
            Ok(()) => {
                self.aviso_colecao(ui, &format!("✔ Relatório salvo em {destino}"));
                crate::compartilhado::avisos::sucesso(ui, "Relatório salvo", destino);
            }
            Err(e) => {
                self.aviso_colecao(ui, &format!("✖ Não salvou o relatório: {e}"));
                crate::compartilhado::avisos::erro(ui, "Não salvou o relatório", &e);
            }
        }
    }
}
