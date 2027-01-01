//! WebSocket: os auxiliares da tela do HTTP.

#[allow(unused_imports)]
use super::*;

impl FrmHttp {
    // Conecta o WebSocket da requisição aberta (ou desconecta, se já está conectado)
    pub(super) fn alternar_ws(&mut self, ui: &mut Ui, id: String, r: Requisicao) {
        // Desconectar vale em qualquer estado (conectando, conectado ou travado): fecha e libera já
        if let Some(c) = self.data.ws.take() {
            let _ = c.comandos.send(websocket::Comando::Fechar);
            let era_esta = self.ws_aberto();
            // A conexão era de outra requisição: o histórico dela diz por que fechou
            let motivo = if era_esta {
                "Desconectado.".to_string()
            } else {
                format!(
                    "Desconectado: a requisição \"{}\" conectou (uma conexão WebSocket por vez).",
                    crate::compartilhado::texto::valor(&r.name)
                )
            };
            self.log(ui, &format!("WebSocket: {motivo}"));
            self.anotar_ws(ui, "info", &motivo);
            self.ws_terminou(ui, "Desconectado");
            // Era a conexão de outra requisição (uma por vez): fecha aquela e conecta esta
            if era_esta {
                return;
            }
            self.redesenhar_arvore(ui);
        }
        let pedido = match montagem::montar(
            &self.data.banco,
            &id,
            &Requisicao {
                method: "GET".into(),
                body_type: "none".into(),
                ..r.clone()
            },
        ) {
            Ok(p) => p,
            Err(erro) => return self.falha_antes_do_envio(ui, &erro),
        };
        // ureq não monta ws://, mas a montagem só troca variáveis, query e headers
        let url = pedido.url.clone();
        self.log(
            ui,
            &format!(
                "🔌 Conectando em {}",
                crate::compartilhado::texto::valor(&montagem::mascarar(
                    &url,
                    &montagem::segredos_do_envio(&self.data.banco, &id, &r)
                ))
            ),
        );
        // A requisição dona primeiro: a anotação vai para ela, não para a conexão anterior
        self.data.ws_req = Some(id.clone());
        self.anotar_ws(ui, "info", &format!("Conectando em {url}…"));
        self.data.ws = Some(websocket::conectar(
            &url,
            &pedido.headers,
            envio::PRAZO_PADRAO,
        ));
        self.data.ws_req = Some(id);
        self.btnEnviar.set_text(ui, "Desconectar");
        self.lblStatus.set_text(ui, "Conectando…");
        self.tmrWs.set_enabled(ui, true);
    }

    // A requisição do WebSocket é a que está aberta no editor
    pub(super) fn ws_aberto(&self) -> bool {
        self.data.ws_req.is_some() && self.data.ws_req == self.data.atual
    }

    // A conexão acabou: volta os botões
    pub(super) fn ws_terminou(&mut self, ui: &mut Ui, status: &str) {
        let aberto = self.ws_aberto();
        self.data.ws = None;
        self.data.ws_fechando = None;
        self.data.ws_conectada = false;
        self.tmrWs.set_enabled(ui, false);
        // A requisição aberta é outra: o status e os botões dela não mudam
        if !aberto {
            return;
        }
        self.btnWsEnviar.set_enabled(ui, false);
        self.lblStatus.set_text(ui, status);
        let ws = self.requisicao_atual().is_some_and(|r| r.method == "WS");
        self.btnEnviar
            .set_text(ui, if ws { "Conectar" } else { "Enviar" });
    }

    // Guarda uma mensagem na requisição conectada (as últimas 200) e mostra
    pub(super) fn anotar_ws(&mut self, ui: &mut Ui, tipo: &str, texto: &str) {
        let Some(id) = self.data.ws_req.clone() else {
            return;
        };
        let Some(r) = modelo::achar_mut(&mut self.data.banco.collection, &id)
            .and_then(|n| n.request.as_mut())
        else {
            return;
        };
        let lista = r.ws_messages.get_or_insert_with(Vec::new);
        lista.push(modelo::MensagemWs {
            id: modelo::novo_id(),
            tipo: tipo.into(),
            text: websocket::cortar(texto),
            timestamp: chrono::Utc::now().timestamp_millis(),
        });
        let sobra = lista.len().saturating_sub(WS_MAXIMO);
        lista.drain(..sobra);
        if self.data.atual.as_deref() == Some(id.as_str()) {
            self.mostrar_ws(ui);
        }
        self.agendar_gravacao(ui);
    }

