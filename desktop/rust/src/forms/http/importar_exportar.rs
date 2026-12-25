//! Importar e exportar, Código: os auxiliares da tela do HTTP.

#[allow(unused_imports)]
use super::*;

impl FrmHttp {
    // Modo QA (AURAFETCH_QA_TOKEN): o campo de caminho troca os diálogos nativos, que o MCP
    // não alcança; fora do modo QA o campo nem aparece
    // None: abre o diálogo; Some(None): caminho recusado (já avisado); Some(Some(c)): usa c
    pub(super) fn caminho_qa(&mut self, ui: &mut Ui) -> Option<Option<String>> {
        if !modo_qa() {
            return None;
        }
        let caminho = self.edtQaCaminho.text(ui).trim().to_string();
        if caminho.is_empty() {
            // Vazio: o diálogo abre, e o aviso antigo ("✔ … salvo em") não fica parecendo o novo
            self.aviso_colecao(
                ui,
                "Campo de QA vazio: escolha o arquivo na janela que abriu.",
            );
            return None;
        }
        if !std::path::Path::new(&caminho).is_absolute() {
            self.aviso_colecao(
                ui,
                "✖ O caminho de QA precisa ser absoluto (começar com /): relativo gravaria na pasta de trabalho do app.",
            );
            return Some(None);
        }
        Some(Some(caminho))
    }

    // Grava o export só para o dono (0600: pode ter tokens e senhas)
    pub(super) fn gravar_exportacao(&mut self, ui: &mut Ui, destino: &str) {
        self.exportar_em(ui, destino, false);
    }

    // Grava o export; sem `com_segredos`, as senhas e tokens ficam de fora e a barra oferece
    // exportar de novo com eles
    pub(super) fn exportar_em(&mut self, ui: &mut Ui, destino: &str, com_segredos: bool) {
        let destino = destino.to_string();
        let workspace = self
            .workspace_atual()
            .map(|w| (w.id.clone(), w.name.clone(), contar(w)));
        let id = workspace.as_ref().map(|w| w.0.clone());
        let segredos = crate::modulos::http::segredos::contar(&self.data.banco);
        let resultado = intercambio::exportar(&self.data.banco, id.as_deref(), com_segredos)
            .and_then(|texto| {
            crate::compartilhado::arquivo::gravar_privado(&destino, texto.as_bytes())
        });
        match resultado {
            Ok(()) => {
                // Diz o que foi: o workspace e quantas requisições, ou a coleção toda
                let oque = match &workspace {
                    Some((_, nome, n)) => format!(
                        "workspace \"{}\" ({})",
                        crate::compartilhado::texto::valor(nome),
                        crate::compartilhado::texto::plural(*n, "requisição", "requisições")
                    ),
                    None => "a coleção inteira".to_string(),
                };
                let quantos =
                    crate::compartilhado::texto::plural(segredos, "senha/token", "senhas/tokens");
                let fora = match segredos {
                    0 => String::new(),
                    _ if com_segredos => format!(" (com {quantos})"),
                    _ => format!(" ({quantos} de fora)"),
                };
                self.aviso_colecao(ui, &format!("✔ Exportado {oque}{fora} em {destino}"));
                crate::compartilhado::avisos::sucesso(ui, &format!("Exportado {oque}"), &destino);
                if com_segredos {
                    // N4: a barra some e a confirmação diz que saiu com os segredos
                    self.fechar_confirmacao(ui);
                } else if segredos > 0 {
                    self.confirmar(
                        ui,
                        Acao::ExportarComSegredos(destino.clone()),
                        "O export saiu sem senhas e tokens. Exportar de novo com eles?",
                        "Incluir segredos",
                    );
                }
            }
            Err(erro) => {
                self.aviso_colecao(ui, &format!("✖ Não exportou: {erro}"));
                crate::compartilhado::avisos::erro(ui, "Não exportou", &erro);
            }
        }
    }

    // Gera o snippet da requisição aberta na linguagem escolhida
    pub(super) fn atualizar_codigo(&mut self, ui: &mut Ui) {
        // Só quando a aba Código está à vista (Corpo, Headers, Console, Código)
        if self.tabResposta.tab_index(ui) != 3 {
            return;
        }
        let (Some(id), Some(r)) = (self.data.atual.clone(), self.requisicao_atual().cloned())
        else {
            self.memCodigoGerado.set_text(ui, "");
            return;
        };
        let (texto, sintaxe) = match montagem::montar(&self.data.banco, &id, &r) {
            Ok(p) => match self.cmbCodigo.item_index(ui) {
                1 => (intercambio::para_fetch(&p), "javascript"),
                2 => (intercambio::para_python(&p), "python"),
                _ => (intercambio::para_curl(&p), "shell"),
            },
            Err(erro) => (format!("# {erro}"), "shell"),
        };
        crate::compartilhado::realce::sintaxe_segura(
            ui,
            self.memCodigoGerado.id(),
            sintaxe,
            &texto,
        );
        self.memCodigoGerado.set_text(ui, texto);
    }
}
