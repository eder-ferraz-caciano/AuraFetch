//! Os eventos do form frmPrincipal: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

use aylis::prelude::handles::Handle;
#[allow(unused_imports)]
use aylis::prelude::*;

use crate::compartilhado::paleta::CABECALHOS;
use crate::compartilhado::tema;
use crate::generated::{
    FrmDiagram, FrmEtiquetas, FrmGeradores, FrmHttp, FrmIngest, FrmPrincipal, FrmRede, FrmRtsp,
    FrmSenha, FrmTexto, FrmUuid, FrmValidacao, FrmZplDpl,
};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {
    /// A janela reaberta pelo X11 já foi centralizada.
    janela_ajustada: bool,
    /// O último ajuste feito (para não repetir o comando a cada tique).
    ultimo_ajuste: Option<crate::compartilhado::janela::Ajuste>,
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
#[allow(non_snake_case)]
impl FrmPrincipal {
    // #region Navegação
    // Mostra a ferramenta escolhida no trilho lateral
    pub fn navFerramentas_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::NavigationRail,
        value: i64,
    ) {
        if value >= 0 {
            if cfg!(debug_assertions) {
                eprintln!("aurafetch[nav] ferramenta {value}");
            }
            self.pilhaFerramentas.set_tab_index(ui, value);
            self.mostrar_no_trilho(ui, value);
            self.mostrar_cabecalho(ui, value);
            let _ = self
                .stoPreferencias
                .write(ui, CHAVE_FERRAMENTA, &value.to_string());
        }
    }

    // Numa janela baixa, rola o trilho até o item aberto (por atalho ou paleta ele ficaria escondido)
    fn mostrar_no_trilho(&self, ui: &mut Ui, indice: i64) {
        let altura = f64::from(ALTURA_ITEM_TRILHO);
        let topo = indice as f64 * altura;
        let (visivel, atual) = (self.scrNavegacao.height(ui), self.scrNavegacao.scroll_position(ui));
        // O respiro de baixo do trilho entra junto com o último item
        let fim = topo + altura + 12.0;
        if topo < atual {
            self.scrNavegacao.set_scroll_position(ui, topo);
        } else if fim > atual + visivel {
            self.scrNavegacao.set_scroll_position(ui, fim - visivel);
        }
    }

    // Título e descrição da ferramenta aberta no cabeçalho de cima
    fn mostrar_cabecalho(&self, ui: &mut Ui, indice: i64) {
        let (titulo, descricao) = usize::try_from(indice)
            .ok()
            .and_then(|i| CABECALHOS.get(i).copied())
            .unwrap_or(("", ""));
        self.lblTituloFerramenta.set_text(ui, titulo);
        self.lblDescricaoFerramenta.set_text(ui, descricao);
    }
    // #endregion

    // O servidor de QA não ligou: registra no stderr (sem a variável, é o esperado)
    pub fn mcpQa_error(
        &mut self,
        _ui: &mut Ui,
        _sender: crate::generated::McpServer,
        value: String,
    ) {
        eprintln!("aurafetch-qa: {value}");
    }

    // Liga o servidor MCP de QA só quando a variável do token existe (uso de desenvolvimento)
    pub fn frmPrincipal_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        // Antes de qualquer leitura do LocalStorage (tema, câmeras): a pasta de dados vale
        crate::compartilhado::armazenamento_local::instalar(ui);
        // O trilho com a altura de todos os itens: numa janela baixa, a caixa em volta rola
        let itens = self.navFerramentas.items(ui).len() as f32;
        self.navFerramentas.set_height(ui, (itens * ALTURA_ITEM_TRILHO + 24.0) as f64);
        // Sem aviso na tela, a pilha não entra no Tab
        if let Some(t) = ui.get_mut::<ToastStack>(self.tstAvisos.id()) {
            t.base.set_can_focus(false);
        }
        self.mostrar_cabecalho(ui, self.navFerramentas.item_index(ui).max(0));
        // Fora do handler: aplicar o tema mexe no botão do próprio form
        ui.poster().post(|ui| {
            restaurar_ultima_sessao(ui);
            let _ = restaurar_tema(ui);
        });
        // Só com a feature `qa`: o app publicado nunca liga o MCP, nem com a variável
        let tem_token = cfg!(feature = "qa")
            && std::env::var("AURAFETCH_QA_TOKEN").is_ok_and(|t| !t.trim().is_empty());
        if tem_token {
            // Outra porta para rodar duas instâncias de QA ao mesmo tempo (padrão: a do form)
            let porta = std::env::var("AURAFETCH_QA_PORTA")
                .ok()
                .and_then(|p| p.trim().parse::<i64>().ok());
            if let Some(porta) = porta.filter(|p| (1024..=65535).contains(p)) {
                self.mcpQa.set_port(ui, porta);
            }
            self.mcpQa.set_active(ui, true);
        }
    }

    /// `on_key_down`: `Err(mensagem)` recusa (o `?` repassa); `ui.suppress_key()` engole a tecla.
    // #region Atalhos e paleta
    // Atalhos do app: Ctrl+K abre a paleta, Esc fecha, Ctrl+1…9 e Ctrl+0 trocam de ferramenta
    pub fn frmPrincipal_keyDown(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Form,
        value: aylis::prelude::KeyEvent,
    ) -> Result<(), String> {
        let ctrl = value.modifiers.ctrl || value.modifiers.meta;
        match value.key {
            Key::Char('l') if ctrl && value.modifiers.shift => {
                ui.poster().post(|ui| {
                    let _ = alternar_tema(ui);
                });
                ui.suppress_key();
            }
            Key::Char('k') if ctrl => {
                let aberta = self.pnlPaleta.visible(ui);
                self.mostrar_paleta(ui, !aberta);
                ui.suppress_key();
            }
            Key::Escape if self.pnlAjuda.visible(ui) => {
                self.mostrar_ajuda(ui, false);
                ui.suppress_key();
            }
            Key::Escape if self.pnlPaleta.visible(ui) => {
                self.mostrar_paleta(ui, false);
                ui.suppress_key();
            }
            Key::F(1) => {
                let aberta = self.pnlAjuda.visible(ui);
                self.mostrar_ajuda(ui, !aberta);
                ui.suppress_key();
            }
            Key::Char('/') if ctrl => {
                let aberta = self.pnlAjuda.visible(ui);
                self.mostrar_ajuda(ui, !aberta);
                ui.suppress_key();
            }
            // Ctrl+Enter: a ação principal da tela (de qualquer campo, até de um editor)
            Key::Enter if ctrl => {
                let atual = self.navFerramentas.item_index(ui);
                if let Some(botao) = acao_principal(ui, atual) {
                    ui.poster().post(move |ui| {
                        ui.click(botao);
                    });
                    ui.suppress_key();
                }
            }
            // Esc: cancela o que a tela estiver fazendo (só se houver algo a cancelar)
            Key::Escape => {
                let atual = self.navFerramentas.item_index(ui);
                if let Some(botao) = acao_cancelar(ui, atual) {
                    ui.poster().post(move |ui| {
                        ui.click(botao);
                    });
                    ui.suppress_key();
                }
            }
            Key::Char(c @ '1'..='9') if ctrl => {
                agendar_navegacao(ui, i64::from(c as u8 - b'1'), None);
                ui.suppress_key();
            }
            // Ctrl+0 é o Banco (a décima); Ctrl+T, os Testes de API
            Key::Char('0') if ctrl => {
                agendar_navegacao(ui, 9, None);
                ui.suppress_key();
            }
            Key::Char('t') if ctrl => {
                agendar_navegacao(ui, CATEGORIA_TESTES_API, None);
                ui.suppress_key();
            }
            _ => {}
        }
        Ok(())
    }

    // Escolheu um comando na paleta: abre a ferramenta (id "categoria.aba")
    pub fn cmdPaleta_select(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::CommandPalette,
        value: aylis::prelude::PaletteSelection,
    ) {
        self.mostrar_paleta(ui, false);
        if value.id == "atalhos" {
            self.mostrar_ajuda(ui, true);
            return;
        }
        if value.id == "tema" {
            ui.poster().post(|ui| {
                let _ = alternar_tema(ui);
            });
            return;
        }
        let mut partes = value.id.split('.').map(|p| p.parse::<i64>().ok());
        if let Some(Some(categoria)) = partes.next() {
            agendar_navegacao(ui, categoria, partes.next().flatten());
        }
    }

    // Mostra ou esconde a paleta, centralizada no alto da janela
    fn mostrar_paleta(&self, ui: &mut Ui, mostrar: bool) {
        if mostrar {
            let largura = self.form.width(ui);
            self.pnlPaleta
                .set_left(ui, ((largura - 600.0) / 2.0).max(0.0));
            self.pnlPaleta.set_top(ui, 72.0);
            self.cmdPaleta.set_query(ui, "");
            let itens = crate::compartilhado::paleta::comandos();
            let _ = ui.set_prop(self.cmdPaleta.id(), "items", itens);
        }
        self.pnlPaleta.set_visible(ui, mostrar);
        if mostrar {
            self.cmdPaleta.set_focus(ui);
        }
    }

    // #endregion

    // Alterna entre o tema claro e o escuro
    pub fn btnTema_click(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Button,
    ) -> Result<(), String> {
        alternar_tema(ui)
    }

    /// `on_call`: `Err(mensagem)` recusa (o `?` repassa).

    // Depuração: cada chamada do servidor de QA no stderr (ferramenta, argumentos, tempo, erro)
    pub fn mcpQa_result(
        &mut self,
        _ui: &mut Ui,
        _sender: crate::generated::McpServer,
        value: aylis::prelude::McpResult,
    ) {
        if cfg!(debug_assertions) {
            let erro = if value.is_error { " ERRO" } else { "" };
            // O valor de um campo de senha não vai para o log
            let (argumentos, resposta) =
                crate::compartilhado::texto::mascarar_mcp(&value.arguments, &value.result);
            let resposta: String = resposta.chars().take(80).collect();
            eprintln!(
                "aurafetch[mcp] {} {argumentos} -> {}ms{erro}: {resposta}",
                value.tool, value.elapsed_ms
            );
        }
    }

    // qa_captura: o PNG da janela (ou de um componente) num caminho absoluto
    pub fn mcpQaCaptura_execute(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        let a = aylis::prelude::McpTool::arguments(args);
        let caminho = a["caminho"].as_str().unwrap_or("").trim().to_string();
        let destino = std::path::Path::new(&caminho);
        if !destino.is_absolute() || !caminho.to_ascii_lowercase().ends_with(".png") {
            return Err("caminho: um arquivo .png com caminho absoluto (ex.: /tmp/tela.png).".into());
        }
        let alvo = match a["alvo"].as_str().map(str::trim).filter(|t| !t.is_empty()) {
            Some(nome) => ui.find_path(nome).ok_or_else(|| format!("alvo \"{nome}\" não existe (use o nome ou o caminho, como frmBanco.pnlConfirma)."))?,
            None => self.form.id,
        };
        let escala = a["escala"].as_f64().unwrap_or(1.0).clamp(0.25, 3.0) as f32;
        let imagem = ui.snapshot(alvo, escala).ok_or("Sem o desenho fora da tela nesta plataforma.")?;
        let aylis::prelude::ImageSource::Encoded(png) = imagem.source() else {
            return Err("A captura não saiu em PNG.".into());
        };
        if png.len() < 24 {
            return Err("A captura saiu vazia.".into());
        }
        let (largura, altura) = (u32::from_be_bytes([png[16], png[17], png[18], png[19]]), u32::from_be_bytes([png[20], png[21], png[22], png[23]]));
        std::fs::write(destino, png).map_err(|e| crate::compartilhado::arquivo::erro_gravacao(&e, &caminho))?;
        aylis::prelude::McpTool::reply(ui, serde_json::json!({ "arquivo": caminho, "largura": largura, "altura": altura }));
        Ok(())
    }

    // qa_nos: o lugar aberto no Diagram e os nós à mostra
    pub fn mcpQaNos_execute(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) -> Result<(), String> {
        let resposta = com_diagram(ui, |form, ui| Ok(form.qa_nos(ui)))?;
        aylis::prelude::McpTool::reply(ui, resposta);
        Ok(())
    }

    // qa_abrir_no: abre um nó do grafo à mostra (como o clique)
    pub fn mcpQaAbrirNo_execute(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        let a = aylis::prelude::McpTool::arguments(args);
        let id = a["id"].as_str().unwrap_or("").trim().to_string();
        if id.is_empty() {
            return Err("id: o id do nó (veja qa_nos).".into());
        }
        let resposta = com_diagram(ui, move |form, ui| form.qa_abrir_no(ui, &id))?;
        aylis::prelude::McpTool::reply(ui, resposta);
        Ok(())
    }

    // qa_fluxos: estado e operação do diagrama do Fluxos (hover num campo, clique, arrasto)
    pub fn mcpQaFluxos_execute(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        let a = aylis::prelude::McpTool::arguments(args);
        let id = ui.find_path("frmFluxos").ok_or("a tela do Fluxos não está aberta.")?;
        let saida = std::rc::Rc::new(std::cell::RefCell::new(None));
        let guarda = saida.clone();
        ui.with_form::<crate::generated::FrmFluxos>(id, move |form, ui| {
            *guarda.borrow_mut() = Some(form.qa_fluxos(ui, &a));
        });
        let resposta = saida.borrow_mut().take().unwrap_or_else(|| Err("o Fluxos está ocupado; tente de novo.".into()))?;
        aylis::prelude::McpTool::reply(ui, resposta);
        Ok(())
    }

    // qa_avisos: os últimos toasts (título, texto, tipo, há quantos segundos)
    pub fn mcpQaAvisos_execute(&mut self, ui: &mut Ui, _sender: ComponentId, args: &EventArgs) -> Result<(), String> {
        let a = aylis::prelude::McpTool::arguments(args);
        let limite = a["limite"].as_u64().unwrap_or(10).clamp(1, 50) as usize;
        let lista: Vec<serde_json::Value> = crate::compartilhado::avisos::recentes(limite)
            .into_iter()
            .map(|(titulo, texto, tipo, segundos)| serde_json::json!({ "titulo": titulo, "texto": texto, "tipo": tipo, "segundos": (segundos * 10.0).round() / 10.0 }))
            .collect();
        aylis::prelude::McpTool::reply(ui, serde_json::json!({ "avisos": lista }));
        Ok(())
    }

    // Mostra na tela os erros inesperados (panic) que aconteceram desde a última vez
    pub fn tmrErros_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        crate::compartilhado::erros::mostrar_pendentes(ui);
    }

    // O primeiro tique prova que a janela abriu (o vigia do Wayland para de esperar)
    // Reaberto pelo X11, põe a janela dentro da tela (centraliza quando o monitor tiver tamanho)
    pub fn tmrJanela_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        use crate::compartilhado::janela::{self, Ajuste};
        janela::janela_abriu();
        // A última ferramenta reabre antes da 1ª pintura, quando a caixa ainda não sabe rolar
        let aberta = self.navFerramentas.item_index(ui).max(0);
        self.mostrar_no_trilho(ui, aberta);
        if !janela::caiu_para_x11() || self.data.janela_ajustada {
            self.tmrJanela.set_enabled(ui, false);
            return;
        }
        let ajuste = janela::ajuste(ui.monitors());
        // A conta é feita aqui (área útil do monitor, ou a tela pelo X11), em pixels físicos
        let escala = ui.monitors().first().map_or(1.0, |m| m.scale.max(1.0));
        let tamanho = |prop: &str, padrao: f64| match ui.get_prop(self.form.id(), prop) {
            Ok(aylis::prelude::PropValue::Float(v)) => v,
            Ok(aylis::prelude::PropValue::Int(v)) => v as f64,
            _ => padrao,
        };
        let janela_px = (
            (tamanho("width", 1200.0) * escala).round() as u32,
            (tamanho("height", 800.0) * escala).round() as u32,
        );
        let area = match ajuste {
            Ajuste::Centralizar(i) => {
                let m = &ui.monitors()[i];
                Some((m.work_x, m.work_y, m.work_width, m.work_height))
            }
            Ajuste::Canto => janela::area_x11(),
        };
        let (x, y) = area.map_or((0, 0), |a| janela::centro(a, janela_px));
        if self.data.ultimo_ajuste.as_ref() != Some(&ajuste) || area.is_some() {
            let fonte = match (&ajuste, area) {
                (Ajuste::Centralizar(_), _) => "pelo monitor do Aylis",
                (Ajuste::Canto, Some(_)) => "pelo tamanho da tela no X11",
                (Ajuste::Canto, None) => "no canto (a tela ainda não tem tamanho; tenta de novo)",
            };
            ui.window_command(self.form.id(), aylis::prelude::WindowCommand::MoveTo(x, y));
            let dicas = area.is_some() && janela::dicas_x11(x, y);
            eprintln!(
                "aurafetch[inicio] janela reaberta pelo X11: centralizada {fonte} em {x},{y}{}",
                if dicas {
                    " (dicas da janela atualizadas)"
                } else {
                    ""
                }
            );
        }
        // Centralizou (pelo Aylis ou pelo X11): acabou; senão o timer tenta de novo
        self.data.janela_ajustada = area.is_some();
        self.data.ultimo_ajuste = Some(ajuste);
        if self.data.janela_ajustada {
            self.tmrJanela.set_enabled(ui, false);
        }
    }

    // Ao fechar: guarda o tamanho da janela para a próxima abertura
    pub fn frmPrincipal_close(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        parar_camera(ui);
        // A coleção com mudança ainda na pausa do timer grava agora (o main espera terminar)
        if let Some(c) = crate::generated::FrmHttp::components(ui) {
            let dono = c.form.id();
            ui.with_form::<crate::generated::FrmHttp>(dono, |http, ui| http.gravar_pendente(ui));
        }
        let (l, a) = (self.form.width(ui), self.form.height(ui));
        let _ = self
            .stoPreferencias
            .write(ui, CHAVE_JANELA, &format!("{}x{}", l.round(), a.round()));
    }

    // Fecha o painel de atalhos
    pub fn btnFecharAjuda_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.mostrar_ajuda(ui, false);
    }

    // Mostra (centralizado) ou esconde o painel de atalhos
    fn mostrar_ajuda(&self, ui: &mut Ui, mostrar: bool) {
        if mostrar {
            self.mostrar_paleta(ui, false);
            let (l, a) = (self.form.width(ui), self.form.height(ui));
            self.pnlAjuda.set_left(ui, ((l - 560.0) / 2.0).max(0.0));
            self.pnlAjuda.set_top(ui, ((a - 470.0) / 2.0).max(0.0));
            self.lblAtalhos
                .set_text(ui, crate::compartilhado::teclas::AJUDA);
        }
        self.pnlAjuda.set_visible(ui, mostrar);
        if mostrar {
            self.btnFecharAjuda.set_focus(ui);
        }
    }

    // O sistema vai desligar ou sair da conta: grava já o que esperava a pausa do timer (no
    // Linux os sinais também gravam; repetir não faz mal). O Windows encerra em uns 5 s
    pub fn evtAplicativo_session_end(&mut self, ui: &mut Ui, _sender: crate::generated::ApplicationEvents) {
        if let Some(c) = crate::generated::FrmHttp::components(ui) {
            let dono = c.form.id();
            ui.with_form::<crate::generated::FrmHttp>(dono, |http, ui| http.gravar_pendente(ui));
        }
        parar_camera(ui);
        crate::modulos::http::armazenamento::esperar_gravacoes_ate(std::time::Duration::from_secs(3));
        crate::modulos::rtsp::ponte::esperar_sessoes(std::time::Duration::from_secs(1));
    }

    /// `on_close_query`: `Err(mensagem)` recusa (o `?` repassa).
    // Fechar a janela com a suíte não salva: não fecha, abre Testes de API e pergunta lá
    pub fn frmPrincipal_closeQuery(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) -> Result<(), String> {
        let sujo = crate::generated::FrmTestesApi::get(ui).is_some_and(|f| f.sujo());
        let Some(tela) = ui.find_path("frmTestesApi").filter(|_| sujo) else {
            return Ok(());
        };
        ui.cancel_close();
        agendar_navegacao(ui, CATEGORIA_TESTES_API, None);
        ui.with_form::<crate::generated::FrmTestesApi>(tela, |f, ui| {
            f.pedir_para_fechar(ui);
        });
        Ok(())
    }

    /// `on_execute`: `Err(mensagem)` recusa (o `?` repassa).
    // qa_foco: o controle com o foco do teclado (caminho, classe, texto, à vista, retângulo)
    pub fn mcpQaFoco_execute(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) -> Result<(), String> {
        let raiz = ui.root_of(self.form.id());
        let resposta = match ui.focused(raiz) {
            None => serde_json::json!({ "foco": null }),
            Some(id) => {
                let r = ui.absolute_rect(id);
                let texto = match ui.get_prop(id, "text") {
                    Ok(aylis::prelude::PropValue::String(t)) => crate::compartilhado::texto::encurtar(&t, 80),
                    _ => String::new(),
                };
                // À vista: ele e todos os pais visíveis, com tamanho
                let mut visivel = r.is_some_and(|r| r.width > 0.0 && r.height > 0.0);
                let mut atual = Some(id);
                while let Some(c) = atual {
                    visivel &= ui.control(c).is_none_or(|cb| cb.visible());
                    atual = ui.parent(c);
                }
                serde_json::json!({
                    "foco": ui.path_of(id),
                    "classe": ui.class_name(id).unwrap_or_default(),
                    "texto": texto,
                    "visivel": visivel,
                    "retangulo": r.map(|r| serde_json::json!({ "x": r.x, "y": r.y, "largura": r.width, "altura": r.height })),
                })
            }
        };
        aylis::prelude::McpTool::reply(ui, resposta);
        Ok(())
    }

    // Tira a pilha de avisos do Tab quando o último vence (e para de conferir)
    pub fn tmrAvisos_timer(&mut self, ui: &mut Ui, sender: crate::generated::Timer) {
        if !crate::compartilhado::avisos::atualizar_foco(ui) {
            sender.set_enabled(ui, false);
        }
    }

    // Ao ganhar o foco, o Aylis rola a caixa até o topo do trilho (maior que ela): volta ao item
    // aberto, senão o anel do foco fica fora da vista
    pub fn navFerramentas_enter(&mut self, ui: &mut Ui, _sender: crate::generated::NavigationRail) {
        let dono = self.form.id();
        ui.poster().post(move |ui| {
            ui.with_form::<FrmPrincipal>(dono, |f, ui| {
                let indice = f.navFerramentas.item_index(ui).max(0);
                f.mostrar_no_trilho(ui, indice);
            });
        });
    }
}

