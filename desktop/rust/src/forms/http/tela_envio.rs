//! Envio: os auxiliares da tela do HTTP.

#[allow(unused_imports)]
use super::*;

impl FrmHttp {
    // Cancela a espera: a tela volta na hora e a resposta, se chegar, é descartada (o ureq não
    // interrompe uma requisição em andamento; o socket fecha sozinho no prazo)
    pub(super) fn cancelar_envio(&mut self, ui: &mut Ui) {
        self.data.geracao += 1;
        if let Some(sinal) = self.data.cancelar_envio.take() {
            sinal.store(true, std::sync::atomic::Ordering::SeqCst);
        }
        self.enviando(ui, None);
        // Um script esperando o sim de produção: a barra fecha e vale como "não"
        if matches!(self.data.confirmar, Some(Acao::ScriptPergunta(_))) {
            self.fechar_confirmacao(ui);
        }
        self.lblStatus.set_text(ui, "Cancelado.");
        self.log(ui, "Envio cancelado; a resposta, se vier, será ignorada.");
    }

    // Enquanto espera, o Enviar vira Cancelar (um clique nunca dispara outra requisição)
    pub(super) fn enviando(&mut self, ui: &mut Ui, requisicao: Option<String>) {
        self.data.em_voo = requisicao;
        let ws = self.requisicao_atual().is_some_and(|r| r.method == "WS");
        self.modo_ws(ui, ws);
    }

    // Guarda a resposta (ou o erro) da requisição, substituindo a anterior dela
    pub(super) fn guardar_resposta(&mut self, id: &str, resultado: Result<Resposta, String>) {
        self.data.ultimas.retain(|(i, _)| i != id);
        // Memória: só as 2 últimas guardam um corpo grande inteiro (8 envios de 5,7 MB
        // deixavam o app em 240 MB); as mais antigas viram um aviso para enviar de novo
        let total = self.data.ultimas.len();
        for (_, guardada) in self.data.ultimas.iter_mut().take(total.saturating_sub(1)) {
            if let Ok(r) = guardada
                && r.corpo.len() > Self::CORPO_GUARDADO
            {
                let tamanho =
                    format!("{:.1}", r.corpo.len() as f64 / 1_048_576.0).replace('.', ",");
                *guardada = Err(format!(
                    "{}A resposta ({tamanho} MB) não ficou guardada, para economizar memória.",
                    Self::DESCARTADA
                ));
            }
        }
        self.data.ultimas.push((id.to_string(), resultado));
        let sobra = self
            .data
            .ultimas
            .len()
            .saturating_sub(Self::RESPOSTAS_GUARDADAS);
        self.data.ultimas.drain(..sobra);
    }

    // Mostra o que a requisição aberta já tem: envio em andamento, resposta ou erro guardado
    pub(super) fn restaurar_resposta(&mut self, ui: &mut Ui) {
        let Some(atual) = self.data.atual.clone() else {
            return;
        };
        if self.data.em_voo.as_ref() == Some(&atual) {
            self.lblStatus.set_text(ui, "Enviando…");
            estados::mostrar(
                ui,
                self.estResposta.id(),
                self.memResposta.id(),
                Estado::Carregando("Esperando a resposta (Cancelar interrompe a espera)."),
            );
            return;
        }
        let guardada = self
            .data
            .ultimas
            .iter()
            .find(|(i, _)| *i == atual)
            .map(|(_, r)| r.clone());
        match guardada {
            Some(Ok(resposta)) => self.mostrar_resposta(ui, resposta),
            Some(Err(aviso)) if aviso.starts_with(Self::DESCARTADA) => {
                // Descartada para economizar memória: informação, com "Enviar de novo"
                let aviso = &aviso[Self::DESCARTADA.len()..];
                self.mostrar_sem_resposta(ui);
                estados::mostrar(
                    ui,
                    self.estResposta.id(),
                    self.memResposta.id(),
                    Estado::Info {
                        titulo: "Resposta não guardada",
                        texto: aviso,
                        acao: "Enviar de novo",
                    },
                );
                self.lblStatus.set_text(ui, aviso);
            }
            Some(Err(erro)) => {
                self.mostrar_sem_resposta(ui);
                estados::mostrar(
                    ui,
                    self.estResposta.id(),
                    self.memResposta.id(),
                    Estado::Erro(&erro),
                );
                self.lblStatus.set_text(ui, format!("✖ {erro}"));
            }
            None => {}
        }
    }

