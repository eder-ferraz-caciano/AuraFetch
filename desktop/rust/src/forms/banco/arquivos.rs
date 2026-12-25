//! Abrir e salvar o diagrama (JSON versionável), importar DDL (.sql) e exportar PNG, SVG, PDF,
//! o dicionário em Excel e o DDL.

#[allow(unused_imports)]
use super::*;

use crate::compartilhado::desenho;
use crate::modulos::banco::ddl::{self, Dialeto};
use crate::modulos::banco::{cena, importar, modelo, planilha};

impl FrmBanco {
    // #region Modo QA
    // O caminho do campo de QA (só aparece com a feature `qa` e o token): os botões de
    // arquivo usam ele em vez do diálogo nativo, que o MCP de QA não alcança
    pub(super) fn caminho_qa(&self, ui: &Ui) -> Option<String> {
        if !self.edtQaCaminho.visible(ui) {
            return None;
        }
        Some(self.edtQaCaminho.text(ui).trim().to_string()).filter(|c| !c.is_empty())
    }

    // Mostra o campo de QA quando o app foi aberto para QA automatizado
    pub(super) fn preparar_qa(&mut self, ui: &mut Ui) {
        let qa = cfg!(feature = "qa") && std::env::var("AURAFETCH_QA_TOKEN").is_ok_and(|t| !t.trim().is_empty());
        self.edtQaCaminho.set_visible(ui, qa);
    }
    // #endregion

    // #region Abrir e importar
    // Lê um diagrama salvo
    pub(super) fn abrir_arquivo(&mut self, ui: &mut Ui, caminho: &str) {
        let resultado = std::fs::read_to_string(caminho)
            .map_err(|e| crate::compartilhado::arquivo::erro(&e))
            .and_then(|t| modelo::de_json(&t));
        match resultado {
            Ok(diagrama) => {
                let projeto = format!("arquivo:{caminho}");
                self.carregar(ui, diagrama, projeto, "arquivo");
            }
            Err(erro) => self.lblStatus.set_text(ui, format!("⚠ Não abri {caminho}: {erro}")),
        }
    }

    // Importa um DDL
    pub(super) fn importar_sql(&mut self, ui: &mut Ui, caminho: &str) {
        let nome = std::path::Path::new(caminho).file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let resultado = std::fs::read_to_string(caminho)
            .map_err(|e| crate::compartilhado::arquivo::erro(&e))
            .and_then(|t| importar::importar(&t, &nome));
        match resultado {
            Ok(importado) => {
                let pulados = importado.pulados;
                self.carregar(ui, importado.diagrama, format!("sql:{caminho}"), ".sql");
                if pulados > 0 {
                    let status = self.lblStatus.text(ui);
                    self.lblStatus.set_text(ui, format!("{status} ({pulados} comando(s) que não são de tabela foram pulados.)"));
                }
            }
            Err(erro) => self.lblStatus.set_text(ui, format!("⚠ Não importei {caminho}: {erro}")),
        }
    }
    // #endregion

    // #region Exportar
    // Abre o diálogo de salvar com o filtro e o nome do formato
    pub(super) fn pedir_destino(&mut self, ui: &mut Ui, formato: Formato) {
        let Some(d) = self.diagrama(ui).filter(|d| !d.tabelas.is_empty()) else {
            self.lblStatus.set_text(ui, "Abra ou desenhe um diagrama antes de exportar.");
            return;
        };
        let base = nome_de_arquivo(&d.nome);
        let (filtro, arquivo, titulo) = match formato {
            Formato::Png => ("Imagem PNG|*.png", format!("{base}.png"), "Exportar a imagem (PNG)"),
            Formato::Svg => ("SVG|*.svg", format!("{base}.svg"), "Exportar o desenho (SVG)"),
            Formato::Pdf => ("PDF|*.pdf", format!("{base}.pdf"), "Exportar para imprimir (PDF)"),
            Formato::Planilha => ("Excel|*.xlsx", format!("{base}-dicionario.xlsx"), "Exportar o dicionário de dados"),
            Formato::Json => ("Diagrama do AuraFetch|*.json", format!("{base}.aurabanco.json"), "Salvar o diagrama"),
            Formato::DdlPostgres => ("SQL|*.sql", format!("{base}-postgres.sql"), "Salvar o DDL do PostgreSQL"),
            Formato::DdlMysql => ("SQL|*.sql", format!("{base}-mysql.sql"), "Salvar o DDL do MySQL"),
        };
        if let Some(caminho) = self.caminho_qa(ui) {
            self.exportar(ui, &caminho, formato);
            return;
        }
        self.data.exportar = Some(formato);
        self.dlgExportar.set_filter(ui, filtro);
        self.dlgExportar.set_file_name(ui, arquivo);
        self.dlgExportar.set_title(ui, titulo);
        self.dlgExportar.execute(ui);
    }

    // Gera e grava o arquivo (o realce da tabela escolhida não vai para a exportação)
    pub(super) fn exportar(&mut self, ui: &mut Ui, caminho: &str, formato: Formato) {
        let Some(d) = self.diagrama(ui) else { return };
        let bytes: Result<Vec<u8>, String> = match formato {
            Formato::Png => desenho::svg_para_png(&cena::svg(&d, None), 2.0),
            Formato::Svg => Ok(cena::svg(&d, None).into_bytes()),
            Formato::Pdf => desenho::svg_para_pdf(&cena::svg(&d, None)),
            Formato::Planilha => planilha::dicionario(&d),
            Formato::Json => modelo::para_json(&d).map(String::into_bytes),
            Formato::DdlPostgres => Ok(ddl::gerar(&d, Dialeto::Postgres).into_bytes()),
            Formato::DdlMysql => Ok(ddl::gerar(&d, Dialeto::Mysql).into_bytes()),
        };
        let gravado = bytes.and_then(|b| std::fs::write(caminho, b).map_err(|e| crate::compartilhado::arquivo::erro_gravacao(&e, caminho)));
        match gravado {
            Ok(()) => {
                if formato == Formato::Json {
                    // O arquivo vira o projeto: o layout passa a ser salvo com ele
                    self.data.projeto = format!("arquivo:{caminho}");
                    self.salvar_visao(ui);
                }
                if matches!(formato, Formato::DdlPostgres | Formato::DdlMysql) {
                    let dialeto = if formato == Formato::DdlMysql { Dialeto::Mysql } else { Dialeto::Postgres };
                    let _ = self.clpBanco.copy_text(ui, &ddl::gerar(&d, dialeto));
                }
                let extra = if matches!(formato, Formato::DdlPostgres | Formato::DdlMysql) { " (e copiado)" } else { "" };
                self.lblStatus.set_text(ui, format!("✓ Salvo em {caminho}{extra}"));
                crate::compartilhado::avisos::sucesso(ui, "Exportado", caminho);
            }
            Err(erro) => {
                self.lblStatus.set_text(ui, format!("⚠ {erro}"));
                crate::compartilhado::avisos::erro(ui, "Não exportado", &erro);
            }
        }
    }
    // #endregion
}

// #region Auxiliares
// Um nome de arquivo seguro a partir do nome do diagrama
fn nome_de_arquivo(nome: &str) -> String {
    let limpo: String = nome.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '-' }).collect();
    let limpo = limpo.trim_matches('-').to_string();
    if limpo.is_empty() { "diagrama".into() } else { limpo }
}
// #endregion