// #region Navegação
// Agenda a troca de ferramenta para depois do handler atual. Trocar o trilho dentro de um
// handler do próprio frmPrincipal dispara o on_change dele no mesmo form, que o Aylis adia; no
// handler de tecla (um evento-pergunta) isso travou o app no QA. Fora de qualquer handler, o
// on_change do trilho roda normal.
pub fn agendar_navegacao(ui: &mut Ui, categoria: i64, aba: Option<i64>) {
    ui.poster().post(move |ui| navegar(ui, categoria, aba));
}

// Para o vídeo da câmera (ao sair): a sessão dela é encerrada noutra thread
fn parar_camera(ui: &mut Ui) {
    if let Some(c) = crate::generated::FrmRtsp::components(ui) {
        let dono = c.form.id();
        ui.with_form::<crate::generated::FrmRtsp>(dono, |f, ui| f.parar_video(ui));
    }
}

// Abre a categoria do trilho (o on_change dele troca a pilha e o cabeçalho) e a aba, se veio
pub fn navegar(ui: &mut Ui, categoria: i64, aba: Option<i64>) {
    if !(0..CABECALHOS.len() as i64).contains(&categoria) {
        return;
    }
    let Some(principal) = FrmPrincipal::components(ui) else {
        return;
    };
    principal.navFerramentas.set_item_index(ui, categoria);
    let Some(aba) = aba else { return };
    let _ = match categoria {
        4 => FrmTexto::components(ui).map(|f| f.tabFerramentas.set_tab_index(ui, aba)),
        5 => FrmGeradores::components(ui).map(|f| f.tabFerramentas.set_tab_index(ui, aba)),
        6 => FrmValidacao::components(ui).map(|f| f.tabFerramentas.set_tab_index(ui, aba)),
        7 => FrmEtiquetas::components(ui).map(|f| f.tabFerramentas.set_tab_index(ui, aba)),
        _ => None,
    };
}
// #endregion

