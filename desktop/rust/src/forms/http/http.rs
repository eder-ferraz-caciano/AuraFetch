//! A tela HTTP: a coleção em árvore (workspace › pasta › requisição), o editor da
//! requisição (URL, Params, Headers, Auth, Body), o envio em segundo plano e a resposta.
//! Tudo o que se edita vai para a coleção e é gravado (com uma pausa) no arquivo do app.

use std::path::PathBuf;

use aylis::prelude::handles::Handle;
#[allow(unused_imports)]
use aylis::prelude::*;

use crate::compartilhado::estados::{self, Estado};
use crate::generated::FrmHttp;
use crate::modulos::http::envio::{self, Resposta};
use crate::modulos::http::exibicao::{self, Caminhos};
use crate::modulos::http::modelo::{
    self, ArquivoEscolhido, Banco, Historico, No, OAuth2, Requisicao,
};
use crate::modulos::http::{armazenamento, montagem, pares};

// #region Estado
/// O estado da tela: a coleção carregada, o nó aberto e o envio em andamento.
#[derive(Default)]
pub struct Data {
    banco: Banco,
    arquivo: PathBuf,
    carregado: bool,
    /// O id do nó aberto no editor.
    atual: Option<String>,
    /// O caminho (índices) de cada id na árvore mostrada.
    caminhos: Caminhos,
    /// O número do envio: a resposta de um envio cancelado é descartada.
    geracao: u64,
    /// A última resposta (para copiar e salvar).
    resposta: Option<Resposta>,
}

