//! Resposta: os auxiliares da tela do HTTP.

#[allow(unused_imports)]
use super::*;

impl FrmHttp {
    // Mostra status, corpo (ou imagem) e headers
    pub(super) fn mostrar_resposta(&mut self, ui: &mut Ui, resposta: Resposta) {
        // Teste falhando aparece no status, não só no console e na aba Testes
        let falhou = match (&self.data.testes, &self.data.atual) {
            (Some((id, titulo, linhas)), Some(atual)) if id == atual && linhas.contains('✖') => {
                format!(" · ✖ {titulo}")
            }
            _ => String::new(),
        };
        self.lblStatus
            .set_text(ui, format!("{}{falhou}", exibicao::status(&resposta)));
        let imagem = resposta.tipo == "image";
        self.estResposta.set_visible(ui, false);
        self.imgResposta.set_visible(ui, imagem);
        self.memResposta.set_visible(ui, !imagem);
        if imagem {
            self.imgResposta.set_image_bytes(ui, &resposta.corpo);
        }
        let texto = exibicao::corpo(&resposta);
        crate::compartilhado::realce::sintaxe_segura(
            ui,
            self.memResposta.id(),
            exibicao::sintaxe(&resposta),
            &texto,
        );
        self.memResposta.set_text(ui, texto);
        self.memHeadersResposta
            .set_text(ui, exibicao::headers(&resposta));
        self.btnCopiarResposta
            .set_enabled(ui, !resposta.corpo.is_empty());
        self.btnSalvarResposta
            .set_enabled(ui, !resposta.corpo.is_empty());
        self.btnAbrirResposta
            .set_enabled(ui, Self::pode_abrir(&resposta));
        self.data.resposta = Some(resposta);
    }

    // Volta ao estado "sem resposta"
    // Falhou antes de sair: o motivo fica na área da resposta (aba Corpo), no aviso, no status e
    // num toast; a resposta anterior some
    pub(super) fn falha_antes_do_envio(&mut self, ui: &mut Ui, erro: &str) {
        self.log(ui, &format!("✖ {erro}"));
        self.mostrar_sem_resposta(ui);
        self.tabResposta.set_tab_index(ui, 0);
        estados::mostrar(
            ui,
            self.estResposta.id(),
            self.memResposta.id(),
            Estado::Erro(&format!("Não enviado: {erro}")),
        );
        // O motivo curto no status (a primeira frase, até 70 letras)
        let curto: String = erro
            .split(": ")
            .next()
            .unwrap_or(erro)
            .trim_end_matches('.')
            .chars()
            .take(70)
            .collect();
        self.lblStatus.set_text(ui, format!("✖ Não enviado: {curto}"));
        self.aviso(ui, &format!("✖ {erro}"));
        crate::compartilhado::avisos::erro(ui, "Não enviado", erro);
    }

    // Retorno de importar/exportar: fica à vista no painel da coleção (e vai para o Console)
    pub(super) fn aviso_colecao(&mut self, ui: &mut Ui, texto: &str) {
        self.log(ui, texto);
        self.lblColecaoAviso.set_text(ui, texto);
        self.lblColecaoAviso.set_visible(ui, !texto.is_empty());
    }

    pub(super) fn mostrar_sem_resposta(&mut self, ui: &mut Ui) {
        self.data.resposta = None;
        estados::mostrar(
            ui,
            self.estResposta.id(),
            self.memResposta.id(),
            Estado::Vazio {
                titulo: "Sem resposta ainda",
                texto: "Clique em Enviar (ou Enter na URL) para ver o status, o tempo, o corpo e os headers.",
                icone: "material:send",
            },
        );
        self.imgResposta.set_visible(ui, false);
        self.lblStatus.set_text(ui, "Resposta");
        self.memResposta.set_text(ui, "");
        self.memHeadersResposta.set_text(ui, "");
        self.btnCopiarResposta.set_enabled(ui, false);
        self.btnAbrirResposta.set_enabled(ui, false);
        self.btnSalvarResposta.set_enabled(ui, false);
    }
}
