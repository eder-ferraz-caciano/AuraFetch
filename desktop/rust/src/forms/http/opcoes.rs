//! Opções, Testes, OAuth 2, Cookies, Baixar e Abrir: os auxiliares da tela do HTTP.

#[allow(unused_imports)]
use super::*;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::modulos::http::cookies;
use crate::modulos::http::modelo::{OAuth2, Opcoes};
use crate::modulos::http::oauth2;

/// O download em andamento: o progresso, o sinal de cancelar e o arquivo de destino.
pub struct Download {
    pub progresso: Arc<envio::Progresso>,
    pub cancelar: Arc<AtomicBool>,
    pub destino: String,
    /// A requisição do download (o botão só vira Cancelar nela).
    pub requisicao: String,
}

impl FrmHttp {
    // #region Opções
    // Preenche a aba Opções com as da requisição (o que falta mostra o padrão)
    pub(super) fn mostrar_opcoes(&self, ui: &mut Ui, o: &Opcoes) {
        self.nbxTimeout
            .set_value(ui, o.timeout_ms.unwrap_or(0) as f64);
        let seguir = o.follow_redirects.unwrap_or(true);
        self.chkRedirecionar.set_checked(ui, seguir);
        self.nbxMaxRedir
            .set_value(ui, f64::from(o.max_redirects.unwrap_or(5)));
        self.nbxMaxRedir.set_enabled(ui, seguir);
        self.chkTlsInseguro
            .set_checked(ui, o.insecure_tls.unwrap_or(false));
        self.chkCookies.set_checked(ui, o.cookies.unwrap_or(true));
        self.edtProxy
            .set_text(ui, o.proxy.clone().unwrap_or_default());
    }

    // Antes de enviar: o que foi digitado nos números sem Enter também vale
    pub(super) fn confirmar_numeros(&mut self, ui: &mut Ui) {
        let ler = |ui: &Ui, id| {
            ui.get::<aylis::prelude::NumberBox>(id)
                .and_then(|n| n.edit.text.trim().replace(',', ".").parse::<f64>().ok())
        };
        if let Some(ms) = ler(ui, self.nbxTimeout.id()) {
            let ms = ms.clamp(0.0, 600_000.0);
            self.nbxTimeout.set_value(ui, ms);
            let valor = (ms > 0.0).then(|| ms.round() as u64);
            self.alterar_opcoes(ui, |o| o.timeout_ms = valor);
        }
        if let Some(max) = ler(ui, self.nbxMaxRedir.id()) {
            let max = max.clamp(0.0, 50.0).round();
            self.nbxMaxRedir.set_value(ui, max);
            let valor = max as u32;
            self.alterar_opcoes(ui, |o| o.max_redirects = (valor != 5).then_some(valor));
        }
    }

    // Muda as opções da requisição aberta e agenda a gravação
    pub(super) fn alterar_opcoes(&mut self, ui: &mut Ui, mudar: impl FnOnce(&mut Opcoes)) {
        if self.alterar(|r| {
            let antes = r.options.clone();
            mudar(&mut r.options);
            r.options != antes
        }) {
            self.agendar_gravacao(ui);
        }
    }

    // Para a repetição (botão volta a Iniciar)
    pub(super) fn parar_repeticao(&mut self, ui: &mut Ui) {
        self.tmrRepetir.set_enabled(ui, false);
        self.btnRepetir.set_text(ui, "Iniciar");
        self.log(ui, "↻ Repetição parada.");
    }
    // #endregion

    // #region Testes
    // Mostra o roteiro de testes e o resultado do último envio desta requisição
    pub(super) fn mostrar_testes(&self, ui: &mut Ui, r: &Requisicao) {
        self.memTestes
            .set_text(ui, r.test_script.clone().unwrap_or_default());
        self.mostrar_resultado_testes(ui);
    }

    // O placar dos últimos testes, se forem da requisição aberta
    pub(super) fn mostrar_resultado_testes(&self, ui: &mut Ui) {
        let texto = match (&self.data.testes, &self.data.atual) {
            (Some((id, titulo, linhas)), Some(atual)) if id == atual => {
                format!("{titulo}\n{linhas}")
            }
            _ => String::new(),
        };
        self.lblTestes.set_text(ui, texto);
    }
    // #endregion