    // Mostra as mensagens da requisição aberta no lugar do corpo da resposta
    pub(super) fn mostrar_ws(&mut self, ui: &mut Ui) {
        let linhas: Vec<String> = self
            .requisicao_atual()
            .and_then(|r| r.ws_messages.clone())
            .unwrap_or_default()
            .iter()
            .map(linha_ws)
            .collect();
        if linhas.is_empty() {
            estados::mostrar(
                ui,
                self.estResposta.id(),
                self.memResposta.id(),
                Estado::Vazio {
                    titulo: "Sem mensagens",
                    texto: "Clique em Conectar; as mensagens enviadas (→) e recebidas (←) aparecem aqui.",
                    icone: "material:swap_horiz",
                },
            );
        } else {
            self.estResposta.set_visible(ui, false);
            self.memResposta.set_visible(ui, true);
        }
        crate::compartilhado::realce::sintaxe_segura(ui, self.memResposta.id(), "", "");
        self.memResposta.set_text(ui, linhas.join("\n"));
        self.btnWsLimpar.set_enabled(ui, !linhas.is_empty());
    }

    // Mostra o editor certo para WS (Params e Headers sim; Body e Auth não)
    pub(super) fn modo_ws(&mut self, ui: &mut Ui, ws: bool) {
        self.pnlWs.set_visible(ui, ws);
        let ligada = self.data.ws.is_some() && self.ws_aberto();
        let conectada = ligada && self.data.ws_conectada;
        self.btnWsEnviar.set_enabled(ui, conectada);
        self.btnEnviar.set_text(
            ui,
            if ligada {
                "Desconectar"
            } else if self.data.em_voo.is_some() && self.data.em_voo == self.data.atual {
                "Cancelar"
            } else if ws {
                "Conectar"
            } else {
                "Enviar"
            },
        );
        let _ = ui.set_prop(
            self.tabCorpoResposta.id(),
            "caption",
            if ws { "Mensagens" } else { "Corpo" },
        );
        self.btnCopiarResposta.set_visible(ui, !ws);
        self.btnSalvarResposta.set_visible(ui, !ws);
        self.btnVirarTeste.set_visible(ui, !ws);
        if ws {
            self.lblStatus.set_text(
                ui,
                if conectada {
                    "✔ Conectado"
                } else if ligada {
                    "Conectando…"
                } else {
                    "WebSocket"
                },
            );
            self.mostrar_ws(ui);
        }
    }

    // #region Corpos dos eventos
    // Lê os eventos da conexão (a cada 100 ms)
    pub(super) fn ler_eventos_ws(&mut self, ui: &mut Ui) {
        let mut eventos = Vec::new();
        for c in [self.data.ws.as_ref(), self.data.ws_fechando.as_ref()]
            .into_iter()
            .flatten()
        {
            while let Ok(e) = c.eventos.try_recv() {
                eventos.push(e);
                if eventos.len() >= 200 {
                    break;
                }
            }
        }
        for evento in eventos {
            match evento {
                websocket::Evento::Conectada(url) => {
                    self.data.ws_conectada = true;
                    if self.ws_aberto() {
                        self.lblStatus.set_text(ui, "✔ Conectado");
                        self.btnWsEnviar.set_enabled(ui, true);
                    }
                    self.log(ui, &format!("✔ WebSocket conectado: {url}"));
                    self.anotar_ws(ui, "info", &format!("Conectado a {url}"));
                }
                websocket::Evento::Recebida(texto) => self.anotar_ws(ui, "received", &texto),
                websocket::Evento::Erro(erro) => {
                    self.log(ui, &format!("✖ WebSocket: {erro}"));
                    self.anotar_ws(ui, "error", &erro);
                    // Erro antes de conectar: a conexão já acabou
                    if !self.data.ws_conectada {
                        self.ws_terminou(ui, "✖ Não conectou");
                    }
                }
                websocket::Evento::Fechada(motivo) => {
                    self.log(ui, &format!("WebSocket: {motivo}"));
                    self.anotar_ws(ui, "info", &motivo);
                    self.ws_terminou(ui, "Desconectado");
                }
            }
        }
    }
    // #endregion
}