// #region Atalhos da tela aberta
// O botão da ação principal de cada ferramenta (Ctrl+Enter); None: a tela não tem uma
fn acao_principal(ui: &mut Ui, ferramenta: i64) -> Option<ComponentId> {
    match ferramenta {
        1 => FrmIngest::components(ui).map(|f| f.btnAbrirCaminho.id()),
        2 => FrmRtsp::components(ui).map(|f| f.btnTestar.id()),
        3 => FrmRede::components(ui).map(|f| f.btnPing.id()),
        5 => match FrmGeradores::components(ui)?.tabFerramentas.tab_index(ui) {
            0 => FrmUuid::components(ui).map(|f| f.btnGerar.id()),
            1 => FrmSenha::components(ui).map(|f| f.btnGerar.id()),
            _ => None,
        },
        8 => FrmHttp::components(ui).map(|f| f.btnEnviar.id()),
        CATEGORIA_TESTES_API => crate::generated::FrmTestesApi::components(ui).map(|f| f.btnRodarSuite.id()),
        _ => None,
    }
}

// O botão que cancela o que está rodando (Esc); None: nada rodando
fn acao_cancelar(ui: &mut Ui, ferramenta: i64) -> Option<ComponentId> {
    match ferramenta {
        0 => FrmDiagram::components(ui)
            .filter(|f| f.btnCancelar.visible(ui))
            .map(|f| f.btnCancelar.id()),
        1 => FrmIngest::components(ui)
            .filter(|f| f.btnCancelar.visible(ui))
            .map(|f| f.btnCancelar.id()),
        8 => FrmHttp::components(ui)
            .filter(|f| f.btnEnviar.text(ui) == "Cancelar")
            .map(|f| f.btnEnviar.id()),
        CATEGORIA_TESTES_API => crate::generated::FrmTestesApi::components(ui)
            .filter(|f| f.btnCancelar.visible(ui) && f.btnCancelar.enabled(ui))
            .map(|f| f.btnCancelar.id()),
        _ => None,
    }
}