    // Guarda o envio no histórico do workspace
    pub(super) fn registrar_historico(&mut self, id: &str, metodo: &str, url: &str, status: i64) {
        let nome = modelo::achar(&self.data.banco.collection, id)
            .map(|n| n.name.clone())
            .unwrap_or_default();
        let workspace = modelo::caminho(&self.data.banco.collection, id)
            .first()
            .map(|w| w.id.clone());
        let Some(w) =
            workspace.and_then(|w| modelo::achar_mut(&mut self.data.banco.collection, &w))
        else {
            return;
        };
        let config = w.workspace_config.get_or_insert_with(Default::default);
        config.history.insert(
            0,
            Historico {
                id: modelo::novo_id(),
                request_id: id.to_string(),
                request_name: nome,
                method: metodo.to_string(),
                url: url.to_string(),
                timestamp: crate::compartilhado::datas::agora_iso(),
                status,
            },
        );
        config.history.truncate(HISTORICO_MAXIMO);
    }

    // Guarda no workspace os cookies que a resposta trouxe
    pub(super) fn guardar_cookies(&mut self, id: &str, resposta: &Resposta) {
        let Some(pote) = resposta.cookies.clone() else {
            return;
        };
        let workspace = modelo::caminho(&self.data.banco.collection, id)
            .first()
            .map(|w| w.id.clone());
        if let Some(w) = workspace.and_then(|w| modelo::achar_mut(&mut self.data.banco.collection, &w)) {
            let config = w.workspace_config.get_or_insert_with(Default::default);
            config.cookies = (!pote.cookies.is_empty()).then_some(pote);
        }
    }

    // Roda os testes da requisição na resposta e mostra o placar no console e no status
    pub(super) fn rodar_testes(
        &mut self,
        ui: &mut Ui,
        id: &str,
        testes: &runner::Passo,
        resposta: &Resposta,
    ) {
        if testes.assercoes.is_empty() && testes.extracoes.is_empty() {
            self.data.testes = None;
            return;
        }
        let r = runner::testar_resposta(testes, resposta, &mut self.data.banco, id);
        let mut linhas = Vec::new();
        for a in &r.assercoes {
            linhas.push(format!(
                "{} {}{}",
                if a.passou { "✔" } else { "✖" },
                a.assercao,
                if a.detalhe.is_empty() { String::new() } else { format!(" ({})", a.detalhe) }
            ));
        }
        for g in &r.gravacoes {
            linhas.push(format!("→ {} = {} ({})", g.variavel, crate::compartilhado::texto::valor(&g.valor), g.onde));
        }
        for a in &r.avisos {
            linhas.push(format!("⚠ {a}"));
        }
        let (ok, total) = r.placar();
        let titulo = format!("Testes: {ok} de {total} passaram");
        self.log(ui, &titulo);
        for l in &linhas {
            self.log(ui, &format!("  {l}"));
        }
        self.data.testes = Some((id.to_string(), titulo, linhas.join("\n")));
        self.mostrar_resultado_testes(ui);
    }

