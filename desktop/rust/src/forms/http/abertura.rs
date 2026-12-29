//! Abertura: carga da coleção e layout da tela do HTTP.

#[allow(unused_imports)]
use super::*;

impl FrmHttp {

    // #region Corpos dos eventos
    // Na primeira vez, lê a coleção do disco e abre a primeira requisição
    pub(super) fn carregar_colecao(&mut self, ui: &mut Ui) {
        if self.data.carregado {
            return;
        }
        self.data.carregado = true;
        self.data.arquivo = match armazenamento::arquivo_padrao() {
            Ok(arquivo) => arquivo,
            Err(erro) => {
                // Sem pasta de dados: a tela abre, mas avisa que nada será gravado
                self.aviso(ui, &format!("✖ {erro} A coleção não será gravada."));
                self.log(ui, &format!("✖ {erro}"));
                self.data.arquivo = PathBuf::new();
                self.redesenhar_arvore(ui);
                return;
            }
        };
        match armazenamento::carregar(&self.data.arquivo) {
            Ok(mut banco) => {
                // Cookies de sessão e vencidos não sobrevivem a reabrir o app
                let agora = crate::modulos::http::cookies::agora();
                for w in &mut banco.collection {
                    if let Some(p) = w.workspace_config.as_mut().and_then(|c| c.cookies.as_mut()) {
                        p.limpar_sessao(agora);
                    }
                }
                // As marcas do chaveiro voltam a ser as senhas e tokens
                if let Some(aviso) = crate::modulos::http::segredos::ao_carregar(&mut banco) {
                    self.aviso(ui, &format!("⚠ {aviso}"));
                    self.log(ui, &format!("⚠ {aviso}"));
                }
                self.data.banco = banco;
            }
            Err(erro) => {
                // O arquivo ruim fica intacto: a tela começa vazia e não grava por cima
                self.data.arquivo = PathBuf::new();
                self.aviso(
                    ui,
                    &format!("✖ {erro} A coleção não será gravada até o arquivo ser corrigido."),
                );
                self.log(ui, &format!("✖ {erro}"));
            }
        }
        self.redesenhar_arvore(ui);
        let primeira = primeira_requisicao(&self.data.banco.collection);
        self.abrir(ui, primeira);
    }

    // Colunas proporcionais à largura e editor da requisição proporcional à altura
    pub(super) fn ajustar_layout(&mut self, ui: &mut Ui) {
        let Some(r) = ui.absolute_rect(self.form.id()) else {
            return;
        };
        let (largura, altura) = (f64::from(r.width), f64::from(r.height));
        if largura > 0.0 {
            let colecao = (largura * 0.26).clamp(160.0, 340.0).round();
            self.pnlColecao.set_width(ui, colecao);
            // GraphQL: as variáveis ao lado da query (embaixo, a query ficava com 0–17 px)
            let editor = largura - colecao - 120.0;
            self.pnlGraphqlVars
                .set_width(ui, (editor * 0.4).clamp(150.0, 420.0).round());
            // Binário em janela estreita: combo menor e "Escolher…" só com o ícone, para o
            // caminho do arquivo continuar legível (QA r16: 97 px em 760×640)
            let estreito = editor < 600.0;
            self.cmbCorpo
                .set_width(ui, if estreito { 130.0 } else { 200.0 });
            self.btnArquivo
                .set_width(ui, if estreito { 40.0 } else { 110.0 });
            self.btnArquivo
                .set_text(ui, if estreito { "" } else { "Escolher…" });
        }
        if altura > 0.0 {
            // Com o painel de cURL aberto, ele e as abas da requisição encolhem para a resposta
            // continuar com altura útil (QA r12: 0 px em 760×640)
            let aberto = self.pnlCurl.visible(ui);
            let curl = (altura * 0.22).clamp(120.0, 176.0).round();
            if aberto {
                self.pnlCurl.set_height(ui, curl);
            }
            let (resto, fator, minimo) = if aberto {
                (altura - curl, 0.24, 96.0)
            } else {
                (altura, 0.38, 240.0)
            };
            self.tabRequisicao
                .set_height(ui, (resto * fator).clamp(minimo, 320.0).round());
        }
    }
    // #endregion
}