/// Campos que voltam preenchidos na próxima abertura: (chave, onde fica).
const CAMPOS_LEMBRADOS: [&str; 3] = ["rede.host", "ingest.pasta", "etiquetas.impressora"];

// Guarda o último valor usado num campo (Ping, Gerar, Imprimir) para a próxima abertura
pub fn lembrar(ui: &mut Ui, chave: &str, valor: &str) {
    debug_assert!(CAMPOS_LEMBRADOS.contains(&chave), "{chave}");
    if let Some(p) = FrmPrincipal::components(ui) {
        let _ = p.stoPreferencias.write(ui, &format!("ultimo.{chave}"), valor.trim());
    }
}

// Preenche os campos vazios com o último valor usado (as telas nascem quando abertas)
pub fn restaurar_campos(ui: &mut Ui) {
    let Some(p) = FrmPrincipal::components(ui) else {
        return;
    };
    for chave in CAMPOS_LEMBRADOS {
        let Ok(valor) = p.stoPreferencias.read(ui, &format!("ultimo.{chave}"), "") else {
            continue;
        };
        if valor.is_empty() {
            continue;
        }
        let campo = match chave {
            "rede.host" => FrmRede::components(ui).map(|f| f.edtHost),
            "ingest.pasta" => FrmIngest::components(ui).map(|f| f.edtCaminho),
            _ => FrmZplDpl::components(ui).map(|f| f.edtImpressora),
        };
        if let Some(campo) = campo
            && campo.text(ui).is_empty()
        {
            campo.set_text(ui, valor);
        }
    }
}