    // #region OAuth 2
    // Os campos do client credentials, só quando a auth da requisição é OAuth 2
    pub(super) fn mostrar_oauth(&self, ui: &mut Ui, r: &Requisicao) {
        let oauth = r.auth.tipo == "oauth2";
        self.pnlOAuth2.set_visible(ui, oauth);
        if !oauth {
            return;
        }
        let c = r.auth.oauth2_config.clone().unwrap_or_default();
        self.edtOAuthUrl.set_text(ui, c.access_token_url);
        self.edtOAuthId.set_text(ui, c.client_id);
        self.edtOAuthSegredo.set_text(ui, c.client_secret);
        self.edtOAuthEscopo.set_text(ui, c.scope);
    }

    // Muda a configuração OAuth 2 da requisição aberta
    pub(super) fn alterar_oauth(&mut self, ui: &mut Ui, mudar: impl FnOnce(&mut OAuth2) -> bool) {
        if self.alterar(|r| mudar(r.auth.oauth2_config.get_or_insert_with(OAuth2::default))) {
            self.agendar_gravacao(ui);
        }
    }

    // Pede o token em segundo plano e grava no Access token
    pub(super) fn obter_token(&mut self, ui: &mut Ui) {
        let (Some(id), Some(r)) = (self.data.atual.clone(), self.requisicao_atual().cloned())
        else {
            return;
        };
        let config = r.auth.oauth2_config.clone().unwrap_or_default();
        let escopo = montagem::escopo(&self.data.banco, &id);
        self.btnObterToken.set_enabled(ui, false);
        self.log(ui, "Pedindo o token OAuth 2 (client credentials)…");
        let dono = self.form.id();
        ui.background(
            dono,
            move || {
                oauth2::obter_token(&config, &|t: &str| escopo.aplicar(t), envio::PRAZO_PADRAO)
            },
            move |ui, resultado| {
                ui.with_form::<FrmHttp>(dono, move |form, ui| {
                    form.btnObterToken.set_enabled(ui, true);
                    match resultado {
                        Ok(token) => {
                            let valor = token.access_token.clone();
                            let mudou = modelo::achar_mut(&mut form.data.banco.collection, &id)
                                .and_then(|n| n.request.as_mut())
                                .is_some_and(|req| {
                                    campo_auth(&mut req.auth, 1, &valor)
                                });
                            if mudou {
                                form.agendar_gravacao(ui);
                            }
                            if form.data.atual.as_deref() == Some(id.as_str()) {
                                form.edtAuth1.set_text(ui, valor);
                            }
                            let validade = token
                                .expira_em
                                .map(|s| format!(" (vale {s} s)"))
                                .unwrap_or_default();
                            form.log(ui, &format!("✔ Token recebido{validade}."));
                            if form.data.atual.as_deref() == Some(id.as_str()) {
                                form.aviso(ui, &format!("✔ Token recebido{validade}."));
                            }
                            crate::compartilhado::avisos::sucesso(
                                ui,
                                "Token obtido",
                                &format!("O Access token foi preenchido{validade}."),
                            );
                        }
                        Err(erro) => {
                            form.log(ui, &format!("✖ Token: {erro}"));
                            if form.data.atual.as_deref() == Some(id.as_str()) {
                                form.aviso(ui, &format!("✖ Token: {erro}"));
                            }
                            crate::compartilhado::avisos::erro(ui, "Não obteve o token", &erro);
                        }
                    }
                });
            },
        );
    }
    // #endregion

    // #region Cookies
    // Lista os cookies guardados no workspace aberto
    pub(super) fn mostrar_cookies(&self, ui: &mut Ui) {
        let pote = self
            .workspace_atual()
            .and_then(|w| w.workspace_config.as_ref())
            .and_then(|c| c.cookies.clone())
            .unwrap_or_default();
        let lista = cookies::listar(&pote);
        self.memCookies.set_text(
            ui,
            if lista.is_empty() {
                "Nenhum cookie guardado.".to_string()
            } else {
                lista
            },
        );
        self.btnLimparCookies
            .set_enabled(ui, !pote.cookies.is_empty());
    }

    // Apaga todos os cookies do workspace aberto
    pub(super) fn limpar_cookies(&mut self, ui: &mut Ui) {
        if let Some(w) = self.workspace_atual_mut() {
            let config = w.workspace_config.get_or_insert_with(Default::default);
            if config.cookies.take().is_some() {
                self.agendar_gravacao(ui);
            }
        }
        self.mostrar_cookies(ui);
        self.log(ui, "Cookies do workspace apagados.");
    }
    // #endregion

