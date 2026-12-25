//! Tela do Diagram: escolhe uma pasta local e mostra o mapa da arquitetura, com as pastas
//! e, ao clicar numa delas, os arquivos e as dependências.

use aylis::prelude::handles::Handle;
#[allow(unused_imports)]
use aylis::prelude::*;

use crate::compartilhado::arquivos::Varredura;
use crate::compartilhado::estados::{self, Estado};

use crate::generated::{FrmDiagram, GraphCable, GraphNode};
use crate::modulos::diagram::grafo::{self, Alvo, Diagrama, Projeto, TipoNo};

// #region Estado
/// O projeto analisado e a pasta aberta na visão de arquivos (`None`: visão geral).
#[derive(Default)]
pub struct Data {
    projeto: Option<Projeto>,
    pasta_aberta: Option<String>,
    /// O número da leitura atual: o resultado de uma leitura antiga é descartado.
    geracao: u64,
    /// O controle da leitura em andamento (progresso e cancelar).
    varredura: Option<Varredura>,
    /// O verbo do progresso ("Analisando").
    acao: &'static str,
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
                // Caminho inválido: cancela a leitura em andamento e limpa tudo, como um erro de leitura
                if let Some(anterior) = self.data.varredura.take() {
                    anterior.cancelar();
                }
                self.data.geracao += 1;
                self.receber_analise(ui, "", Err(erro.clone()));
                self.lblPasta.set_text(ui, format!("✖ {erro}"));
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
        self.mostrar_visao_geral(ui);
    }

    // Clique num nó: pasta abre a visão de arquivos; arquivo mostra os detalhes (ou abre a pasta dele)
    pub fn grfDiagrama_node_click(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::NodeGraph,
        value: String,
    ) {
        let Some(projeto) = self.data.projeto.as_ref() else {
            return;
        };
        match grafo::alvo_do_no(&value) {
            Some(Alvo::Pasta(pasta)) => self.abrir_pasta(ui, &pasta),
            Some(Alvo::Arquivo(arquivo)) => {
                let pasta = crate::compartilhado::arquivos::pasta_de(&arquivo).to_string();
                if self.data.pasta_aberta.as_deref() == Some(pasta.as_str()) {
                    let texto = grafo::detalhes_arquivo(projeto, &arquivo);
                    self.mostrar_detalhes(ui, "Arquivo", texto);
                } else {
                    self.abrir_pasta(ui, &pasta);
                }
            }
            None => {}
        }
    }
    // #endregion

    // #region Auxiliares
    // Guarda o resultado da análise e mostra a visão geral (ou o erro)
    fn receber_analise(&mut self, ui: &mut Ui, pasta: &str, resultado: Result<Projeto, String>) {
        self.fim_da_leitura(ui);
        match resultado {
            // Pasta sem arquivo de texto: estado vazio, como no Ingest
            Ok(projeto) if projeto.arquivos.is_empty() => {
                self.data.projeto = None;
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
                self.lblPasta.set_text(ui, resumo);
                self.data.projeto = Some(projeto);
                self.estado(ui, Estado::Pronto);
                self.mostrar_visao_geral(ui);
            }
            Err(erro) => {
                // Nada do projeto anterior fica na tela depois de um erro
                self.data.projeto = None;
                self.data.pasta_aberta = None;
                self.memDetalhes.set_text(ui, "");
                self.btnVisaoGeral.set_enabled(ui, false);
                self.lblPasta.set_text(ui, format!("✖ {erro}"));
                self.estado(ui, Estado::Erro(&erro));
            }
        }
    }

    // Desenha as pastas do projeto
    fn mostrar_visao_geral(&mut self, ui: &mut Ui) {
        let Some(projeto) = self.data.projeto.as_ref() else {
            return;
        };
        let diagrama = grafo::visao_pastas(projeto);
        let texto = grafo::detalhes_pasta(projeto, ".");
        self.data.pasta_aberta = None;
        self.desenhar(ui, &diagrama);
        self.btnVisaoGeral.set_enabled(ui, false);
        self.mostrar_detalhes(ui, "Raiz do projeto", texto);
    }

    // Desenha os arquivos de uma pasta e os vizinhos dela
    fn abrir_pasta(&mut self, ui: &mut Ui, pasta: &str) {
        let Some(projeto) = self.data.projeto.as_ref() else {
            return;
        };
        let diagrama = grafo::visao_arquivos(projeto, pasta);
        let texto = grafo::detalhes_pasta(projeto, pasta);
        self.data.pasta_aberta = Some(pasta.to_string());
        self.desenhar(ui, &diagrama);
        self.btnVisaoGeral.set_enabled(ui, true);
        self.mostrar_detalhes(ui, "Pasta", texto);
    }

    // Passa o diagrama para o NodeGraph
    fn desenhar(&self, ui: &mut Ui, diagrama: &Diagrama) {
        let nos: Vec<GraphNode> = diagrama
            .nos
            .iter()
            .map(|no| GraphNode {
                id: no.id.clone(),
                title: no.titulo.clone(),
                subtitle: no.subtitulo.clone(),
                icon: match no.tipo {
                    TipoNo::Pasta => "folder".into(),
                    TipoNo::Arquivo | TipoNo::Externo => "description".into(),
                },
                color: Color::from_hex(match no.tipo {
                    TipoNo::Pasta => "#3B82F6",
                    TipoNo::Arquivo => "#10B981",
                    TipoNo::Externo => "#9CA3AF",
                }),
                x: no.x,
                y: no.y,
                width: Some(280.0),
                ..GraphNode::default()
            })
            .collect();
        let cabos: Vec<GraphCable> = diagrama
            .ligacoes
            .iter()
            .enumerate()
            .map(|(i, l)| GraphCable {
                id: format!("c{i}"),
                from: l.de.clone(),
                to: l.para.clone(),
                label: if l.quantidade > 1 {
                    l.quantidade.to_string()
                } else {
                    String::new()
                },
                ..GraphCable::default()
            })
            .collect();
        self.grfDiagrama.set_cables(ui, &[]);
        self.grfDiagrama.set_nodes(ui, &nos);
        self.grfDiagrama.set_cables(ui, &cabos);
    }

    // Escreve o painel de detalhes
    fn mostrar_detalhes(&self, ui: &mut Ui, titulo: &str, texto: String) {
        self.lblDetalhes.set_text(ui, titulo);
        self.memDetalhes.set_text(ui, texto);
    }
    // #endregion

    // O botão do estado vazio: o mesmo que "Escolher pasta…"
    pub fn estVazio_action(&mut self, ui: &mut Ui, _sender: crate::generated::EmptyState) {
        self.dlgPasta.execute(ui);
    }

    // Troca o estado vazio, carregando ou erro pelo conteúdo e vice-versa
    fn estado(&self, ui: &mut Ui, estado: Estado) {
        estados::mostrar(ui, self.estVazio.id(), self.grfDiagrama.id(), estado);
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
}
