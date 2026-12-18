//! Os eventos do form frmPrincipal: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).

use aylis::prelude::handles::Handle;
#[allow(unused_imports)]
use aylis::prelude::*;

use crate::compartilhado::tema;
use crate::generated::{FrmEtiquetas, FrmGeradores, FrmPrincipal, FrmTexto, FrmValidacao};

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
#[derive(Default)]
pub struct Data {}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
/// Título e descrição de cada destino do trilho, na ordem dos itens.
const CABECALHOS: [(&str, &str); 8] = [
    (
        "Diagram",
        "Mapa da arquitetura de um projeto local: pastas, arquivos e dependências",
    ),
    (
        "Ingest",
        "Um texto único do projeto para colar num LLM, com o RESUMO.md",
    ),
    (
        "RTSP",
        "Câmeras IP: vídeo ao vivo, foto, MJPEG, PTZ (ONVIF e Yoosee) e zoom digital",
    ),
    ("Rede", "Ping, porta TCP, DNS e o seu IP público"),
    (
        "Texto e dados",
        "Codificar, hash, JSON ↔ YAML, diff e regex",
    ),
    ("Geradores", "UUID, senhas e QR Code / códigos de barras"),
    ("Validação", "CPF/CNPJ, JWT e expressões cron"),
    (
        "Etiquetas",
        "Editor e prévia de etiquetas ZPL e DPL, com impressão pela rede",
    ),
];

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
            self.pilhaFerramentas.set_tab_index(ui, value);
            self.mostrar_cabecalho(ui, value);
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
        self.mostrar_cabecalho(ui, self.navFerramentas.item_index(ui).max(0));
        let tem_token = std::env::var("AURAFETCH_QA_TOKEN").is_ok_and(|t| !t.trim().is_empty());
        if tem_token {
            self.mcpQa.set_active(ui, true);
        }
    }

    // Contorno de travamento do Aylis 0.26: esvazia a fila de trabalhos de outras threads (MCP,
    // ui.background) caso um acorde tenha se perdido e deixado `wake_pending` preso. Fila vazia: nada.
    pub fn tmrFilaPosts_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        let rodados = ui.process_posted();
        if rodados > 0 && std::env::var_os("AURAFETCH_DEBUG_FILA").is_some() {
            eprintln!("aurafetch: o vigia rodou {rodados} trabalho(s) que estavam parados na fila");
        }
    }

    /// `on_key_down`: `Err(mensagem)` recusa (o `?` repassa); `ui.suppress_key()` engole a tecla.
    // #region Atalhos e paleta
    // Atalhos do app: Ctrl+K abre a paleta, Esc fecha, Ctrl+1…8 trocam de ferramenta
    pub fn frmPrincipal_keyDown(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Form,
        value: aylis::prelude::KeyEvent,
    ) -> Result<(), String> {
        let ctrl = value.modifiers.ctrl || value.modifiers.meta;
        match value.key {
            Key::Char('l') if ctrl && value.modifiers.shift => {
                self.alternar_tema(ui)?;
                ui.suppress_key();
            }
            Key::Char('k') if ctrl => {
                let aberta = self.pnlPaleta.visible(ui);
                self.mostrar_paleta(ui, !aberta);
                ui.suppress_key();
            }
            Key::Escape if self.pnlPaleta.visible(ui) => {
                self.mostrar_paleta(ui, false);
                ui.suppress_key();
            }
            Key::Char(c @ '1'..='8') if ctrl => {
                self.ir_para(ui, i64::from(c as u8 - b'1'), None);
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
        if value.id == "tema" {
            let _ = self.alternar_tema(ui);
            return;
        }
        let mut partes = value.id.split('.').map(|p| p.parse::<i64>().ok());
        if let Some(Some(categoria)) = partes.next() {
            self.ir_para(ui, categoria, partes.next().flatten());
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

    // Abre a categoria do trilho e, se veio, a aba da ferramenta dentro dela
    pub fn ir_para(&self, ui: &mut Ui, categoria: i64, aba: Option<i64>) {
        if !(0..8).contains(&categoria) {
            return;
        }
        self.navFerramentas.set_item_index(ui, categoria);
        self.pilhaFerramentas.set_tab_index(ui, categoria);
        self.mostrar_cabecalho(ui, categoria);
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

    // Alterna entre o tema claro e o escuro
    pub fn btnTema_click(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Button,
    ) -> Result<(), String> {
        self.alternar_tema(ui)
    }

    // Troca o tema e o rótulo do botão (que diz para onde vai)
    fn alternar_tema(&self, ui: &mut Ui) -> Result<(), String> {
        let escuro = !tema::escuro(ui);
        tema::aplicar(ui, escuro)?;
        self.atualizar_botao_tema(ui, escuro);
        Ok(())
    }

    // O botão mostra o tema para o qual ele leva
    fn atualizar_botao_tema(&self, ui: &mut Ui, escuro: bool) {
        let (icone, texto) = if escuro {
            ("material:light_mode", "Tema claro")
        } else {
            ("material:dark_mode", "Tema escuro")
        };
        let _ = ui.set_prop(self.btnTema.id(), "icon", icone);
        self.btnTema.set_text(ui, texto);
    }
}