    // #region Baixar
    // Envia a requisição aberta e grava o corpo direto em `destino`, com progresso no status
    pub(super) fn baixar_para(&mut self, ui: &mut Ui, destino: String) {
        if self.data.download.is_some() {
            return self.cancelar_download(ui);
        }
        self.confirmar_numeros(ui);
        let (Some(id), Some(r)) = (self.data.atual.clone(), self.requisicao_atual().cloned())
        else {
            return;
        };
        if r.method == "WS" {
            return self.aviso(ui, "⚠ WebSocket não tem corpo para baixar.");
        }
        let mut pedido = match montagem::montar(&self.data.banco, &id, &r) {
            Ok(p) => p,
            Err(erro) => return self.falha_antes_do_envio(ui, &erro),
        };
        if r.options.cookies != Some(false) {
            pedido.cookies = Some(
                self.workspace_atual()
                    .and_then(|w| w.workspace_config.as_ref())
                    .and_then(|c| c.cookies.clone())
                    .unwrap_or_default(),
            );
        }
        let arquivo = match std::fs::File::create(&destino) {
            Ok(a) => a,
            Err(e) => {
                let erro = format!(
                    "Não criou {destino}: {}",
                    crate::compartilhado::rede::erro_pt(&e.to_string())
                );
                self.aviso(ui, &format!("✖ {erro}"));
                self.lblStatus.set_text(ui, format!("✖ {erro}"));
                return crate::compartilhado::avisos::erro(ui, "Não baixou", &erro);
            }
        };
        let progresso = Arc::new(envio::Progresso::default());
        let cancelar = Arc::new(AtomicBool::new(false));
        self.data.download = Some(Download {
            progresso: progresso.clone(),
            cancelar: cancelar.clone(),
            destino: destino.clone(),
            requisicao: id.clone(),
        });
        self.lblStatus.set_text(ui, "Baixando…");
        self.btnBaixar.set_text(ui, "Cancelar");
        self.tmrBaixar.set_enabled(ui, true);
        self.log(
            ui,
            &format!(
                "▼ {} {} → {destino}",
                pedido.metodo,
                crate::compartilhado::texto::valor(&montagem::mascarar(
                    &pedido.url,
                    &montagem::segredos_do_envio(&self.data.banco, &id, &r)
                ))
            ),
        );
        let dono = self.form.id();
        ui.background(
            dono,
            move || {
                let mut saida = std::io::BufWriter::new(arquivo);
                let r = envio::baixar(&pedido, envio::PRAZO_PADRAO, &cancelar, &mut saida, &progresso);
                let gravou = std::io::Write::flush(&mut saida).map_err(|e| e.to_string());
                r.and_then(|resposta| gravou.map(|()| resposta))
            },
            move |ui, resultado| {
                ui.with_form::<FrmHttp>(dono, move |form, ui| {
                    form.fim_download(ui, &id, resultado);
                });
            },
        );
    }

    // O download acabou (ou falhou): status, aviso e cookies
    fn fim_download(&mut self, ui: &mut Ui, id: &str, resultado: Result<Resposta, String>) {
        let Some(d) = self.data.download.take() else {
            return;
        };
        self.tmrBaixar.set_enabled(ui, false);
        self.btnBaixar.set_text(ui, "Baixar…");
        let aqui = self.data.atual.as_deref() == Some(id);
        let baixados = d.progresso.baixados.load(Ordering::Relaxed);
        match resultado {
            Ok(resposta) => {
                self.guardar_cookies(id, &resposta);
                // Só o status e o tamanho do download (o tempo do envio anterior não entra)
                let texto = format!(
                    "✔ {} · {} gravados em {}",
                    resposta.status,
                    tamanho(baixados),
                    d.destino
                );
                self.log(ui, &format!("◀ {texto}"));
                if aqui {
                    self.lblStatus.set_text(ui, texto.clone());
                }
                self.data.ultimo_download = Some((id.to_string(), texto));
                crate::compartilhado::avisos::sucesso(ui, "Download concluído", &d.destino);
            }
            Err(erro) => {
                // O arquivo parcial não fica parecendo completo
                let _ = std::fs::remove_file(&d.destino);
                self.log(ui, &format!("✖ Download: {erro}"));
                if aqui {
                    self.lblStatus.set_text(ui, format!("✖ Download: {erro}"));
                }
                self.data.ultimo_download = Some((id.to_string(), format!("✖ Download: {erro}")));
                crate::compartilhado::avisos::erro(ui, "Download interrompido", &erro);
            }
        }
        self.agendar_gravacao(ui);
    }

