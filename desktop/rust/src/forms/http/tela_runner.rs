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
                "⚠ Há script JavaScript antigo aqui (da pasta ou das requisições), comentado aqui; o original está na aba Scripts e roda com os scripts ligados."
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

    // #region Corpos dos eventos
    // Guarda o texto do Runner na pasta ou no workspace aberto
    pub(super) fn guardar_runner(&mut self, ui: &mut Ui, value: String) {
        let novo = Some(value.clone()).filter(|t| !t.trim().is_empty());
        let mudou = self.no_atual_mut().is_some_and(|n| match n.tipo.as_str() {
            "folder" => troca(
                &mut n
                    .folder_config
                    .get_or_insert_with(ConfigPasta::default)
                    .runner,
                novo,
            ),
            "workspace" => troca(
                &mut n
                    .workspace_config
                    .get_or_insert_with(Default::default)
                    .runner,
                novo,
            ),
            _ => false,
        });
        if mudou {
            self.agendar_gravacao(ui);
        }
        let rodando = self
            .data
            .execucao
            .as_ref()
            .is_some_and(|e| Some(&e.dono) == self.data.atual.as_ref());
        if !rodando
            && self
                .data
                .relatorio
                .as_ref()
                .is_none_or(|r| Some(&r.dono) != self.data.atual.as_ref())
        {
            self.validar_runner(ui, &value);
        }
    }

    // Rodar (ou Parar, se este Runner está rodando)
    pub(super) fn rodar_runner(&mut self, ui: &mut Ui) {
        let Some(dono) = self.data.atual.clone() else {
            return;
        };
        if let Some(e) = self.data.execucao.as_ref() {
            if e.dono == dono {
                // Clique duplo em Rodar: o segundo clique não para o que acabou de começar
                if e.inicio.elapsed() < std::time::Duration::from_millis(500) {
                    return;
                }
                e.parar.store(true, std::sync::atomic::Ordering::SeqCst);
                self.lblRunner.set_text(ui, "Parando…");
                return;
            }
            // Outro Runner rodando: diz qual, em vez de não fazer nada
            let outro = modelo::achar(&self.data.banco.collection, &e.dono)
                .map(|n| n.name.clone())
                .unwrap_or_default();
            let aviso = format!(
                "Já há um Runner rodando em \"{}\": pare ou espere ele terminar.",
                crate::compartilhado::texto::valor(&outro)
            );
            self.lblRunner.set_text(ui, aviso.clone());
            crate::compartilhado::avisos::erro(ui, "Runner ocupado", &aviso);
            return;
        }
        let mut texto = self.memRunner.text(ui);
        // Sem nenhum "passo": roda as requisições da pasta, na ordem da árvore (como no Postman)
        if !texto.lines().any(|l| l.trim_start().to_lowercase().starts_with("passo ")) {
            let nomes = runner::nomes_de_requisicoes(&self.data.banco, &dono);
            if !nomes.is_empty() {
                self.log(ui, &format!("Runner sem passos: rodando as {} requisições da pasta, na ordem, sem parar nas falhas (como o Postman).", nomes.len()));
                texto.push_str("\ncontinuar");
                for n in nomes {
                    texto.push_str(&format!("\npasso {n}"));
                }
            }
        }
        let plano = match runner::analisar(&texto) {
            Ok(p) => p,
            Err(erros) => return self.runner_com_erros(ui, &erros),
        };
        let passos = match runner::preparar(&self.data.banco, &dono, &plano) {
            Ok(p) => p,
            Err(erros) => return self.runner_com_erros(ui, &erros),
        };
        // Produção: passos que mudam dados só depois de confirmar (vale uma rodada)
        if self.data.producao_confirmada.as_deref() == Some(dono.as_str()) {
            self.data.producao_confirmada = None;
        } else {
            let em_producao: Vec<String> = passos
                .iter()
                .filter_map(|p| {
                    let no = modelo::achar(&self.data.banco.collection, &p.id)?;
                    let r = no.request.as_ref()?;
                    let (a, _) = montagem::ambiente_efetivo(&self.data.banco, &p.id)?;
                    (a.e_producao() && montagem::metodo_altera(&r.method))
                        .then(|| format!("{} {}", r.method.to_uppercase(), no.name))
                })
                .collect();
            if !em_producao.is_empty() {
                let pergunta = format!(
                    "O Runner vai mudar dados em PRODUÇÃO ({}). Rodar mesmo assim?",
                    em_producao.join(", ")
                );
                self.confirmar(ui, Acao::RodarRunnerEmProducao(dono), &pergunta, "Rodar em produção");
                return;
            }
        }
        let nome = modelo::achar(&self.data.banco.collection, &dono)
            .map(|n| n.name.clone())
            .unwrap_or_default();
        self.log(
            ui,
            &format!("▶ Runner de \"{nome}\": {} passos", passos.len()),
        );
        let parar = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (tx, rx) = std::sync::mpsc::channel();
        let cabecalho = format!(
            "Runner de \"{nome}\" — {}",
            crate::compartilhado::datas::agora_iso()
        );
        self.data.execucao = Some(Execucao {
            dono: dono.clone(),
            parar: parar.clone(),
            eventos: rx,
            linhas: vec![cabecalho, String::new()],
            repeticoes: plano.repetir,
            total: passos.len() * plano.repetir as usize,
            feitos: 0,
            inicio: std::time::Instant::now(),
        });
        let banco = self.data.banco.clone();
        std::thread::spawn(move || {
            runner::executar(
                banco,
                dono,
                nome,
                plano,
                passos,
                parar,
                tx,
                envio::PRAZO_PADRAO,
            );
        });
        self.tmrRunner.set_enabled(ui, true);
        self.mostrar_estado_runner(ui);
    }

    // Lê o andamento do Runner (a cada 100 ms) e fecha quando termina
    pub(super) fn ler_andamento_runner(&mut self, ui: &mut Ui) {
        let Some(e) = self.data.execucao.as_mut() else {
            self.tmrRunner.set_enabled(ui, false);
            return;
        };
        let mut fim = None;
        let mut novas = Vec::new();
        while let Ok(evento) = e.eventos.try_recv() {
            match evento {
                runner::Evento::Passo(r) => {
                    e.feitos += 1;
                    novas.extend(runner::linhas_do_passo(&r, e.repeticoes));
                }
                runner::Evento::Definicoes(d) => novas.extend(runner::linhas_das_definicoes(&d)),
                runner::Evento::Fim(relatorio, gravacoes) => {
                    fim = Some((relatorio, gravacoes));
                    break;
                }
            }
        }
        e.linhas.extend(novas.iter().cloned());
        let dono = e.dono.clone();
        for linha in &novas {
            self.log(ui, linha);
        }
        match fim {
            Some((relatorio, gravacoes)) => self.runner_terminou(ui, dono, relatorio, gravacoes),
            None if !novas.is_empty() && self.data.atual.as_ref() == Some(&dono) => {
                self.mostrar_estado_runner(ui)
            }
            None => {}
        }
    }

    // Escolheu onde salvar o relatório: confirma se já existe
    pub(super) fn salvar_relatorio_em(&mut self, ui: &mut Ui, value: Vec<String>) {
        let Some(destino) = value.into_iter().next() else {
            return;
        };
        if std::path::Path::new(&destino).is_file() {
            let pergunta = format!(
                "Já existe {}. Substituir pelo relatório?",
                crate::compartilhado::arquivo::nome_para_mensagem("", &destino)
            );
            self.aviso_colecao(ui, "");
            return self.confirmar(
                ui,
                Acao::SobrescreverRelatorio(destino),
                &pergunta,
                "Substituir",
            );
        }
        self.gravar_relatorio(ui, &destino);
    }
    // #endregion
}