    // #region Corpos dos eventos
    // Monta e envia a requisição aberta em segundo plano
    pub(super) fn enviar_requisicao(&mut self, ui: &mut Ui) {
        let (Some(id), Some(r)) = (self.data.atual.clone(), self.requisicao_atual().cloned())
        else {
            return;
        };
        if self.data.em_voo.as_ref() == Some(&id) {
            return self.cancelar_envio(ui);
        }
        if let Some(outra) = self.data.em_voo.clone() {
            let nome = modelo::achar(&self.data.banco.collection, &outra)
                .map_or(String::new(), |n| n.name.clone());
            return self.aviso(
                ui,
                &format!(
                    "⚠ \"{nome}\" ainda está sendo enviada: espere a resposta ou cancele nela."
                ),
            );
        }
        if r.method == "WS" || (self.data.ws.is_some() && self.ws_aberto()) {
            return self.alternar_ws(ui, id, r);
        }
        self.confirmar_numeros(ui);
        let Some(r) = self.requisicao_atual().cloned() else {
            return;
        };
        // Produção: POST, PUT, PATCH e DELETE só depois de confirmar
        if self.pedir_confirmacao_producao(ui, &id, &r) {
            return;
        }
        // Scripts de antes (ligados no workspace): rodam e o envio volta aqui depois
        if self.rodar_scripts_antes(ui, &id, &r) {
            return;
        }
        let mut r = r;
        if let Some((pronto, pedido)) = self.data.scripts_prontos.take()
            && pronto == id
            && let Some(p) = pedido
        {
            crate::modulos::http::script_fila::aplicar_pedido(&mut r, &p);
            self.log(ui, &format!("  scripts mudaram a requisição: {} {}", p.method, p.url));
        }
        // Os "definir" da aba Testes rodam antes de montar (pré-requisição)
        let testes = match runner::ler_testes(r.test_script.as_deref().unwrap_or("")) {
            Ok(t) => t,
            Err(erros) => {
                return self.falha_antes_do_envio(ui, &format!("Testes: {}", erros.join(" ")));
            }
        };
        for g in runner::definir_antes(&testes, &mut self.data.banco, &id) {
            self.log(
                ui,
                &format!("→ {} = {} ({})", g.variavel, crate::compartilhado::texto::valor(&g.valor), g.onde),
            );
        }
        let mut pedido = match montagem::montar(&self.data.banco, &id, &r) {
            Ok(p) => p,
            Err(erro) => return self.falha_antes_do_envio(ui, &erro),
        };
        // Cookies do workspace (desligáveis na aba Opções)
        if r.options.cookies != Some(false) {
            pedido.cookies = Some(
                self.workspace_atual()
                    .and_then(|w| w.workspace_config.as_ref())
                    .and_then(|c| c.cookies.clone())
                    .unwrap_or_default(),
            );
        }
        if let Some(ambiente) = self.ambiente_do_atual() {
            self.log(ui, &format!("Ambiente: {}", nome_ambiente(&ambiente)));
        }
        // JSON inválido e header sem ":" não impedem o envio, mas avisam
        let avisos = montagem::avisos(&r, &pedido);
        for aviso in &avisos {
            self.log(ui, &format!("⚠ {aviso}"));
        }
        if pedido.sem_valor.is_empty() {
            match avisos.first() {
                Some(a) => self.aviso(ui, &format!("⚠ {a}")),
                None => self.aviso(ui, ""),
            }
        } else {
            let nomes: Vec<String> = pedido
                .sem_valor
                .iter()
                .map(|n| format!("{{{{{n}}}}}"))
                .collect();
            let aviso = format!(
                "⚠ Sem valor: {}. Elas vão como texto; defina-as no ambiente, na pasta ou nas globais.",
                nomes.join(", ")
            );
            self.log(ui, &aviso);
            self.aviso(ui, &aviso);
        }
        // Segredo nunca aparece em tela, console nem histórico
        let segredos = montagem::segredos_do_envio(&self.data.banco, &id, &r);
        let url_vista = montagem::mascarar(&pedido.url, &segredos);
        self.log(
            ui,
            &format!(
                "▶ {} {}",
                pedido.metodo,
                crate::compartilhado::texto::valor(&url_vista)
            ),
        );
        // Envio novo: o status do download antigo desta requisição sai
        if self.data.ultimo_download.as_ref().is_some_and(|(d, _)| d == &id) {
            self.data.ultimo_download = None;
        }
        self.data.geracao += 1;
        let geracao = self.data.geracao;
        self.enviando(ui, Some(id.clone()));
        // Proxy: o Console diz por onde o pedido sai (sem a senha do proxy)
        if let Some(p) = pedido.opcoes.proxy.as_deref().map(str::trim).filter(|p| !p.is_empty()) {
            let sem_senha = match p.split_once("://") {
                Some((e, r)) => format!("{e}://{}", r.rsplit_once('@').map_or(r, |(_, h)| h)),
                None => p.rsplit_once('@').map_or(p, |(_, h)| h).to_string(),
            };
            self.log(ui, &format!("  via proxy {}", crate::compartilhado::texto::valor(&sem_senha)));
        }
        // O aviso do envio anterior não vale para este
        if self.lblAviso.text(ui).starts_with('✖') {
            self.aviso(ui, "");
        }
        self.lblStatus.set_text(
            ui,
            format!(
                "Enviando {} {}…",
                pedido.metodo,
                crate::compartilhado::texto::valor(&url_vista)
            ),
        );
        let dono = self.form.id();
        let (metodo, url) = (pedido.metodo.clone(), url_vista.clone());
        // O Cancelar liga este sinal: o download do corpo para no pedaço seguinte
        let cancelar = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.data.cancelar_envio = Some(cancelar.clone());
        ui.background(
            dono,
            move || envio::enviar_cancelavel(&pedido, envio::PRAZO_PADRAO, &cancelar),
            move |ui, resultado| {
                ui.with_form::<FrmHttp>(dono, move |form, ui| {
                    if form.data.geracao != geracao {
                        return;
                    }
                    form.enviando(ui, None);
                    let status = resultado.as_ref().map_or(0, |r| i64::from(r.status));
                    form.registrar_historico(&id, &metodo, &url, status);
                    match &resultado {
                        Ok(resposta) => {
                            form.log(ui, &format!("◀ {}", exibicao::status(resposta)));
                            form.guardar_cookies(&id, resposta);
                            form.rodar_testes(ui, &id, &testes, resposta);
                            form.rodar_scripts_depois(ui, &id, resposta);
                        }
                        Err(erro) => form.log(ui, &format!("✖ {erro}")),
                    }
                    form.guardar_resposta(&id, resultado);
                    if form.data.atual.as_deref() == Some(id.as_str()) {
                        form.restaurar_resposta(ui);
                    } else {
                        let nome = modelo::achar(&form.data.banco.collection, &id)
                            .map_or(String::new(), |n| n.name.clone());
                        crate::compartilhado::avisos::sucesso(
                            ui,
                            "Resposta recebida",
                            &format!("{nome}: abra a requisição para ver."),
                        );
                    }
                    form.mostrar_historico(ui);
                    form.agendar_gravacao(ui);
                });
            },
        );
    }
    // #endregion
}