    // O botão Baixar na requisição aberta: Cancelar só na do download em andamento
    pub(super) fn mostrar_botao_baixar(&self, ui: &mut Ui) {
        let nesta = self
            .data
            .download
            .as_ref()
            .is_some_and(|d| self.data.atual.as_deref() == Some(d.requisicao.as_str()));
        self.btnBaixar.set_text(ui, if nesta { "Cancelar" } else { "Baixar…" });
    }

    // Liga o sinal de cancelar o download
    pub(super) fn cancelar_download(&mut self, ui: &mut Ui) {
        if let Some(d) = self.data.download.as_ref() {
            d.cancelar.store(true, Ordering::SeqCst);
            self.lblStatus.set_text(ui, "Cancelando o download…");
        }
    }

    // Mostra o andamento do download no status
    pub(super) fn mostrar_progresso(&mut self, ui: &mut Ui) {
        let Some(d) = self.data.download.as_ref() else {
            self.tmrBaixar.set_enabled(ui, false);
            return;
        };
        if self.data.atual.as_deref() != Some(d.requisicao.as_str()) {
            return;
        }
        let baixados = d.progresso.baixados.load(Ordering::Relaxed);
        let total = d.progresso.total.load(Ordering::Relaxed);
        let texto = if total > 0 {
            format!(
                "Baixando… {} de {} ({}%)",
                tamanho(baixados),
                tamanho(total),
                baixados * 100 / total
            )
        } else {
            format!("Baixando… {}", tamanho(baixados))
        };
        self.lblStatus.set_text(ui, texto);
    }
    // #endregion

    // #region Abrir
    // O corpo pode ser aberto num programa do sistema (PDF, áudio, vídeo, binário)
    pub(super) fn pode_abrir(resposta: &Resposta) -> bool {
        !resposta.corpo.is_empty() && !matches!(resposta.tipo, "json" | "text" | "xml")
    }

    // Grava o corpo num arquivo temporário só do usuário e abre no programa padrão
    pub(super) fn abrir_resposta(&mut self, ui: &mut Ui) {
        let Some(r) = self.data.resposta.as_ref() else {
            return;
        };
        let caminho = std::env::temp_dir().join(format!(
            "aurafetch-{}.{}",
            modelo::novo_id(),
            exibicao::extensao(r)
        ));
        if let Err(e) = gravar_privado(&caminho, &r.corpo) {
            return crate::compartilhado::avisos::erro(
                ui,
                "Não abriu a resposta",
                &crate::compartilhado::rede::erro_pt(&e.to_string()),
            );
        }
        match abrir_no_sistema(&caminho) {
            Ok(()) => self.log(ui, &format!("Aberto em {}", caminho.display())),
            Err(e) => crate::compartilhado::avisos::erro(ui, "Não abriu a resposta", &e),
        }
    }
    // #endregion
}

// #region Funções
// Tamanho legível: B, KB, MB
fn tamanho(bytes: u64) -> String {
    match bytes {
        b if b >= 1_048_576 => format!("{:.1} MB", b as f64 / 1_048_576.0).replace('.', ","),
        b if b >= 1024 => format!("{:.1} KB", b as f64 / 1024.0).replace('.', ","),
        b => format!("{b} B"),
    }
}

// Cria o arquivo só com permissão do dono (0600) e grava
fn gravar_privado(caminho: &std::path::Path, corpo: &[u8]) -> std::io::Result<()> {
    let mut opcoes = std::fs::OpenOptions::new();
    opcoes.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opcoes.mode(0o600);
    }
    std::io::Write::write_all(&mut opcoes.open(caminho)?, corpo)
}

// Abre o arquivo no programa padrão, sem shell (o caminho vai como argumento separado)
fn abrir_no_sistema(caminho: &std::path::Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let mut comando = {
        let mut c = std::process::Command::new("explorer");
        c.arg(caminho);
        c
    };
    #[cfg(target_os = "macos")]
    let mut comando = {
        let mut c = std::process::Command::new("open");
        c.arg(caminho);
        c
    };
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let mut comando = {
        let mut c = std::process::Command::new("xdg-open");
        c.arg(caminho);
        c
    };
    comando
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Não achou um programa para abrir o arquivo: {e}"))
}
// #endregion
