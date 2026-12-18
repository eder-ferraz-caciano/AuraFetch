//! Tela do Ingest: escolhe uma pasta e gera o texto único para colar num LLM (com a
//! contagem de tokens) e o RESUMO.md com o mapa do projeto.

use aylis::prelude::handles::Handle;
#[allow(unused_imports)]
use aylis::prelude::*;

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
            Ok(caminho) => self.abrir(ui, caminho.to_string_lossy().into_owned()),
            Err(erro) => self.lblSituacao.set_text(ui, format!("✖ {erro}")),
        }
    }

    // Processa a pasta em segundo plano
    fn abrir(&mut self, ui: &mut Ui, pasta: String) {
        self.lblSituacao.set_text(ui, format!("Lendo {pasta}…"));
        self.estado(ui, Estado::Carregando(&pasta));
        self.habilitar(ui, false);
        self.btnEscolher.set_enabled(ui, false);
        self.btnAbrirCaminho.set_enabled(ui, false);
        let dono = self.form.id();
        let caminho = std::path::PathBuf::from(&pasta);
        let trabalho = move || {
            texto::gerar(&caminho).map(|ingest| {
                let resumo = gerar_resumo(&caminho, &ingest.nome, &ingest.arquivos, ingest.tokens);
                (ingest, resumo)
            })
        };
        ui.background(dono, trabalho, move |ui, resultado| {
            ui.with_form::<FrmIngest>(dono, move |form, ui| form.receber(ui, pasta, resultado));
        });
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
            .map_err(|e| format!("Não foi possível gravar {destino}: {e}"))?;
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
            .map_err(|e| format!("Não foi possível gravar {destino}: {e}"))?;
        self.lblSituacao
            .set_text(ui, format!("RESUMO.md salvo em {destino}"));
        Ok(())
    }
    // #endregion

    // #region Auxiliares
    // Mostra o resultado da geração (ou o erro)
    fn receber(&mut self, ui: &mut Ui, pasta: String, resultado: Result<(Ingest, String), String>) {
        self.btnEscolher.set_enabled(ui, true);
        self.btnAbrirCaminho.set_enabled(ui, true);
        let (ingest, resumo) = match resultado {
            Ok(par) => par,
            Err(erro) => {
                self.lblSituacao
                    .set_text(ui, "Não foi possível ler a pasta.");
                self.estado(ui, Estado::Erro(&erro));
                return;
            }
        };
        let mut situacao = format!(
            "{} arquivos · {} tokens",
            ingest.incluidos,
            formatar_tokens(ingest.tokens)
        );
        if !ingest.omitidos.is_empty() {
            situacao.push_str(&format!(" · {} só na árvore", ingest.omitidos.len()));
        }
        self.lblSituacao.set_text(ui, situacao);
        self.memTexto.set_text(ui, para_tela(&ingest.texto));
        self.estado(ui, Estado::Pronto);
        self.memResumo.set_text(ui, resumo.clone());
        self.data = Data {
            pasta,
            ingest: Some(ingest),
            resumo,
        };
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