// Reabre na ferramenta e no tamanho de janela da última vez
fn restaurar_ultima_sessao(ui: &mut Ui) {
    let Some(principal) = FrmPrincipal::components(ui) else {
        return;
    };
    if let Ok(janela) = principal.stoPreferencias.read(ui, CHAVE_JANELA, "")
        && let Some((l, a)) = janela.split_once('x')
        && let (Ok(l), Ok(a)) = (l.parse::<f64>(), a.parse::<f64>())
        && (760.0..=8000.0).contains(&l)
        && (600.0..=8000.0).contains(&a)
    {
        principal.form.set_width(ui, l);
        principal.form.set_height(ui, a);
    }
    restaurar_campos(ui);
    if let Ok(ultima) = principal.stoPreferencias.read(ui, CHAVE_FERRAMENTA, "")
        && let Ok(i) = ultima.parse::<i64>()
        && i > 0
    {
        navegar(ui, i, None);
    }
}
// #endregion

// #region Tema
// Troca o tema e o rótulo do botão (que diz para onde vai)
pub fn alternar_tema(ui: &mut Ui) -> Result<(), String> {
    let escuro = !tema::escuro(ui);
    usar_tema(ui, escuro)?;
    if let Some(principal) = FrmPrincipal::components(ui) {
        principal
            .stoPreferencias
            .write(ui, CHAVE_TEMA, if escuro { "escuro" } else { "claro" })?;
    }
    Ok(())
}

