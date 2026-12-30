//! Tela do Diagram: escolhe uma pasta local e mostra o mapa da arquitetura, com as pastas
//! e, ao clicar numa delas, os arquivos e as dependências.

use aylis::prelude::handles::Handle;
#[allow(unused_imports)]
use aylis::prelude::*;

use crate::compartilhado::arquivos::Varredura;
use crate::compartilhado::estados::{self, Estado};

use crate::generated::FrmDiagram;
use crate::modulos::diagram::analise;
use crate::modulos::diagram::grafo::{self, Projeto};
use crate::modulos::diagram::navegacao::{Historico, Local};

mod historico;
use historico::Nivel;

// #region Estado
/// O projeto analisado e o histórico da navegação (visão geral, pastas e arquivos abertos).
#[derive(Default)]
pub struct Data {
    projeto: Option<Projeto>,
    /// A linha de resumo do projeto aberto (volta ao rótulo quando um erro não o substitui).
    resumo: String,
    /// Os lugares visitados, cada um com o próprio grafo (zoom e posição preservados).
    historico: Historico<Nivel>,
    /// Os botões da trilha (raiz › pasta › arquivo), refeitos a cada lugar.
    trilha: Vec<ComponentId>,
    /// O número da leitura atual: o resultado de uma leitura antiga é descartado.
    geracao: u64,
    /// O controle da leitura em andamento (progresso e cancelar).
    varredura: Option<Varredura>,
    /// O verbo do progresso ("Analisando").
    acao: &'static str,
    /// Os nós em ciclo de dependência (arquivos e pastas), em vermelho.
    em_ciclo: std::collections::BTreeSet<String>,
    /// Exportar em PNG (senão SVG) no diálogo aberto.
    exportar_png: bool,
    /// Os grafos repintados que ainda não ganharam o tamanho de verdade: no primeiro
    /// `on_resize` são enquadrados de novo, longe dos botões de zoom.
    a_enquadrar: std::cell::RefCell<Vec<ComponentId>>,
    /// O `on_resize` do `grfDiagrama` (o do form) já está ligado.
    raiz_ouvida: bool,
}
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmDiagram {
    // #region Escolher a pasta
    // Abre o diálogo de escolha de pasta
    pub fn btnEscolher_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.dlgPasta.execute(ui);
    }

    // Analisa a pasta escolhida em segundo plano e mostra a visão geral no fim
    pub fn dlgPasta_select(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::OpenDialog,
        value: Vec<String>,
    ) {
        if let Some(pasta) = value.into_iter().next() {
            self.edtCaminho.set_text(ui, pasta.clone());
            self.abrir(ui, pasta);
        }
    }

    // Abre a pasta digitada ou colada no campo
    pub fn btnAbrirCaminho_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        match crate::compartilhado::arquivos::ler_pasta(&self.edtCaminho.text(ui)) {
            Ok(caminho) => self.abrir(ui, caminho.to_string_lossy().into_owned()),
            Err(erro) => {
                // Caminho inválido: cancela a leitura em andamento; o projeto aberto continua
                if let Some(anterior) = self.data.varredura.take() {
                    anterior.cancelar();
                }
                self.data.geracao += 1;
                self.receber_analise(ui, "", Err(erro));
            }
        }
    }

    // Processa a pasta em segundo plano
    fn abrir(&mut self, ui: &mut Ui, pasta: String) {
        self.lblPasta.set_text(
            ui,
            format!("Analisando {}…", crate::compartilhado::texto::valor(&pasta)),
        );
        self.estado(ui, Estado::Carregando(&pasta));
        self.data.acao = "Analisando";
        let (geracao, varredura) = self.inicio_da_leitura(ui);
        let dono = self.form.id();
        let caminho = std::path::PathBuf::from(&pasta);
        ui.background(
            dono,
            move || grafo::analisar_com(&caminho, &varredura),
            move |ui, resultado| {
                ui.with_form::<FrmDiagram>(dono, move |form, ui| {
                    // Uma leitura mais nova (ou o Cancelar) passou na frente: descarta
                    if form.data.geracao == geracao {
                        form.receber_analise(ui, &pasta, resultado);
                    }
                });
            },
        );
    }

    // Enter no caminho: Abrir
    pub fn edtCaminho_keyDown(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Edit,
        value: aylis::prelude::KeyEvent,
    ) {
        crate::compartilhado::teclas::enter_clica(ui, &value, self.btnAbrirCaminho.id());
    }
    // #endregion

    // #region Navegação no diagrama
    // Volta para a visão das pastas
    pub fn btnVisaoGeral_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.ir_para(ui, Local::Geral);
    }

    // Clique num nó: pasta abre os arquivos dela; arquivo abre a visão dele
    pub fn grfDiagrama_node_click(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::NodeGraph,
        value: String,
    ) {
        self.clicou_no(ui, &value);
    }
    // #endregion

    // #region Auxiliares
    // Guarda o resultado da análise e mostra a visão geral (ou o erro)
    fn receber_analise(&mut self, ui: &mut Ui, pasta: &str, resultado: Result<Projeto, String>) {
        self.fim_da_leitura(ui);
        match resultado {
            // Pasta sem arquivo de texto: estado vazio, como no Ingest
            Ok(projeto) if projeto.arquivos.is_empty() => {
                if self.manter_aberto(ui, &format!("{pasta} não tem arquivo de texto (está vazia ou só tem binários)")) {
                    return;
                }
                self.lblPasta
                    .set_text(ui, format!("{pasta} — nenhum arquivo de texto"));
                self.estado(
                    ui,
                    Estado::Vazio {
                        titulo: "Nenhum arquivo de texto",
                        texto: "A pasta está vazia ou só tem binários (imagens, executáveis). Escolha a pasta de um projeto.",
                        icone: "material:folder_off",
                    },
                );
            }
            Ok(projeto) => {
                let resumo = format!(
                    "{pasta} — {}, {}",
                    crate::compartilhado::texto::plural(
                        projeto.arquivos.len(),
                        "arquivo",
                        "arquivos"
                    ),
                    crate::compartilhado::texto::plural(
                        projeto.dependencias.len(),
                        "dependência",
                        "dependências"
                    )
                );
                let ciclos = analise::ciclos(&projeto).len();
                let resumo = if ciclos > 0 { format!("{resumo} — ⚠ {ciclos} ciclo(s) de dependência (em vermelho)") } else { resumo };
                self.lblPasta.set_text(ui, resumo.clone());
                self.data.resumo = resumo;
                let mut em_ciclo: std::collections::BTreeSet<String> = analise::em_ciclo(&projeto).into_iter().map(|a| format!("arquivo:{a}")).collect();
                em_ciclo.extend(analise::pastas_em_ciclo(&projeto).into_iter().map(|p| format!("pasta:{p}")));
                self.data.em_ciclo = em_ciclo;
                self.edtFiltro.set_text(ui, "");
                for id in [self.edtFiltro.id(), self.btnPng.id(), self.btnSvg.id()] {
                    let _ = ui.set_prop(id, "enabled", true);
                }
                self.data.projeto = Some(projeto);
                self.estado(ui, Estado::Pronto);
                self.recomecar(ui);
            }
            Err(erro) => {
                // Um erro não apaga o projeto aberto: avisa e continua no mesmo lugar
                if self.manter_aberto(ui, &erro) {
                    return;
                }
                self.recomecar(ui);
                self.memDetalhes.set_text(ui, "");
                self.lblPasta.set_text(ui, format!("✖ {erro}"));
                self.estado(ui, Estado::Erro(&erro));
            }
        }
    }

    // Com um projeto aberto, um erro (ou o Cancelar) só avisa: o mapa, o lugar e o histórico
    // continuam como estavam. false: não havia projeto aberto
    fn manter_aberto(&mut self, ui: &mut Ui, aviso: &str) -> bool {
        if self.data.projeto.is_none() {
            return false;
        }
        self.estado(ui, Estado::Pronto);
        self.lblPasta.set_text(ui, format!("✖ {aviso} — continua aberto: {}", self.data.resumo));
        if let Some((_, nivel)) = self.data.historico.atual() {
            ui.set_focus(nivel.grafo.id());
        }
        true
    }
    // #endregion

    // O botão do estado vazio: o mesmo que "Escolher pasta…"
    pub fn estVazio_action(&mut self, ui: &mut Ui, _sender: crate::generated::EmptyState) {
        self.dlgPasta.execute(ui);
    }

    // Limpar filtro (no estado vazio do filtro sem resultado)
    pub fn estFiltroVazio_action(&mut self, ui: &mut Ui, _sender: crate::generated::EmptyState) {
        self.edtFiltro.set_text(ui, "");
        self.filtrar(ui, String::new());
        if let Some(g) = self.grafo_atual() {
            ui.set_focus(g);
        }
    }

    // Troca o estado vazio, carregando ou erro pelo conteúdo e vice-versa
    fn estado(&self, ui: &mut Ui, estado: Estado) {
        estados::mostrar(ui, self.estVazio.id(), self.pnlGrafos.id(), estado);
    }

    // Progresso da leitura em segundo plano (quantos arquivos já passaram)
    pub fn tmrProgresso_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        if let Some(varredura) = self.data.varredura.as_ref() {
            let vistos = varredura.vistos();
            self.lblPasta
                // "examinados": inclui os que ficam de fora (binários, ignorados)
                .set_text(
                    ui,
                    format!(
                        "{}… {} examinados",
                        self.data.acao,
                        crate::compartilhado::texto::plural(vistos, "arquivo", "arquivos")
                    ),
                );
        }
    }

    // Cancela a leitura em andamento (o resultado dela é descartado)
    pub fn btnCancelar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if let Some(varredura) = self.data.varredura.take() {
            varredura.cancelar();
        }
        self.data.geracao += 1;
        self.fim_da_leitura(ui);
        if self.manter_aberto(ui, "Leitura cancelada") {
            return;
        }
        self.lblPasta.set_text(ui, "Cancelado.");
        self.estado(
            ui,
            Estado::Erro("Leitura cancelada. Escolha outra pasta ou tente de novo."),
        );
    }

    // Começa uma leitura: cancela a anterior e devolve o número e o controle desta
    fn inicio_da_leitura(&mut self, ui: &mut Ui) -> (u64, Varredura) {
        if let Some(anterior) = self.data.varredura.take() {
            anterior.cancelar();
        }
        self.data.geracao += 1;
        let varredura = Varredura::default();
        self.data.varredura = Some(varredura.clone());
        self.btnCancelar.set_visible(ui, true);
        self.tmrProgresso.set_enabled(ui, true);
        (self.data.geracao, varredura)
    }

    // Terminou (ou foi cancelada): esconde o Cancelar e para o progresso
    fn fim_da_leitura(&mut self, ui: &mut Ui) {
        self.data.varredura = None;
        self.btnCancelar.set_visible(ui, false);
        self.tmrProgresso.set_enabled(ui, false);
        self.btnEscolher.set_enabled(ui, true);
        self.btnAbrirCaminho.set_enabled(ui, true);
    }

    // #region Filtro e exportação
    // O filtro redesenha a visão atual só com os nós que casam
    pub fn edtFiltro_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, value: String) {
        self.filtrar(ui, value);
    }

    // Exporta a visão em PNG
    pub fn btnPng_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.pedir_exportacao(ui, true);
    }

    // Exporta a visão em SVG
    pub fn btnSvg_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.pedir_exportacao(ui, false);
    }

    // Abre o diálogo com o filtro e o nome do formato
    fn pedir_exportacao(&mut self, ui: &mut Ui, png: bool) {
        let nome = self.data.projeto.as_ref().map_or("diagrama".to_string(), |p| p.nome.clone());
        let pasta = match self.local_atual() {
            Local::Geral => String::new(),
            Local::Pasta(p) | Local::Arquivo(p) => format!("-{}", p.replace(['/', '.'], "-")),
        };
        self.data.exportar_png = png;
        let (filtro, extensao) = if png { ("Imagem PNG|*.png", "png") } else { ("SVG|*.svg", "svg") };
        self.dlgExportar.set_filter(ui, filtro);
        self.dlgExportar.set_file_name(ui, format!("{nome}{pasta}.{extensao}"));
        self.dlgExportar.execute(ui);
    }

    // Grava a visão (com o filtro) no arquivo escolhido
    pub fn dlgExportar_select(&mut self, ui: &mut Ui, _sender: crate::generated::SaveDialog, value: Vec<String>) {
        let Some(destino) = value.into_iter().next() else { return };
        let Some((local, nivel)) = self.data.historico.atual() else { return };
        let diagrama = analise::filtrar(&nivel.visao, &nivel.filtro);
        let nome = self.data.projeto.as_ref().map_or(String::new(), |p| p.nome.clone());
        let titulo = match local {
            Local::Geral => nome,
            Local::Pasta(pasta) => format!("{nome} — {pasta}/"),
            Local::Arquivo(arquivo) => format!("{nome} — {arquivo}"),
        };
        let svg = analise::svg(&diagrama, &titulo, &self.data.em_ciclo);
        let bytes = if self.data.exportar_png { crate::compartilhado::desenho::svg_para_png(&svg, 2.0) } else { Ok(svg.into_bytes()) };
        match bytes.and_then(|b| std::fs::write(&destino, b).map_err(|e| crate::compartilhado::arquivo::erro_gravacao(&e, &destino))) {
            Ok(()) => crate::compartilhado::avisos::sucesso(ui, "Exportado", &destino),
            Err(erro) => crate::compartilhado::avisos::erro(ui, "Não exportado", &erro),
        }
    }
    // #endregion

    // #region Navegação: voltar e avançar
    // Botão Voltar
    pub fn btnVoltar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.voltar(ui);
    }

    // Botão Avançar
    pub fn btnAvancar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.avancar(ui);
    }

    // Botões voltar/avançar do mouse
    pub fn frmDiagram_navigate(&mut self, ui: &mut Ui, _sender: crate::generated::Form, value: String) {
        if value == "forward" {
            self.avancar(ui);
        } else {
            self.voltar(ui);
        }
    }

    // Alt+← e Backspace voltam (Backspace só fora dos campos de texto); Alt+→ avança
    pub fn frmDiagram_keyDown(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Form,
        value: aylis::prelude::KeyEvent,
    ) -> Result<(), String> {
        let alt = value.modifiers.alt;
        let digitando = || {
            let raiz = ui.root_of(self.form.id());
            ui.focused(raiz)
                .and_then(|f| ui.class_name(f))
                .is_some_and(|c| matches!(c, "Edit" | "Memo" | "CodeEditor"))
        };
        // No grafo: as setas andam pelos nós, Home/End vão às pontas e Enter abre o nó
        let no_grafo = self.grafo_atual().is_some_and(|g| ui.focused(ui.root_of(self.form.id())) == Some(g));
        let tratou = match value.key {
            Key::Left if alt => self.voltar(ui),
            Key::Right if alt => self.avancar(ui),
            Key::Right | Key::Down if no_grafo => self.andar_nos(ui, 1),
            Key::Left | Key::Up if no_grafo => self.andar_nos(ui, -1),
            Key::Home if no_grafo => self.andar_nos(ui, i64::MIN),
            Key::End if no_grafo => self.andar_nos(ui, i64::MAX),
            Key::Enter if no_grafo => self.abrir_selecionado(ui),
            // Backspace volta; na raiz, não faz nada (o grafo apagaria o nó selecionado)
            Key::Backspace if !alt && !digitando() => {
                self.voltar(ui);
                true
            }
            Key::Delete if no_grafo => true,
            _ => false,
        };
        if tratou {
            ui.suppress_key();
        }
        Ok(())
    }
    // #endregion
}