/// Os tipos de auth na ordem do combo.
const AUTH: [&str; 6] = ["inherit", "none", "bearer", "basic", "apikey", "oauth2"];
/// Os tipos de corpo na ordem do combo.
const CORPOS: [&str; 5] = ["none", "json", "urlencoded", "form-data", "binary"];
/// Os métodos na ordem do combo.
const METODOS: [&str; 5] = ["GET", "POST", "PUT", "PATCH", "DELETE"];
/// Quantas linhas o histórico do workspace guarda.
const HISTORICO_MAXIMO: usize = 100;
// #endregion

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmHttp {
    // #region Abertura
    // Na primeira vez, lê a coleção do disco e abre a primeira requisição
    pub fn frmHttp_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        if self.data.carregado {
            return;
        }
        self.data.carregado = true;
        self.data.arquivo = armazenamento::arquivo_padrao();
        match armazenamento::carregar(&self.data.arquivo) {
            Ok(banco) => self.data.banco = banco,
            Err(erro) => {
                // O arquivo ruim fica intacto: a tela começa vazia e não grava por cima
                self.data.arquivo = PathBuf::new();
                self.aviso(
                    ui,
                    &format!("✖ {erro} A coleção não será gravada até o arquivo ser corrigido."),
                );
            }
        }
        self.redesenhar_arvore(ui);
        let primeira = primeira_requisicao(&self.data.banco.collection);
        self.abrir(ui, primeira);
    }

    // Colunas proporcionais à largura e editor da requisição proporcional à altura
    pub fn frmHttp_resize(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        let Some(r) = ui.absolute_rect(self.form.id()) else {
            return;
        };
        let (largura, altura) = (f64::from(r.width), f64::from(r.height));
        if largura > 0.0 {
            self.pnlColecao
                .set_width(ui, (largura * 0.27).clamp(230.0, 340.0).round());
        }
        if altura > 0.0 {
            self.tabRequisicao
                .set_height(ui, (altura * 0.36).clamp(190.0, 320.0).round());
        }
    }
    // #endregion

    // #region Árvore
    // Escolheu um nó: abre no editor
    pub fn trvColecao_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::TreeView,
        _value: String,
    ) {
        let id = ui
            .get::<TreeView>(self.trvColecao.id())
            .and_then(|t| t.selected().map(|n| n.data.clone()));
        if id != self.data.atual {
            self.abrir(ui, id);
        }
    }

    // Abriu um ramo: lembra (volta aberto na próxima vez)
    pub fn trvColecao_expand(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::TreeView,
        _value: String,
    ) {
        self.lembrar_ramo(ui, true);
    }

    // Fechou um ramo: lembra
    pub fn trvColecao_collapse(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::TreeView,
        _value: String,
    ) {
        self.lembrar_ramo(ui, false);
    }

    // Guarda no nó se o ramo ficou aberto
    fn lembrar_ramo(&mut self, ui: &mut Ui, aberto: bool) {
        let caminho = ui
            .get::<TreeView>(self.trvColecao.id())
            .and_then(|t| t.last_toggled());
        let Some(id) = caminho.and_then(|c| exibicao::id_de(&self.data.caminhos, &c)) else {
            return;
        };
        if let Some(no) = modelo::achar_mut(&mut self.data.banco.collection, &id) {
            no.expanded = Some(aberto);
            self.agendar_gravacao(ui);
        }
    }

    // Refaz a árvore a partir da coleção e mantém o nó aberto escolhido
    fn redesenhar_arvore(&mut self, ui: &mut Ui) {
        let (nos, caminhos) = exibicao::arvore(&self.data.banco.collection);
        let escolhido = self
            .data
            .atual
            .as_deref()
            .and_then(|id| exibicao::caminho_de(&caminhos, id));
        self.data.caminhos = caminhos;
        if let Some(arvore) = ui.get_mut::<TreeView>(self.trvColecao.id()) {
            arvore.set_nodes(nos);
            arvore.set_selected_path(escolhido);
        }
        ui.invalidate();
        let tem = self.data.atual.is_some();
        self.btnDuplicar.set_enabled(ui, tem);
        self.btnExcluir.set_enabled(ui, tem);
    }
    // #endregion

    // #region Coleção
    // Cria uma requisição na pasta escolhida (ou na pasta da requisição escolhida)
    pub fn btnNovaRequisicao_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let no = modelo::nova_requisicao("Nova requisição");
        self.incluir(ui, no);
    }

    // Cria uma pasta no mesmo lugar
    pub fn btnNovaPasta_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let no = modelo::nova_pasta("Nova pasta");
        self.incluir(ui, no);
    }

    // Duplica o nó aberto, ao lado dele
    pub fn btnDuplicar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(id) = self.data.atual.clone() else {
            return;
        };
        let Some(original) = modelo::achar(&self.data.banco.collection, &id) else {
            return;
        };
        if original.tipo == "workspace" {
            let copia = modelo::duplicar(original);
            let novo = copia.id.clone();
            self.data.banco.collection.push(copia);
            self.depois_de_mudar(ui, Some(novo));
            return;
        }
        let copia = modelo::duplicar(original);
        let novo = copia.id.clone();
        let pai = self.pai_de(&id);
        if let Some(pai) = pai {
            let _ = modelo::inserir(&mut self.data.banco.collection, &pai, copia);
        }
        self.depois_de_mudar(ui, Some(novo));
    }

    // Exclui o nó aberto, depois de confirmar
    pub fn btnExcluir_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(id) = self.data.atual.clone() else {
            return;
        };
        let Some(no) = modelo::achar(&self.data.banco.collection, &id) else {
            return;
        };
        let quantos = contar_requisicoes(no);
        let o_que = match no.tipo.as_str() {
            "request" => format!("a requisição \"{}\"", no.name),
            "folder" => format!("a pasta \"{}\" e as {} requisições dela", no.name, quantos),
            _ => format!(
                "o workspace \"{}\" e as {} requisições dele",
                no.name, quantos
            ),
        };
        let dono = self.form.id();
        message_dlg(
            ui,
            &format!("Excluir {o_que}? Não dá para desfazer."),
            DlgKind::Confirmation,
            &[ModalResult::Yes, ModalResult::No],
            move |ui, resposta| {
                if resposta == ModalResult::Yes {
                    ui.with_form::<FrmHttp>(dono, move |form, ui| {
                        modelo::remover(&mut form.data.banco.collection, &id);
                        form.depois_de_mudar(ui, None);
                    });
                }
            },
        );
    }

    // Põe um nó novo na pasta ou workspace do nó aberto (sem workspace, cria um)
    fn incluir(&mut self, ui: &mut Ui, no: No) {
        if self.data.banco.collection.is_empty() {
            self.data
                .banco
                .collection
                .push(modelo::novo_workspace("Meu workspace"));
        }
        let destino = match self
            .data
            .atual
            .as_deref()
            .and_then(|id| modelo::achar(&self.data.banco.collection, id))
        {
            Some(n) if n.tipo != "request" => n.id.clone(),
            Some(n) => self
                .pai_de(&n.id.clone())
                .unwrap_or_else(|| self.data.banco.collection[0].id.clone()),
            None => self.data.banco.collection[0].id.clone(),
        };
        let novo = no.id.clone();
        let _ = modelo::inserir(&mut self.data.banco.collection, &destino, no);
        self.depois_de_mudar(ui, Some(novo));
    }

    // O id do pai de um nó
    fn pai_de(&self, id: &str) -> Option<String> {
        let trilha = modelo::caminho(&self.data.banco.collection, id);
        trilha.len().checked_sub(2).map(|i| trilha[i].id.clone())
    }

    // Depois de criar, duplicar ou excluir: grava, redesenha e abre o nó
    fn depois_de_mudar(&mut self, ui: &mut Ui, abrir: Option<String>) {
        self.gravar_agora(ui);
        self.data.atual = abrir.clone();
        self.redesenhar_arvore(ui);
        self.abrir(ui, abrir);
    }
    // #endregion

    // #region Editor
    // Mostra o nó no editor (requisição) ou o estado vazio (pasta, workspace, nada)
    fn abrir(&mut self, ui: &mut Ui, id: Option<String>) {
        self.data.atual = id.clone();
        self.data.resposta = None;
        self.mostrar_sem_resposta(ui);
        let no = id
            .as_deref()
            .and_then(|i| modelo::achar(&self.data.banco.collection, i))
            .cloned();
        self.redesenhar_arvore(ui);
        let Some(no) = no else {
            self.estado(ui, Estado::Vazio {
                titulo: "Escolha uma requisição",
                texto: "Escolha uma requisição na coleção à esquerda, ou crie uma com + Requisição.",
                icone: "material:api",
            });
            return;
        };
        let Some(r) = no.request.clone() else {
            let texto = format!(
                "{} \"{}\": {}. Escolha uma requisição dela ou crie uma com + Requisição.",
                if no.tipo == "folder" {
                    "Pasta"
                } else {
                    "Workspace"
                },
                no.name,
                crate::compartilhado::texto::plural(
                    contar_requisicoes(&no),
                    "requisição",
                    "requisições"
                )
            );
            self.estado(
                ui,
                Estado::Vazio {
                    titulo: if no.tipo == "folder" {
                        "Pasta"
                    } else {
                        "Workspace"
                    },
                    texto: &texto,
                    icone: if no.tipo == "folder" {
                        "material:folder"
                    } else {
                        "material:workspaces"
                    },
                },
            );
            return;
        };
        self.estado(ui, Estado::Pronto);
        self.edtNome.set_text(ui, no.name.clone());
        let metodo = METODOS
            .iter()
            .position(|m| *m == r.method.to_uppercase())
            .unwrap_or(0);
        self.cmbMetodo.set_item_index(ui, metodo as i64);
        self.edtUrl.set_text(ui, r.url.clone());
        self.memParams
            .set_text(ui, pares::escrever_params(&r.query_params, &r.params));
        self.memHeaders
            .set_text(ui, pares::escrever(&r.headers, ": "));
        let auth = AUTH.iter().position(|a| *a == r.auth.tipo).unwrap_or(0);
        self.cmbAuth.set_item_index(ui, auth as i64);
        self.mostrar_auth(ui, &r);
        let corpo = CORPOS.iter().position(|c| *c == r.body_type).unwrap_or(1);
        self.cmbCorpo.set_item_index(ui, corpo as i64);
        self.mostrar_corpo(ui, &r);
        self.aviso(ui, "");
    }

    // Muda o nome do nó (e da requisição) e a árvore
    pub fn edtNome_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, value: String) {
        let Some(no) = self.no_atual_mut() else {
            return;
        };
        if no.name == value {
            return;
        }
        no.name = value.clone();
        if let Some(r) = no.request.as_mut() {
            r.name = value;
        }
        self.redesenhar_arvore(ui);
        self.agendar_gravacao(ui);
    }

    // Muda o método
    pub fn cmbMetodo_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        value: String,
    ) {
        let mudou = self.alterar(|r| troca(&mut r.method, value.clone()));
        if mudou {
            self.redesenhar_arvore(ui);
            self.agendar_gravacao(ui);
        }
    }

    // Muda a URL
    pub fn edtUrl_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, value: String) {
        if self.alterar(|r| troca(&mut r.url, value.clone())) {
            self.agendar_gravacao(ui);
        }
    }

    // Enter na URL envia
    pub fn edtUrl_keyDown(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Edit,
        value: KeyEvent,
    ) -> Result<(), String> {
        crate::compartilhado::teclas::enter_clica(ui, &value, self.btnEnviar.id());
        Ok(())
    }

    // Params: query (chave = valor) e de caminho (:id = 7)
    pub fn memParams_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::CodeEditor,
        value: String,
    ) {
        let mudou = self.alterar(|r| {
            let (query, caminho) = pares::ler_params(&value, &r.query_params, &r.params);
            troca(&mut r.query_params, query) | troca(&mut r.params, caminho)
        });
        if mudou {
            self.agendar_gravacao(ui);
        }
    }

    // Headers: Nome: valor
    pub fn memHeaders_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::CodeEditor,
        value: String,
    ) {
        let mudou = self.alterar(|r| {
            let novos = pares::ler(&value, ':', &r.headers);
            troca(&mut r.headers, novos)
        });
        if mudou {
            self.agendar_gravacao(ui);
        }
    }
    // #endregion

    // #region Auth
    // Troca o tipo de auth e os campos que ele pede
    pub fn cmbAuth_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        let tipo = usize::try_from(self.cmbAuth.item_index(ui))
            .ok()
            .and_then(|i| AUTH.get(i))
            .copied()
            .unwrap_or("inherit");
        if self.alterar(|r| troca(&mut r.auth.tipo, tipo.to_string())) {
            self.agendar_gravacao(ui);
        }
        if let Some(r) = self.requisicao_atual().cloned() {
            self.mostrar_auth(ui, &r);
        }
    }

    // Header ou query da API key
    pub fn cmbApiKeyOnde_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        let onde = if self.cmbApiKeyOnde.item_index(ui) == 1 {
            "query"
        } else {
            "header"
        };
        if self.alterar(|r| troca(&mut r.auth.api_key_in, Some(onde.to_string()))) {
            self.agendar_gravacao(ui);
        }
    }

    // O primeiro campo da auth (token, usuário, nome da chave)
    pub fn edtAuth1_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, value: String) {
        let mudou = self.alterar(|r| {
            let valor = Some(value.clone());
            match r.auth.tipo.as_str() {
                "bearer" => troca(&mut r.auth.token, valor),
                "basic" => troca(&mut r.auth.username, valor),
                "apikey" => troca(&mut r.auth.api_key_key, valor),
                "oauth2" => {
                    let config = r.auth.oauth2_config.get_or_insert_with(OAuth2::default);
                    troca(&mut config.access_token, value.clone())
                }
                _ => false,
            }
        });
        if mudou {
            self.agendar_gravacao(ui);
        }
    }

    // O segundo campo da auth (senha, valor da chave)
    pub fn edtAuth2_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, value: String) {
        let mudou = self.alterar(|r| {
            let valor = Some(value.clone());
            match r.auth.tipo.as_str() {
                "basic" => troca(&mut r.auth.password, valor),
                "apikey" => troca(&mut r.auth.api_key_value, valor),
                _ => false,
            }
        });
        if mudou {
            self.agendar_gravacao(ui);
        }
    }

    // Os campos e rótulos de cada tipo de auth, e o que a pasta passa quando é herdada
    fn mostrar_auth(&self, ui: &mut Ui, r: &Requisicao) {
        let a = &r.auth;
        let texto = |o: &Option<String>| o.clone().unwrap_or_default();
        let (um, dois, valor1, valor2) = match a.tipo.as_str() {
            "bearer" => (Some("Token"), None, texto(&a.token), String::new()),
            "basic" => (
                Some("Usuário"),
                Some("Senha"),
                texto(&a.username),
                texto(&a.password),
            ),
            "apikey" => (
                Some("Nome da chave"),
                Some("Valor"),
                texto(&a.api_key_key),
                texto(&a.api_key_value),
            ),
            "oauth2" => (
                Some("Access token"),
                None,
                a.oauth2_config
                    .as_ref()
                    .map(|c| c.access_token.clone())
                    .unwrap_or_default(),
                String::new(),
            ),
            _ => (None, None, String::new(), String::new()),
        };
        self.pnlAuth1.set_visible(ui, um.is_some());
        self.pnlAuth2.set_visible(ui, dois.is_some());
        self.lblAuth1.set_text(ui, um.unwrap_or(""));
        self.lblAuth2.set_text(ui, dois.unwrap_or(""));
        self.edtAuth1.set_text(ui, valor1);
        self.edtAuth2.set_text(ui, valor2);
        self.cmbApiKeyOnde.set_visible(ui, a.tipo == "apikey");
        self.cmbApiKeyOnde.set_item_index(
            ui,
            if a.api_key_in.as_deref() == Some("query") {
                1
            } else {
                0
            },
        );
        let dica = match a.tipo.as_str() {
            "inherit" => {
                let id = self.data.atual.clone().unwrap_or_default();
                let herdada = montagem::auth_herdada(&self.data.banco, &id);
                match herdada.tipo.as_str() {
                    "none" => {
                        "Herdando da pasta: nenhuma pasta acima define autenticação.".to_string()
                    }
                    tipo => format!("Herdando da pasta: {}.", nome_auth(tipo)),
                }
            }
            "none" => "Sem autenticação.".to_string(),
            _ => "Use {{variavel}} para não deixar o segredo na requisição.".to_string(),
        };
        self.lblAuthHerdada.set_text(ui, dica);
    }
    // #endregion

    // #region Corpo
    // Troca o tipo do corpo e o editor dele
    pub fn cmbCorpo_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        let tipo = usize::try_from(self.cmbCorpo.item_index(ui))
            .ok()
            .and_then(|i| CORPOS.get(i))
            .copied()
            .unwrap_or("json");
        if self.alterar(|r| troca(&mut r.body_type, tipo.to_string())) {
            self.agendar_gravacao(ui);
        }
        if let Some(r) = self.requisicao_atual().cloned() {
            self.mostrar_corpo(ui, &r);
        }
    }

    // O texto do corpo vai para o campo do tipo atual
    pub fn memCorpo_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::CodeEditor,
        value: String,
    ) {
        let mudou = self.alterar(|r| match r.body_type.as_str() {
            "json" => troca(&mut r.body, value.clone()),
            "urlencoded" | "form-data" => {
                let campos = pares::ler_form(&value, &r.form_data);
                troca(&mut r.form_data, campos)
            }
            _ => false,
        });
        if mudou {
            self.agendar_gravacao(ui);
        }
    }

    // Escolhe o arquivo do corpo binário
    pub fn btnArquivo_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.dlgArquivo.execute(ui);
    }

    // Guarda o arquivo escolhido
    pub fn dlgArquivo_select(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::OpenDialog,
        value: Vec<String>,
    ) {
        let Some(caminho) = value.into_iter().next() else {
            return;
        };
        let nome = caminho.rsplit('/').next().unwrap_or(&caminho).to_string();
        self.edtArquivo.set_text(ui, caminho.clone());
        if self.alterar(|r| {
            troca(
                &mut r.binary_file,
                Some(ArquivoEscolhido {
                    name: nome.clone(),
                    path: caminho.clone(),
                }),
            )
        }) {
            self.agendar_gravacao(ui);
        }
    }

    // O editor do corpo de cada tipo (JSON, formulário em linhas, arquivo, nada)
    fn mostrar_corpo(&self, ui: &mut Ui, r: &Requisicao) {
        let binario = r.body_type == "binary";
        self.edtArquivo.set_visible(ui, binario);
        self.btnArquivo.set_visible(ui, binario);
        self.edtArquivo.set_text(
            ui,
            r.binary_file
                .as_ref()
                .map(|a| a.path.clone())
                .unwrap_or_default(),
        );
        let (texto, sintaxe, dica, editavel) = match r.body_type.as_str() {
            "json" => (
                r.body.clone(),
                "json",
                "Corpo JSON (aceita {{variaveis}})",
                true,
            ),
            "urlencoded" => (
                pares::escrever_form(&r.form_data),
                "",
                "Uma linha por campo: chave = valor. # desliga a linha.",
                true,
            ),
            "form-data" => (
                pares::escrever_form(&r.form_data),
                "",
                "Uma linha por campo: chave = valor, ou arquivo = @/caminho/do/arquivo. # desliga a linha.",
                true,
            ),
            "binary" => (
                String::new(),
                "",
                "O corpo é o arquivo escolhido acima (até 50 MB).",
                false,
            ),
            _ => (String::new(), "", "Sem corpo.", false),
        };
        crate::compartilhado::realce::sintaxe_segura(ui, self.memCorpo.id(), sintaxe, &texto);
        let _ = ui.set_prop(self.memCorpo.id(), "placeholder", dica);
        let _ = ui.set_prop(self.memCorpo.id(), "read_only", !editavel);
        self.memCorpo.set_text(ui, texto);
    }
    // #endregion

    // #region Envio
    // Monta e envia a requisição aberta em segundo plano
    pub fn btnEnviar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let (Some(id), Some(r)) = (self.data.atual.clone(), self.requisicao_atual().cloned())
        else {
            return;
        };
        let pedido = match montagem::montar(&self.data.banco, &id, &r) {
            Ok(p) => p,
            Err(erro) => {
                self.aviso(ui, &format!("✖ {erro}"));
                return;
            }
        };
        if pedido.sem_valor.is_empty() {
            self.aviso(ui, "");
        } else {
            self.aviso(
                ui,
                &format!(
                    "⚠ Sem valor: {}. Elas vão como texto; defina-as no ambiente, na pasta ou nas globais.",
                    pedido.sem_valor.iter().map(|n| format!("{{{{{n}}}}}")).collect::<Vec<_>>().join(", ")
                ),
            );
        }
        self.data.geracao += 1;
        let geracao = self.data.geracao;
        self.enviando(ui, true);
        self.lblStatus.set_text(
            ui,
            format!(
                "Enviando {} {}…",
                pedido.metodo,
                crate::compartilhado::texto::valor(&pedido.url)
            ),
        );
        let dono = self.form.id();
        let (metodo, url) = (pedido.metodo.clone(), pedido.url.clone());
        ui.background(
            dono,
            move || envio::enviar(&pedido, envio::PRAZO_PADRAO),
            move |ui, resultado| {
                ui.with_form::<FrmHttp>(dono, move |form, ui| {
                    if form.data.geracao != geracao {
                        return;
                    }
                    form.enviando(ui, false);
                    let status = resultado.as_ref().map_or(0, |r| i64::from(r.status));
                    form.registrar_historico(&id, &metodo, &url, status);
                    match resultado {
                        Ok(resposta) => form.mostrar_resposta(ui, resposta),
                        Err(erro) => {
                            form.mostrar_sem_resposta(ui);
                            form.lblStatus.set_text(ui, format!("✖ {erro}"));
                        }
                    }
                    form.agendar_gravacao(ui);
                });
            },
        );
    }

    // Cancela a espera: a resposta, se chegar, é descartada
    pub fn btnCancelar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.data.geracao += 1;
        self.enviando(ui, false);
        self.lblStatus.set_text(ui, "Cancelado.");
    }

    // Troca Enviar por Cancelar enquanto espera
    fn enviando(&self, ui: &mut Ui, sim: bool) {
        self.btnEnviar.set_visible(ui, !sim);
        self.btnCancelar.set_visible(ui, sim);
    }

    // Guarda o envio no histórico do workspace
    fn registrar_historico(&mut self, id: &str, metodo: &str, url: &str, status: i64) {
        let nome = modelo::achar(&self.data.banco.collection, id)
            .map(|n| n.name.clone())
            .unwrap_or_default();
        let workspace = modelo::caminho(&self.data.banco.collection, id)
            .first()
            .map(|w| w.id.clone());
        let Some(w) =
            workspace.and_then(|w| modelo::achar_mut(&mut self.data.banco.collection, &w))
        else {
            return;
        };
        let Some(config) = w.workspace_config.as_mut() else {
            return;
        };
        config.history.insert(
            0,
            Historico {
                id: modelo::novo_id(),
                request_id: id.to_string(),
                request_name: nome,
                method: metodo.to_string(),
                url: url.to_string(),
                timestamp: crate::compartilhado::datas::agora_iso(),
                status,
            },
        );
        config.history.truncate(HISTORICO_MAXIMO);
    }
    // #endregion

    // #region Resposta
    // Mostra status, corpo (ou imagem) e headers
    fn mostrar_resposta(&mut self, ui: &mut Ui, resposta: Resposta) {
        self.lblStatus.set_text(ui, exibicao::status(&resposta));
        estados::mostrar(
            ui,
            self.estResposta.id(),
            self.tabResposta.id(),
            Estado::Pronto,
        );
        let imagem = resposta.tipo == "image";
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
        self.data.resposta = Some(resposta);
    }

    // Volta ao estado "sem resposta"
    fn mostrar_sem_resposta(&mut self, ui: &mut Ui) {
        self.data.resposta = None;
        estados::mostrar(
            ui,
            self.estResposta.id(),
            self.tabResposta.id(),
            Estado::Vazio {
                titulo: "Sem resposta ainda",
                texto: "Clique em Enviar (ou Enter na URL) para ver o status, o tempo, o corpo e os headers.",
                icone: "material:send",
            },
        );
        self.lblStatus.set_text(ui, "Resposta");
        self.memResposta.set_text(ui, "");
        self.memHeadersResposta.set_text(ui, "");
        self.btnCopiarResposta.set_enabled(ui, false);
        self.btnSalvarResposta.set_enabled(ui, false);
    }

    // Copia o corpo da resposta (o texto inteiro, mesmo o que não coube na tela)
    pub fn btnCopiarResposta_click(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Button,
    ) -> Result<(), String> {
        let Some(r) = self.data.resposta.as_ref() else {
            return Ok(());
        };
        let texto = if r.tipo == "json" {
            serde_json::from_slice::<serde_json::Value>(&r.corpo)
                .ok()
                .and_then(|v| serde_json::to_string_pretty(&v).ok())
                .unwrap_or_else(|| String::from_utf8_lossy(&r.corpo).into_owned())
        } else {
            String::from_utf8_lossy(&r.corpo).into_owned()
        };
        self.clpArea.copy_text(ui, &texto)?;
        crate::compartilhado::avisos::copiado(ui, &texto);
        Ok(())
    }

    // Abre o diálogo para salvar a resposta, com a extensão do tipo
    pub fn btnSalvarResposta_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(r) = self.data.resposta.as_ref() else {
            return;
        };
        let nome = self.edtNome.text(ui);
        let base: String = nome
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '_' })
            .collect();
        let base = if base.trim_matches('_').is_empty() {
            "resposta".to_string()
        } else {
            base
        };
        let _ = ui.set_prop(
            self.dlgSalvarResposta.id(),
            "file_name",
            format!("{base}.{}", exibicao::extensao(r)),
        );
        self.dlgSalvarResposta.execute(ui);
    }

    // Grava o corpo da resposta, como veio (bytes)
    pub fn dlgSalvarResposta_select(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::SaveDialog,
        value: Vec<String>,
    ) {
        let (Some(destino), Some(r)) = (value.first(), self.data.resposta.as_ref()) else {
            return;
        };
        match std::fs::write(destino, &r.corpo) {
            Ok(()) => crate::compartilhado::avisos::sucesso(ui, "Resposta salva", destino),
            Err(e) => crate::compartilhado::avisos::erro(
                ui,
                "Não salvou a resposta",
                &crate::compartilhado::rede::erro_pt(&e.to_string()),
            ),
        }
    }
    // #endregion

    // #region Gravação
    // Grava daqui a pouco (várias teclas viram uma gravação)
    fn agendar_gravacao(&self, ui: &mut Ui) {
        self.tmrGravar.set_enabled(ui, false);
        self.tmrGravar.set_enabled(ui, true);
    }

    // A pausa acabou: grava
    pub fn tmrGravar_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        self.gravar_agora(ui);
    }

    // Grava a coleção agora (sem arquivo válido, não grava por cima)
    fn gravar_agora(&mut self, ui: &mut Ui) {
        self.tmrGravar.set_enabled(ui, false);
        if self.data.arquivo.as_os_str().is_empty() {
            return;
        }
        if let Err(erro) = armazenamento::gravar(&self.data.arquivo, &self.data.banco) {
            self.aviso(ui, &format!("✖ {erro}"));
        }
    }
    // #endregion

    // #region Auxiliares
    // O nó aberto, para alterar
    fn no_atual_mut(&mut self) -> Option<&mut No> {
        let id = self.data.atual.clone()?;
        modelo::achar_mut(&mut self.data.banco.collection, &id)
    }

    // A requisição aberta
    fn requisicao_atual(&self) -> Option<&Requisicao> {
        let id = self.data.atual.as_deref()?;
        modelo::achar(&self.data.banco.collection, id)?
            .request
            .as_ref()
    }

    // Altera a requisição aberta; diz se algo mudou
    fn alterar(&mut self, mudar: impl FnOnce(&mut Requisicao) -> bool) -> bool {
        self.no_atual_mut()
            .and_then(|n| n.request.as_mut())
            .is_some_and(mudar)
    }

    // A linha de aviso em cima do editor (vazia some)
    fn aviso(&self, ui: &mut Ui, texto: &str) {
        self.lblAviso.set_text(ui, texto);
        self.lblAviso.set_visible(ui, !texto.is_empty());
    }

    // O estado do editor: vazio (sem requisição) ou pronto
    fn estado(&self, ui: &mut Ui, estado: Estado) {
        estados::mostrar(ui, self.estVazio.id(), self.pnlRequisicao.id(), estado);
    }
    // #endregion
}

// #region Auxiliares sem tela
// Troca o valor se for diferente; diz se trocou
fn troca<T: PartialEq>(campo: &mut T, novo: T) -> bool {
    if *campo == novo {
        return false;
    }
    *campo = novo;
    true
}

// A primeira requisição da coleção (em profundidade)
fn primeira_requisicao(nos: &[No]) -> Option<String> {
    nos.iter().find_map(|n| {
        if n.tipo == "request" {
            Some(n.id.clone())
        } else {
            n.children.as_deref().and_then(primeira_requisicao)
        }
    })
}

// Quantas requisições há dentro do nó
fn contar_requisicoes(no: &No) -> usize {
    usize::from(no.tipo == "request")
        + no.children
            .iter()
            .flatten()
            .map(contar_requisicoes)
            .sum::<usize>()
}

// O nome do tipo de auth para mostrar
fn nome_auth(tipo: &str) -> &'static str {
    match tipo {
        "bearer" => "Bearer token",
        "basic" => "Basic",
        "apikey" => "API Key",
        "oauth2" => "OAuth 2",
        _ => "nenhuma",
    }
}
// #endregion