/// O índice dos Testes de API no trilho (o último item).
const CATEGORIA_TESTES_API: i64 = 11;
/// Altura de cada item do NavigationRail do Aylis (pílula, rótulo e respiro).
const ALTURA_ITEM_TRILHO: f32 = 68.0;

/// A chave da preferência de tema no LocalStorage do frmPrincipal.
const CHAVE_TEMA: &str = "tema";
/// A última ferramenta aberta (volta aberta na próxima vez).
const CHAVE_FERRAMENTA: &str = "ferramenta";
/// O tamanho da janela ao fechar ("1200x800").
const CHAVE_JANELA: &str = "janela";

// Volta o tema que o usuário escolheu da última vez (sem escolha: o escuro)
pub fn restaurar_tema(ui: &mut Ui) -> Result<(), String> {
    let Some(principal) = FrmPrincipal::components(ui) else {
        return Ok(());
    };
    if principal.stoPreferencias.read(ui, CHAVE_TEMA, "escuro")? == "claro" {
        usar_tema(ui, false)?;
    }
    Ok(())
}

// Aplica o tema e ajusta o botão do cabeçalho (que diz para onde vai)
fn usar_tema(ui: &mut Ui, escuro: bool) -> Result<(), String> {
    tema::aplicar(ui, escuro)?;
    let Some(principal) = FrmPrincipal::components(ui) else {
        return Ok(());
    };
    let (icone, texto) = if escuro {
        ("material:light_mode", "Tema claro")
    } else {
        ("material:dark_mode", "Tema escuro")
    };
    let _ = ui.set_prop(principal.btnTema.id(), "icon", icone);
    principal.btnTema.set_text(ui, texto);
    Ok(())
}
// #endregion

// Roda uma consulta no form do Diagram e devolve o resultado (o form precisa estar livre)
fn com_diagram(ui: &mut Ui, f: impl FnOnce(&mut crate::generated::FrmDiagram, &mut Ui) -> Result<serde_json::Value, String> + 'static) -> Result<serde_json::Value, String> {
    let id = ui.find_path("frmDiagram").ok_or("a tela do Diagram não está aberta.")?;
    let saida = std::rc::Rc::new(std::cell::RefCell::new(None));
    let guarda = saida.clone();
    let rodou = ui.with_form::<crate::generated::FrmDiagram>(id, move |form, ui| {
        *guarda.borrow_mut() = Some(f(form, ui));
    });
    let resultado = saida.borrow_mut().take();
    match (rodou, resultado) {
        (true, Some(r)) => r,
        _ => Err("o Diagram está ocupado; tente de novo.".into()),
    }
}
