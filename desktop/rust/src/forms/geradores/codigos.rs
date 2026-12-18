//! Tela Códigos: QR Code e códigos de barras, em lote (uma linha por código), com a prévia
//! da linha escolhida e a exportação em SVG.

use aylis::prelude::handles::Handle;
#[allow(unused_imports)]
use aylis::prelude::*;

use crate::compartilhado::estados::{self, Estado};

use crate::generated::FrmCodigos;
use crate::modulos::geradores::codigos::{self, FORMATOS, Linha};

// #region Estado
/// As linhas do lote (na ordem da lista) e só as válidas (para exportar).
#[derive(Default)]
pub struct Data {
    linhas: Vec<Linha>,
    validas: Vec<String>,
}
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmCodigos {
    // #region Lote e prévia
    // O lote mudou: valida as linhas e mostra a primeira
    pub fn memLote_change(&mut self, ui: &mut Ui, _sender: crate::generated::Memo, _value: String) {
        self.atualizar(ui);
    }

    // Trocar o formato valida tudo de novo
    pub fn cmbFormato_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        let (_, formato, dica) = self.formato(ui);
        self.bcdCodigo.set_format(ui, formato);
        self.lblDica.set_text(ui, dica);
        self.cmbCorrecao.set_enabled(ui, formato == "qr");
        self.atualizar(ui);
    }

    // A correção do QR mudou
    pub fn cmbCorrecao_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        let correcao = self.correcao(ui);
        self.bcdCodigo.set_error_correction(ui, correcao);
    }

    // Escolher uma linha mostra o código dela
    pub fn lstLinhas_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ListBox,
        _value: String,
    ) {
        let indice = usize::try_from(self.lstLinhas.item_index(ui)).ok();
        let Some((numero, linha)) =
            indice.and_then(|i| self.data.linhas.get(i).map(|l| (i + 1, l.clone())))
        else {
            return;
        };
        let (vazio, codigo) = (self.estVazio.id(), self.bcdCodigo.id());
        match linha.erro {
            None => {
                self.bcdCodigo.set_text(ui, linha.texto);
                estados::mostrar(ui, vazio, codigo, Estado::Pronto);
                self.btnSalvar.set_enabled(ui, true);
            }
            // Linha com erro: a prévia não pode continuar com o código de outra linha
            Some(erro) => {
                estados::mostrar(
                    ui,
                    vazio,
                    codigo,
                    Estado::Erro(&format!("Linha {numero}: {erro}")),
                );
                self.btnSalvar.set_enabled(ui, false);
            }
        }
    }
    // #endregion

    // #region Exportação
    // Salva o código da prévia
    pub fn btnSalvar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.dlgSalvar.execute(ui);
    }

    // Grava o SVG do código da prévia
    pub fn dlgSalvar_select(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::SaveDialog,
        value: Vec<String>,
    ) -> Result<(), String> {
        let Some(destino) = value.first() else {
            return Ok(());
        };
        let (_, formato, _) = self.formato(ui);
        let svg = codigos::svg(&self.bcdCodigo.text(ui), formato, self.correcao(ui))?;
        std::fs::write(destino, svg)
            .map_err(|e| format!("Não foi possível gravar {destino}: {e}"))?;
        self.lblDica.set_text(ui, format!("Salvo em {destino}"));
        Ok(())
    }

    // Escolhe a pasta para o lote inteiro
    pub fn btnSalvarLote_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.dlgPasta.execute(ui);
    }

    // Grava um SVG por linha válida na pasta escolhida
    pub fn dlgPasta_select(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::OpenDialog,
        value: Vec<String>,
    ) -> Result<(), String> {
        let Some(pasta) = value.first() else {
            return Ok(());
        };
        let (_, formato, _) = self.formato(ui);
        let correcao = self.correcao(ui);
        for (i, texto) in self.data.validas.iter().enumerate() {
            let destino = std::path::Path::new(pasta).join(codigos::nome_arquivo(texto, i));
            std::fs::write(&destino, codigos::svg(texto, formato, correcao)?)
                .map_err(|e| format!("Não foi possível gravar {}: {e}", destino.display()))?;
        }
        self.lblDica.set_text(
            ui,
            format!("{} SVG salvos em {pasta}", self.data.validas.len()),
        );
        Ok(())
    }
    // #endregion

    // #region Auxiliares
    // Valida o lote, enche a lista e mostra a primeira válida
    fn atualizar(&mut self, ui: &mut Ui) {
        let (_, formato, _) = self.formato(ui);
        let linhas = codigos::validar_lote(&self.memLote.text(ui), formato);
        self.data.validas = linhas
            .iter()
            .filter(|l| l.erro.is_none())
            .map(|l| l.texto.clone())
            .collect();
        let itens: Vec<String> = codigos::descrever_lote(&linhas)
            .lines()
            .map(str::to_string)
            .collect();
        self.lstLinhas.set_items(ui, &itens);
        self.data.linhas = linhas;
        let invalidas = self
            .data
            .linhas
            .len()
            .saturating_sub(self.data.validas.len());
        self.lblDica.set_text(
            ui,
            format!(
                "{}, {invalidas} com erro",
                crate::compartilhado::texto::plural(self.data.validas.len(), "válido", "válidos")
            ),
        );
        self.btnSalvarLote
            .set_enabled(ui, !self.data.validas.is_empty());
        let (vazio, codigo) = (self.estVazio.id(), self.bcdCodigo.id());
        match self.data.validas.first().cloned() {
            Some(primeira) => {
                self.bcdCodigo.set_text(ui, primeira);
                estados::mostrar(ui, vazio, codigo, Estado::Pronto);
                self.btnSalvar.set_enabled(ui, true);
            }
            None if self.data.linhas.is_empty() => {
                self.btnSalvar.set_enabled(ui, false);
                estados::mostrar(
                    ui,
                    vazio,
                    codigo,
                    Estado::Vazio {
                        titulo: "Nada para mostrar ainda",
                        texto: "Digite um código por linha à esquerda: a prévia aparece aqui.",
                        icone: "material:qr_code_2",
                    },
                )
            }
            None => {
                self.btnSalvar.set_enabled(ui, false);
                estados::mostrar(
                    ui,
                    vazio,
                    codigo,
                    Estado::Erro(
                        "Nenhuma linha vale neste formato: veja o erro de cada uma na lista.",
                    ),
                )
            }
        }
    }

    // O formato escolhido (rótulo, nome no Aylis, dica)
    fn formato(&self, ui: &Ui) -> (&'static str, &'static str, &'static str) {
        let indice = usize::try_from(self.cmbFormato.item_index(ui)).unwrap_or(0);
        FORMATOS.get(indice).copied().unwrap_or(FORMATOS[0])
    }

    // A correção de erro escolhida para o QR
    fn correcao(&self, ui: &Ui) -> ErrorCorrection {
        match self.cmbCorrecao.item_index(ui) {
            0 => ErrorCorrection::Low,
            2 => ErrorCorrection::Quartile,
            3 => ErrorCorrection::High,
            _ => ErrorCorrection::Medium,
        }
    }
    // #endregion
}
