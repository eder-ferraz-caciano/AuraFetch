//! Tela do Ingest: escolhe uma pasta e gera o texto único para colar num LLM (com a
//! contagem de tokens) e o RESUMO.md com o mapa do projeto.

use aylis::prelude::handles::Handle;
#[allow(unused_imports)]
use aylis::prelude::*;

use crate::compartilhado::arquivos::Varredura;
use crate::compartilhado::estados::{self, Estado};

use crate::generated::FrmIngest;
use crate::modulos::ingest::resumo::gerar_resumo;
use crate::modulos::ingest::texto::{self, Ingest};
use crate::modulos::ingest::tokens::formatar_tokens;

// #region Estado
/// O último Ingest gerado e a pasta dele.
#[derive(Default)]
pub struct Data {
    pasta: String,
    ingest: Option<Ingest>,
    resumo: String,
    /// O número da leitura atual: o resultado de uma leitura antiga é descartado.
    geracao: u64,
    /// O controle da leitura em andamento (progresso e cancelar).
    varredura: Option<Varredura>,
    /// O verbo do progresso ("Lendo").
    acao: &'static str,
}

/// O Memo mostra até este tamanho; copiar e salvar usam o texto inteiro.
const LIMITE_TELA: usize = 1_000_000;
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmIngest {
    // #region Gerar
    // Abre o diálogo de escolha de pasta
    pub fn btnEscolher_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.dlgPasta.execute(ui);
    }

    // Gera o texto e o resumo em segundo plano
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
            Ok(caminho) => {
                crate::generated::principal::lembrar(ui, "ingest.pasta", &caminho.to_string_lossy());
                self.abrir(ui, caminho.to_string_lossy().into_owned())
            }
            Err(erro) => {
                // Caminho inválido: cancela a leitura em andamento e limpa tudo, como um erro de leitura
                if let Some(anterior) = self.data.varredura.take() {
                    anterior.cancelar();
                }
                self.data.geracao += 1;
                self.receber(ui, String::new(), Err(erro.clone()));
                self.lblSituacao.set_text(ui, format!("✖ {erro}"));
            }
        }
    }

    // Processa a pasta em segundo plano
    fn abrir(&mut self, ui: &mut Ui, pasta: String) {
        self.lblSituacao.set_text(
            ui,
            format!("Lendo {}…", crate::compartilhado::texto::valor(&pasta)),
        );
        self.estado(ui, Estado::Carregando(&pasta));
        self.habilitar(ui, false);
        self.data.acao = "Lendo";
        let (geracao, varredura) = self.inicio_da_leitura(ui);
        let dono = self.form.id();
        let caminho = std::path::PathBuf::from(&pasta);
        let trabalho = move || {
            texto::gerar_com(&caminho, &varredura).map(|ingest| {
                let resumo = gerar_resumo(
                    &caminho,
                    &ingest.nome,
                    &ingest.arquivos,
                    &ingest.omitidos,
                    ingest.tokens,
                );
                (ingest, resumo)
            })
        };
        ui.background(dono, trabalho, move |ui, resultado| {
            ui.with_form::<FrmIngest>(dono, move |form, ui| {
                // Uma leitura mais nova (ou o Cancelar) passou na frente: descarta
                if form.data.geracao == geracao {
                    form.receber(ui, pasta, resultado);
                }
            });
        });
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

    // #region Copiar e salvar
    // Copia o texto inteiro para a área de transferência
    pub fn btnCopiar_click(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Button,
    ) -> Result<(), String> {
        let Some(ingest) = self.data.ingest.as_ref() else {
            return Ok(());
        };
        if !self.clpArea.copy_text(ui, &ingest.texto)? {
            return Err("A área de transferência recusou o texto.".into());
        }
        self.lblSituacao.set_text(
            ui,
            format!("Copiado: {} tokens.", formatar_tokens(ingest.tokens)),
        );
        let resumo = format!("{} tokens", formatar_tokens(ingest.tokens));
        crate::compartilhado::avisos::sucesso(ui, "Copiado", &resumo);
        Ok(())
    }

    // Pergunta onde salvar o texto
    pub fn btnSalvarTexto_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let nome = self
            .data
            .ingest
            .as_ref()
            .map_or("ingest".into(), |i| i.nome.clone());
        self.dlgSalvarTexto
            .set_file_name(ui, format!("{nome}-ingest.txt"));
        self.dlgSalvarTexto.execute(ui);
    }

    // Grava o texto no arquivo escolhido
    pub fn dlgSalvarTexto_select(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::SaveDialog,
        value: Vec<String>,
    ) -> Result<(), String> {
        let (Some(destino), Some(ingest)) = (value.first(), self.data.ingest.as_ref()) else {
            return Ok(());
        };
        std::fs::write(destino, &ingest.texto)
            .map_err(|e| {
                format!(
                    "Não foi possível gravar {destino}: {}",
                    crate::compartilhado::arquivo::erro_gravacao(&e, &destino)
                )
            })?;
        self.lblSituacao
            .set_text(ui, format!("Texto salvo em {destino}"));
        Ok(())
    }

    // Pergunta onde salvar o RESUMO.md, sugerindo a pasta do projeto
    pub fn btnSalvarResumo_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.dlgSalvarResumo
            .set_initial_dir(ui, self.data.pasta.clone());
        self.dlgSalvarResumo.set_file_name(ui, "RESUMO.md");
        self.dlgSalvarResumo.execute(ui);
    }

    // Grava o RESUMO.md no arquivo escolhido
    pub fn dlgSalvarResumo_select(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::SaveDialog,
        value: Vec<String>,
    ) -> Result<(), String> {
        let Some(destino) = value.first() else {
            return Ok(());
        };
        std::fs::write(destino, &self.data.resumo)
            .map_err(|e| {
                format!(
                    "Não foi possível gravar {destino}: {}",
                    crate::compartilhado::arquivo::erro_gravacao(&e, &destino)
                )
            })?;
        self.lblSituacao
            .set_text(ui, format!("RESUMO.md salvo em {destino}"));
        Ok(())
    }
    // #endregion

    // #region Auxiliares
    // Mostra o resultado da geração (ou o erro)
    fn receber(&mut self, ui: &mut Ui, pasta: String, resultado: Result<(Ingest, String), String>) {
        self.fim_da_leitura(ui);
        let (ingest, resumo) = match resultado {
            Ok(par) => par,
            Err(erro) => {
                // Nada da pasta anterior fica na tela (nem para copiar) depois de um erro
                self.data.ingest = None;
                self.data.resumo.clear();
                self.memTexto.set_text(ui, "");
                self.memResumo.set_text(ui, "");
                self.habilitar(ui, false);
                self.lblSituacao.set_text(ui, format!("✖ {erro}"));
                self.estado(ui, Estado::Erro(&erro));
                return;
            }
        };
        // Pasta sem nenhum arquivo de texto: estado vazio, nada para copiar ou salvar
        if ingest.arquivos.is_empty() {
            self.data.ingest = None;
            self.data.resumo.clear();
            self.memTexto.set_text(ui, "");
            self.memResumo.set_text(ui, "");
            self.habilitar(ui, false);
            self.lblSituacao
                .set_text(ui, "A pasta não tem arquivos de texto.");
            self.estado(
                ui,
                Estado::Vazio {
                    titulo: "Nenhum arquivo de texto",
                    texto: "A pasta está vazia ou só tem binários (imagens, executáveis). Escolha a pasta de um projeto.",
                    icone: "material:folder_off",
                },
            );
            return;
        }
        let mut situacao = format!(
            "{} · {} tokens",
            crate::compartilhado::texto::plural(ingest.incluidos, "arquivo", "arquivos"),
            formatar_tokens(ingest.tokens)
        );
        if !ingest.omitidos.is_empty() {
            situacao.push_str(&format!(" · {} só na árvore", ingest.omitidos.len()));
        }
        self.lblSituacao.set_text(ui, situacao);
        self.memTexto.set_text(ui, para_tela(&ingest.texto));
        self.estado(ui, Estado::Pronto);
        self.memResumo.set_text(ui, resumo.clone());
        self.data.pasta = pasta;
        self.data.ingest = Some(ingest);
        self.data.resumo = resumo;
        self.habilitar(ui, true);
    }

    // Liga ou desliga os botões que dependem de um Ingest pronto
    fn habilitar(&self, ui: &mut Ui, pronto: bool) {
        for botao in [self.btnCopiar, self.btnSalvarTexto, self.btnSalvarResumo] {
            botao.set_enabled(ui, pronto);
        }
    }
    // #endregion

    // O botão do estado vazio: o mesmo que "Escolher pasta…"
    pub fn estVazio_action(&mut self, ui: &mut Ui, _sender: crate::generated::EmptyState) {
        self.dlgPasta.execute(ui);
    }

    // Troca o estado vazio, carregando ou erro pelo conteúdo e vice-versa
    fn estado(&self, ui: &mut Ui, estado: Estado) {
        estados::mostrar(ui, self.estVazio.id(), self.memTexto.id(), estado);
    }

    // Progresso da leitura em segundo plano (quantos arquivos já passaram)
    pub fn tmrProgresso_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        if let Some(varredura) = self.data.varredura.as_ref() {
            let vistos = varredura.vistos();
            self.lblSituacao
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
        self.lblSituacao.set_text(ui, "Cancelado.");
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

    // Ao aparecer: os campos vazios voltam com o último valor usado
    pub fn frmIngest_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        ui.poster().post(crate::generated::principal::restaurar_campos);
    }
}

// #region Auxiliares sem tela
// Corta o texto para o Memo (num limite de caractere) e avisa que o resto vai no copiar/salvar
fn para_tela(texto: &str) -> String {
    if texto.len() <= LIMITE_TELA {
        return texto.to_string();
    }
    let mut corte = LIMITE_TELA;
    while !texto.is_char_boundary(corte) {
        corte -= 1;
    }
    format!(
        "{}\n\n[… texto cortado na tela; Copiar e Salvar levam ele inteiro]",
        &texto[..corte]
    )
}
// #endregion
