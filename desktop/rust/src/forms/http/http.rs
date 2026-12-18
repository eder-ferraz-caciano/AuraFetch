//! A tela HTTP: a coleção em árvore (workspace › pasta › requisição), o editor da
//! requisição (URL, Params, Headers, Auth, Body), o da pasta (auth, headers e variáveis que
//! ela passa) e o do workspace (ambientes, globais, histórico), o envio em segundo plano, a
//! resposta e o console. Tudo o que se edita vai para a coleção e é gravado com uma pausa.

use std::collections::VecDeque;
use std::path::PathBuf;

use aylis::prelude::handles::Handle;
#[allow(unused_imports)]
use aylis::prelude::*;

use crate::compartilhado::estados::{self, Estado};
use crate::generated::FrmHttp;
use crate::modulos::http::envio::{self, Resposta};
use crate::modulos::http::exibicao::{self, Caminhos};
use crate::modulos::http::modelo::{
    self, Ambiente, ArquivoEscolhido, Auth, Banco, ConfigPasta, Historico, No, OAuth2, Requisicao,
};
use crate::modulos::http::{armazenamento, intercambio, montagem, pares, script, websocket};

// #region Estado
/// O estado da tela: a coleção carregada, o nó aberto, o envio em andamento e o console.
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
    /// A requisição sendo enviada agora (o botão dela vira Cancelar).
    em_voo: Option<String>,
    /// As últimas respostas (ou erros) por requisição, para voltar a elas ao reabrir o item.
    ultimas: Vec<(String, Result<Resposta, String>)>,
    /// A última resposta (para copiar e salvar).
    resposta: Option<Resposta>,
    /// O id do ambiente aberto no editor de ambientes.
    ambiente_editado: Option<String>,
    /// Os ids dos ambientes no combo de cima, na ordem (o primeiro item é "Sem ambiente").
    ambientes_ids: Vec<String>,
    /// O que a barra de confirmação vai fazer se o usuário confirmar.
    confirmar: Option<Acao>,
    /// Os ids das requisições na lista do histórico, na ordem.
    historico_ids: Vec<String>,
    /// As linhas do console (as últimas 500).
    console: VecDeque<String>,
    /// A conexão WebSocket aberta e o id da requisição dela.
    ws: Option<websocket::Conexao>,
    ws_req: Option<String>,
    /// A conexão que está fechando (para ler o último evento).
    ws_fechando: Option<websocket::Conexao>,
}

/// O que espera confirmação na barra do topo.
enum Acao {
    ExcluirNo(String),
    ExcluirAmbiente(String),
    LimparHistorico,
    SobrescreverExportacao(String),
}

/// Os controles de uma auth (a da requisição e a da pasta usam os mesmos passos).
#[derive(Clone, Copy)]
struct ControlesAuth {
    tipo: crate::generated::ComboBox,
    onde: crate::generated::ComboBox,
    painel1: crate::generated::Panel,
    painel2: crate::generated::Panel,
    rotulo1: crate::generated::Label,
    rotulo2: crate::generated::Label,
    campo1: crate::generated::Edit,
    campo2: crate::generated::Edit,
    dica: crate::generated::Label,
}

/// Os tipos de auth na ordem do combo.
const AUTH: [&str; 6] = ["inherit", "none", "bearer", "basic", "apikey", "oauth2"];
/// Os tipos de corpo na ordem do combo.
const CORPOS: [&str; 8] = [
    "none",
    "json",
    "urlencoded",
    "form-data",
    "binary",
    "graphql",
    "text",
    "xml",
];
/// Os métodos na ordem do combo.
const METODOS: [&str; 8] = [
    "GET", "POST", "PUT", "PATCH", "DELETE", "WS", "HEAD", "OPTIONS",
];
/// Mensagens de WebSocket guardadas por requisição.
const WS_MAXIMO: usize = 200;
/// Quantas linhas o histórico do workspace guarda.
const HISTORICO_MAXIMO: usize = 100;
/// Linhas guardadas no console.
const CONSOLE_MAXIMO: usize = 500;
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
                self.log(ui, &format!("✖ {erro}"));
            }
        }
        self.redesenhar_arvore(ui);
        let primeira = primeira_requisicao(&self.data.banco.collection);
        self.abrir(ui, primeira);
    }

    // Colunas proporcionais à largura (a coleção encolhe até 170 px para a URL ter ≥ 250 px
    // em 760×640) e editor da requisição proporcional à altura
    pub fn frmHttp_resize(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        let Some(r) = ui.absolute_rect(self.form.id()) else {
            return;
        };
        let (largura, altura) = (f64::from(r.width), f64::from(r.height));
        if largura > 0.0 {
            self.pnlColecao
                .set_width(ui, (largura * 0.27).clamp(170.0, 340.0).round());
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
                (altura, 0.36, 190.0)
            };
            self.tabRequisicao
                .set_height(ui, (resto * fator).clamp(minimo, 320.0).round());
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
        let copia = modelo::duplicar(original);
        let novo = copia.id.clone();
        if original.tipo == "workspace" {
            self.data.banco.collection.push(copia);
        } else if let Some(pai) = self.pai_de(&id) {
            let _ = modelo::inserir(&mut self.data.banco.collection, &pai, copia);
        }
        self.depois_de_mudar(ui, Some(novo));
    }

    // Exclui o nó aberto, depois de confirmar
    pub fn btnExcluir_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.pedir_exclusao(ui);
    }

    // Põe um nó novo na pasta ou workspace do nó aberto (sem workspace, cria um)
    fn incluir(&mut self, ui: &mut Ui, no: No) {
        if self.data.banco.collection.is_empty() {
            self.data
                .banco
                .collection
                .push(modelo::novo_workspace("Meu workspace"));
        }
        let aberto = self
            .data
            .atual
            .as_deref()
            .and_then(|id| modelo::achar(&self.data.banco.collection, id))
            .cloned();
        let destino = match aberto {
            Some(n) if n.tipo != "request" => n.id,
            Some(n) => self
                .pai_de(&n.id)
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
    // Mostra o nó no editor do tipo dele (requisição, pasta, workspace) ou o estado vazio
    fn abrir(&mut self, ui: &mut Ui, id: Option<String>) {
        if self.data.ws.is_some() && self.data.ws_req != id {
            if let Some(c) = self.data.ws.take() {
                let _ = c.comandos.send(websocket::Comando::Fechar);
                self.data.ws_fechando = Some(c);
            }
        }
        // Trocar de item não cancela o envio: a resposta fica guardada para a requisição dela
        self.data.atual = id.clone();
        self.fechar_confirmacao(ui);
        self.edtQaCaminho.set_visible(ui, modo_qa());
        self.mostrar_sem_resposta(ui);
        self.restaurar_resposta(ui);
        let no = id
            .as_deref()
            .and_then(|i| modelo::achar(&self.data.banco.collection, i))
            .cloned();
        self.redesenhar_arvore(ui);
        self.mostrar_ambientes_do_workspace(ui);
        let Some(no) = no else {
            self.painel(ui, "");
            return;
        };
        self.edtNome.set_text(ui, no.name.clone());
        self.painel(ui, &no.tipo);
        match no.tipo.as_str() {
            "folder" => self.abrir_pasta(ui, &no),
            "workspace" => self.abrir_workspace(ui, &no),
            _ => {
                if let Some(r) = no.request.as_ref() {
                    self.abrir_requisicao(ui, r);
                }
            }
        }
    }

    // Preenche o editor da requisição
    fn abrir_requisicao(&mut self, ui: &mut Ui, r: &Requisicao) {
        // Método fora da lista (arquivo editado à mão): avisa, o envio recusa com mensagem
        if !METODOS.contains(&r.method.to_uppercase().as_str()) {
            self.aviso(
                ui,
                &format!(
                    "⚠ Método {} não suportado: escolha um no combo.",
                    crate::compartilhado::texto::valor(&r.method)
                ),
            );
        }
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
        self.mostrar_auth(ui, r);
        let corpo = CORPOS.iter().position(|c| *c == r.body_type).unwrap_or(1);
        self.cmbCorpo.set_item_index(ui, corpo as i64);
        self.mostrar_corpo(ui, r);
        self.aviso(ui, "");
        self.modo_ws(ui, r.method == "WS");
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
        if self.alterar(|r| troca(&mut r.method, value.clone())) {
            self.redesenhar_arvore(ui);
            self.agendar_gravacao(ui);
        }
        let ws = self.requisicao_atual().is_some_and(|r| r.method == "WS");
        if !ws {
            self.mostrar_sem_resposta(ui);
        }
        self.modo_ws(ui, ws);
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
        // Enter não cancela: só envia quando não há envio em andamento
        if self.data.em_voo.is_none() {
            crate::compartilhado::teclas::enter_clica(ui, &value, self.btnEnviar.id());
        }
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

    // #region Auth da requisição
    // Troca o tipo de auth e os campos que ele pede
    pub fn cmbAuth_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        let tipo = tipo_auth(self.cmbAuth.item_index(ui));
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
        if self.alterar(|r| campo_auth(&mut r.auth, 1, &value)) {
            self.agendar_gravacao(ui);
        }
    }

    // O segundo campo da auth (senha, valor da chave)
    pub fn edtAuth2_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, value: String) {
        if self.alterar(|r| campo_auth(&mut r.auth, 2, &value)) {
            self.agendar_gravacao(ui);
        }
    }

    // Os campos da auth da requisição, com o que a pasta passa quando é herdada
    fn mostrar_auth(&self, ui: &mut Ui, r: &Requisicao) {
        let dica = match r.auth.tipo.as_str() {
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
        mostrar_auth_em(ui, self.controles_requisicao(), &r.auth, &dica);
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
        let indice = usize::try_from(self.cmbCorpo.item_index(ui)).unwrap_or(1);
        let tipo = CORPOS.get(indice).copied().unwrap_or("json");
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
            "json" | "text" | "xml" => troca(&mut r.body, value.clone()),
            "graphql" => troca(&mut r.graphql_query, Some(value.clone())),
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
        let arquivo = Some(ArquivoEscolhido {
            name: nome,
            path: caminho,
        });
        if self.alterar(|r| troca(&mut r.binary_file, arquivo)) {
            self.agendar_gravacao(ui);
        }
    }

    // O editor do corpo de cada tipo (JSON, formulário em linhas, arquivo, nada)
    fn mostrar_corpo(&self, ui: &mut Ui, r: &Requisicao) {
        let binario = r.body_type == "binary";
        let graphql = r.body_type == "graphql";
        self.pnlGraphqlVars.set_visible(ui, graphql);
        if graphql {
            self.memGraphqlVariaveis
                .set_text(ui, r.graphql_variables.clone().unwrap_or_default());
        }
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
            "text" => (
                r.body.clone(),
                "",
                "Corpo em texto puro (text/plain; aceita {{variaveis}})",
                true,
            ),
            "xml" => (
                r.body.clone(),
                "xml",
                "Corpo XML (application/xml; aceita {{variaveis}})",
                true,
            ),
            "graphql" => (
                r.graphql_query.clone().unwrap_or_default(),
                "graphql",
                "query { usuario(id: $id) { nome } } (vai como JSON {query, variables})",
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

    // #region Pasta
    // Preenche o editor da pasta: auth, headers e variáveis que ela passa
    fn abrir_pasta(&mut self, ui: &mut Ui, no: &No) {
        let config = no.folder_config.clone().unwrap_or_default();
        let auth = AUTH
            .iter()
            .position(|a| *a == config.auth.tipo)
            .unwrap_or(1);
        self.cmbAuthPasta.set_item_index(ui, auth as i64);
        self.mostrar_auth_pasta(ui, &config.auth);
        self.memHeadersPasta.set_text(
            ui,
            pares::escrever(config.headers.as_deref().unwrap_or_default(), ": "),
        );
        self.memScript
            .set_text(ui, config.setup_script.clone().unwrap_or_default());
        self.memSaidaScript.set_text(ui, "");
        self.memVariaveisPasta.set_text(
            ui,
            pares::escrever_variaveis(config.variables.as_deref().unwrap_or_default()),
        );
    }

    // Troca o tipo de auth da pasta
    pub fn cmbAuthPasta_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        let tipo = tipo_auth(self.cmbAuthPasta.item_index(ui));
        if self.alterar_pasta(|c| troca(&mut c.auth.tipo, tipo.to_string())) {
            self.agendar_gravacao(ui);
        }
        if let Some(auth) = self.pasta_atual().map(|c| c.auth.clone()) {
            self.mostrar_auth_pasta(ui, &auth);
        }
    }

    // Header ou query da API key da pasta
    pub fn cmbApiKeyOndePasta_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        let onde = if self.cmbApiKeyOndePasta.item_index(ui) == 1 {
            "query"
        } else {
            "header"
        };
        if self.alterar_pasta(|c| troca(&mut c.auth.api_key_in, Some(onde.to_string()))) {
            self.agendar_gravacao(ui);
        }
    }

    // O primeiro campo da auth da pasta
    pub fn edtAuthPasta1_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Edit,
        value: String,
    ) {
        if self.alterar_pasta(|c| campo_auth(&mut c.auth, 1, &value)) {
            self.agendar_gravacao(ui);
        }
    }

    // O segundo campo da auth da pasta
    pub fn edtAuthPasta2_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Edit,
        value: String,
    ) {
        if self.alterar_pasta(|c| campo_auth(&mut c.auth, 2, &value)) {
            self.agendar_gravacao(ui);
        }
    }

    // Headers que a pasta passa
    pub fn memHeadersPasta_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::CodeEditor,
        value: String,
    ) {
        let mudou = self.alterar_pasta(|c| {
            let novos = pares::ler(&value, ':', c.headers.as_deref().unwrap_or_default());
            troca(&mut c.headers, Some(novos))
        });
        if mudou {
            self.agendar_gravacao(ui);
        }
    }

    // Variáveis da pasta
    pub fn memVariaveisPasta_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::CodeEditor,
        value: String,
    ) {
        let mudou = self.alterar_pasta(|c| {
            let novas = pares::ler_variaveis(&value, c.variables.as_deref().unwrap_or_default());
            troca(&mut c.variables, Some(novas))
        });
        if mudou {
            self.agendar_gravacao(ui);
        }
    }

    // Os campos da auth da pasta (herdar = o que a pasta de cima passa)
    fn mostrar_auth_pasta(&self, ui: &mut Ui, auth: &Auth) {
        let dica = match auth.tipo.as_str() {
            "inherit" | "none" => "As requisições desta pasta usam a auth da pasta de cima (se houver).".to_string(),
            _ => "As requisições com Auth \"Herdar da pasta\" usam esta. Use {{variavel}} para o segredo.".to_string(),
        };
        mostrar_auth_em(ui, self.controles_pasta(), auth, &dica);
    }
    // #endregion

    // #region Workspace e ambientes
    // Preenche o editor do workspace: ambientes, globais e histórico
    fn abrir_workspace(&mut self, ui: &mut Ui, no: &No) {
        let config = no.workspace_config.clone().unwrap_or_default();
        let ativo = config.active_environment_id.clone();
        let editar = ativo.or_else(|| config.environments.first().map(|a| a.id.clone()));
        self.mostrar_ambiente_editado(ui, editar);
        self.memGlobais
            .set_text(ui, pares::escrever_variaveis(&self.data.banco.globals));
        self.mostrar_historico(ui);
    }

    // O combo de cima: os ambientes do workspace do nó aberto e o ativo
    fn mostrar_ambientes_do_workspace(&mut self, ui: &mut Ui) {
        let config = self
            .workspace_atual()
            .and_then(|w| w.workspace_config.clone())
            .unwrap_or_default();
        let mut nomes = vec!["Sem ambiente".to_string()];
        nomes.extend(config.environments.iter().map(|a| nome_ambiente(a)));
        self.data.ambientes_ids = config.environments.iter().map(|a| a.id.clone()).collect();
        let indice = config
            .active_environment_id
            .as_deref()
            .and_then(|id| self.data.ambientes_ids.iter().position(|a| a == id))
            .map_or(0, |i| i + 1);
        self.cmbAmbiente.set_items(ui, &nomes);
        self.cmbAmbiente.set_item_index(ui, indice as i64);
        self.cmbAmbiente
            .set_enabled(ui, self.workspace_atual().is_some());
    }

    // Trocou o ambiente ativo
    pub fn cmbAmbiente_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        let indice = self.cmbAmbiente.item_index(ui);
        let novo = usize::try_from(indice - 1)
            .ok()
            .and_then(|i| self.data.ambientes_ids.get(i))
            .cloned();
        let Some(config) = self
            .workspace_atual_mut()
            .and_then(|w| w.workspace_config.as_mut())
        else {
            return;
        };
        if troca(&mut config.active_environment_id, novo.clone()) {
            let nome = config
                .environments
                .iter()
                .find(|a| Some(&a.id) == novo.as_ref())
                .map_or("nenhum".to_string(), nome_ambiente);
            self.log(ui, &format!("Ambiente ativo: {nome}"));
            self.agendar_gravacao(ui);
            if let Some(r) = self.requisicao_atual().cloned() {
                self.mostrar_auth(ui, &r);
            }
        }
    }

    // Escolheu outro ambiente para editar
    pub fn cmbAmbienteEditar_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        let indice = usize::try_from(self.cmbAmbienteEditar.item_index(ui)).ok();
        let id = indice.and_then(|i| self.ambientes().get(i).map(|a| a.id.clone()));
        if id != self.data.ambiente_editado {
            self.mostrar_ambiente_editado(ui, id);
        }
    }

    // Renomeou o ambiente editado
    pub fn edtNomeAmbiente_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Edit,
        value: String,
    ) {
        if self.alterar_ambiente(|a| troca(&mut a.name, value.clone())) {
            let nomes: Vec<String> = self.ambientes().iter().map(nome_ambiente).collect();
            let indice = self.cmbAmbienteEditar.item_index(ui);
            self.cmbAmbienteEditar.set_items(ui, &nomes);
            self.cmbAmbienteEditar.set_item_index(ui, indice);
            self.mostrar_ambientes_do_workspace(ui);
            self.agendar_gravacao(ui);
        }
    }

    // Variáveis do ambiente editado
    pub fn memVariaveisAmbiente_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::CodeEditor,
        value: String,
    ) {
        let mudou = self.alterar_ambiente(|a| {
            let novas = pares::ler_variaveis(&value, &a.variables);
            troca(&mut a.variables, novas)
        });
        if mudou {
            self.agendar_gravacao(ui);
        }
    }

    // Cria um ambiente (o primeiro vira o ativo)
    pub fn btnNovoAmbiente_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let numero = self.ambientes().len() + 1;
        let novo = Ambiente {
            id: modelo::novo_id(),
            name: format!("Ambiente {numero}"),
            variables: Vec::new(),
        };
        let id = novo.id.clone();
        let Some(config) = self.workspace_atual_mut().and_then(|w| {
            w.workspace_config
                .get_or_insert_with(Default::default)
                .into()
        }) else {
            return;
        };
        config.environments.push(novo);
        if config.active_environment_id.is_none() {
            config.active_environment_id = Some(id.clone());
        }
        self.gravar_agora(ui);
        self.mostrar_ambiente_editado(ui, Some(id));
        self.mostrar_ambientes_do_workspace(ui);
    }

    // Exclui o ambiente editado, depois de confirmar
    pub fn btnExcluirAmbiente_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(id) = self.data.ambiente_editado.clone() else {
            return;
        };
        let nome = self
            .ambientes()
            .iter()
            .find(|a| a.id == id)
            .map(nome_ambiente)
            .unwrap_or_default();
        let pergunta = format!("Excluir o ambiente \"{nome}\" e as variáveis dele?");
        self.confirmar(ui, Acao::ExcluirAmbiente(id), &pergunta, "Excluir");
    }

    // Variáveis globais (de todos os workspaces)
    pub fn memGlobais_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::CodeEditor,
        value: String,
    ) {
        let novas = pares::ler_variaveis(&value, &self.data.banco.globals);
        if troca(&mut self.data.banco.globals, novas) {
            self.agendar_gravacao(ui);
        }
    }

    // Mostra um ambiente no editor (nome e variáveis)
    fn mostrar_ambiente_editado(&mut self, ui: &mut Ui, id: Option<String>) {
        let ambientes = self.ambientes();
        let nomes: Vec<String> = ambientes.iter().map(nome_ambiente).collect();
        let indice = id
            .as_deref()
            .and_then(|i| ambientes.iter().position(|a| a.id == i));
        let ambiente = indice.and_then(|i| ambientes.get(i)).cloned();
        self.data.ambiente_editado = ambiente.as_ref().map(|a| a.id.clone());
        self.cmbAmbienteEditar.set_items(ui, &nomes);
        self.cmbAmbienteEditar
            .set_item_index(ui, indice.map_or(-1, |i| i as i64));
        let tem = ambiente.is_some();
        self.edtNomeAmbiente.set_enabled(ui, tem);
        self.btnExcluirAmbiente.set_enabled(ui, tem);
        let _ = ui.set_prop(self.memVariaveisAmbiente.id(), "read_only", !tem);
        self.edtNomeAmbiente.set_text(
            ui,
            ambiente
                .as_ref()
                .map(|a| a.name.clone())
                .unwrap_or_default(),
        );
        self.memVariaveisAmbiente.set_text(
            ui,
            ambiente
                .map(|a| pares::escrever_variaveis(&a.variables))
                .unwrap_or_default(),
        );
    }

    // Os ambientes do workspace do nó aberto
    fn ambientes(&self) -> Vec<Ambiente> {
        self.workspace_atual()
            .and_then(|w| w.workspace_config.as_ref())
            .map(|c| c.environments.clone())
            .unwrap_or_default()
    }

    // O ambiente ativo do workspace do nó aberto
    fn ambiente_do_atual(&self) -> Option<Ambiente> {
        self.workspace_atual().and_then(montagem::ambiente_ativo)
    }

    // Altera o ambiente editado; diz se mudou
    fn alterar_ambiente(&mut self, mudar: impl FnOnce(&mut Ambiente) -> bool) -> bool {
        let Some(id) = self.data.ambiente_editado.clone() else {
            return false;
        };
        self.workspace_atual_mut()
            .and_then(|w| w.workspace_config.as_mut())
            .and_then(|c| c.environments.iter_mut().find(|a| a.id == id))
            .is_some_and(mudar)
    }
    // #endregion

    // #region Histórico e console
    // A lista do histórico do workspace do nó aberto
    fn mostrar_historico(&mut self, ui: &mut Ui) {
        let historico = self
            .workspace_atual()
            .and_then(|w| w.workspace_config.as_ref())
            .map(|c| c.history.clone())
            .unwrap_or_default();
        self.data.historico_ids = historico.iter().map(|h| h.request_id.clone()).collect();
        let linhas: Vec<String> = historico.iter().map(linha_historico).collect();
        self.lstHistorico.set_items(ui, &linhas);
        self.btnLimparHistorico.set_enabled(ui, !linhas.is_empty());
    }

    // Clicou num envio do histórico: abre a requisição (se ainda existe)
    pub fn lstHistorico_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ListBox,
        _value: String,
    ) {
        let indice = usize::try_from(self.lstHistorico.item_index(ui)).ok();
        let Some(id) = indice.and_then(|i| self.data.historico_ids.get(i)).cloned() else {
            return;
        };
        if modelo::achar(&self.data.banco.collection, &id).is_some() {
            self.abrir(ui, Some(id));
        } else {
            self.lblHistorico
                .set_text(ui, "Essa requisição foi excluída da coleção.");
        }
    }

    // Apaga o histórico do workspace
    pub fn btnLimparHistorico_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let n = self.data.historico_ids.len();
        let pergunta = format!(
            "Apagar {} do histórico deste workspace?",
            crate::compartilhado::texto::plural(n, "envio", "envios")
        );
        self.confirmar(ui, Acao::LimparHistorico, &pergunta, "Apagar");
    }

    // Esvazia o console
    pub fn btnLimparConsole_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.data.console.clear();
        self.memConsole.set_text(ui, "");
    }

    // Escreve uma linha no console (com a hora)
    fn log(&mut self, ui: &mut Ui, texto: &str) {
        let hora = chrono::Local::now().format("%H:%M:%S").to_string();
        for linha in texto.lines() {
            self.data.console.push_back(format!("{hora}  {linha}"));
        }
        while self.data.console.len() > CONSOLE_MAXIMO {
            self.data.console.pop_front();
        }
        let tudo: Vec<&str> = self.data.console.iter().map(String::as_str).collect();
        self.memConsole.set_text(ui, tudo.join("\n"));
    }
    // #endregion

    // #region Envio
    // Monta e envia a requisição aberta em segundo plano
    pub fn btnEnviar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let (Some(id), Some(r)) = (self.data.atual.clone(), self.requisicao_atual().cloned())
        else {
            return;
        };
        if self.data.em_voo.as_ref() == Some(&id) {
            return self.cancelar_envio(ui);
        }
        if let Some(outra) = self.data.em_voo.clone() {
            let nome = modelo::achar(&self.data.banco.collection, &outra)
                .map_or(String::new(), |n| n.name.clone());
            return self.aviso(
                ui,
                &format!(
                    "⚠ \"{nome}\" ainda está sendo enviada: espere a resposta ou cancele nela."
                ),
            );
        }
        if r.method == "WS" || self.data.ws.is_some() {
            return self.alternar_ws(ui, id, r);
        }
        let pedido = match montagem::montar(&self.data.banco, &id, &r) {
            Ok(p) => p,
            Err(erro) => return self.falha_antes_do_envio(ui, &erro),
        };
        if let Some(ambiente) = self.ambiente_do_atual() {
            self.log(ui, &format!("Ambiente: {}", nome_ambiente(&ambiente)));
        }
        if pedido.sem_valor.is_empty() {
            self.aviso(ui, "");
        } else {
            let nomes: Vec<String> = pedido
                .sem_valor
                .iter()
                .map(|n| format!("{{{{{n}}}}}"))
                .collect();
            let aviso = format!(
                "⚠ Sem valor: {}. Elas vão como texto; defina-as no ambiente, na pasta ou nas globais.",
                nomes.join(", ")
            );
            self.log(ui, &aviso);
            self.aviso(ui, &aviso);
        }
        self.log(
            ui,
            &format!(
                "▶ {} {}",
                pedido.metodo,
                crate::compartilhado::texto::valor(&pedido.url)
            ),
        );
        self.data.geracao += 1;
        let geracao = self.data.geracao;
        self.enviando(ui, Some(id.clone()));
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
                    form.enviando(ui, None);
                    let status = resultado.as_ref().map_or(0, |r| i64::from(r.status));
                    form.registrar_historico(&id, &metodo, &url, status);
                    match &resultado {
                        Ok(resposta) => form.log(ui, &format!("◀ {}", exibicao::status(resposta))),
                        Err(erro) => form.log(ui, &format!("✖ {erro}")),
                    }
                    form.guardar_resposta(&id, resultado);
                    if form.data.atual.as_deref() == Some(id.as_str()) {
                        form.restaurar_resposta(ui);
                    } else {
                        let nome = modelo::achar(&form.data.banco.collection, &id)
                            .map_or(String::new(), |n| n.name.clone());
                        crate::compartilhado::avisos::sucesso(
                            ui,
                            "Resposta recebida",
                            &format!("{nome}: abra a requisição para ver."),
                        );
                    }
                    form.mostrar_historico(ui);
                    form.agendar_gravacao(ui);
                });
            },
        );
    }

    // Cancela a espera: a tela volta na hora e a resposta, se chegar, é descartada (o ureq não
    // interrompe uma requisição em andamento; o socket fecha sozinho no prazo)
    fn cancelar_envio(&mut self, ui: &mut Ui) {
        self.data.geracao += 1;
        self.enviando(ui, None);
        self.lblStatus.set_text(ui, "Cancelado.");
        self.log(ui, "Envio cancelado; a resposta, se vier, será ignorada.");
    }

    // Enquanto espera, o Enviar vira Cancelar (um clique nunca dispara outra requisição)
    fn enviando(&mut self, ui: &mut Ui, requisicao: Option<String>) {
        self.data.em_voo = requisicao;
        let ws = self.requisicao_atual().is_some_and(|r| r.method == "WS");
        self.modo_ws(ui, ws);
    }

    /// Quantas respostas ficam guardadas por requisição (as mais recentes).
    const RESPOSTAS_GUARDADAS: usize = 10;

    // Guarda a resposta (ou o erro) da requisição, substituindo a anterior dela
    fn guardar_resposta(&mut self, id: &str, resultado: Result<Resposta, String>) {
        self.data.ultimas.retain(|(i, _)| i != id);
        self.data.ultimas.push((id.to_string(), resultado));
        let sobra = self
            .data
            .ultimas
            .len()
            .saturating_sub(Self::RESPOSTAS_GUARDADAS);
        self.data.ultimas.drain(..sobra);
    }

    // Mostra o que a requisição aberta já tem: envio em andamento, resposta ou erro guardado
    fn restaurar_resposta(&mut self, ui: &mut Ui) {
        let Some(atual) = self.data.atual.clone() else {
            return;
        };
        if self.data.em_voo.as_ref() == Some(&atual) {
            self.lblStatus.set_text(ui, "Enviando…");
            estados::mostrar(
                ui,
                self.estResposta.id(),
                self.memResposta.id(),
                Estado::Carregando("Esperando a resposta (Cancelar interrompe a espera)."),
            );
            return;
        }
        let guardada = self
            .data
            .ultimas
            .iter()
            .find(|(i, _)| *i == atual)
            .map(|(_, r)| r.clone());
        match guardada {
            Some(Ok(resposta)) => self.mostrar_resposta(ui, resposta),
            Some(Err(erro)) => {
                self.mostrar_sem_resposta(ui);
                estados::mostrar(
                    ui,
                    self.estResposta.id(),
                    self.memResposta.id(),
                    Estado::Erro(&erro),
                );
                self.lblStatus.set_text(ui, format!("✖ {erro}"));
            }
            None => {}
        }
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
        let config = w.workspace_config.get_or_insert_with(Default::default);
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
        self.data.resposta = Some(resposta);
    }

    // Volta ao estado "sem resposta"
    // Falhou antes de sair: o motivo fica na área da resposta (aba Corpo), no aviso, no status e
    // num toast; a resposta anterior some
    fn falha_antes_do_envio(&mut self, ui: &mut Ui, erro: &str) {
        self.log(ui, &format!("✖ {erro}"));
        self.mostrar_sem_resposta(ui);
        self.tabResposta.set_tab_index(ui, 0);
        estados::mostrar(
            ui,
            self.estResposta.id(),
            self.memResposta.id(),
            Estado::Erro(&format!("Não enviado: {erro}")),
        );
        self.lblStatus.set_text(ui, "✖ Não enviado");
        self.aviso(ui, &format!("✖ {erro}"));
        crate::compartilhado::avisos::erro(ui, "Não enviado", erro);
    }

    // Retorno de importar/exportar: fica à vista no painel da coleção (e vai para o Console)
    fn aviso_colecao(&mut self, ui: &mut Ui, texto: &str) {
        self.log(ui, texto);
        self.lblColecaoAviso.set_text(ui, texto);
        self.lblColecaoAviso.set_visible(ui, !texto.is_empty());
    }

    fn mostrar_sem_resposta(&mut self, ui: &mut Ui) {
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
    fn agendar_gravacao(&mut self, ui: &mut Ui) {
        self.tmrGravar.set_enabled(ui, false);
        self.tmrGravar.set_enabled(ui, true);
        self.atualizar_codigo(ui);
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
            self.log(ui, &format!("✖ {erro}"));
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

    // A configuração da pasta aberta
    fn pasta_atual(&self) -> Option<&ConfigPasta> {
        let id = self.data.atual.as_deref()?;
        modelo::achar(&self.data.banco.collection, id)?
            .folder_config
            .as_ref()
    }

    // O workspace do nó aberto
    fn workspace_atual(&self) -> Option<&No> {
        let id = self.data.atual.as_deref()?;
        modelo::caminho(&self.data.banco.collection, id)
            .first()
            .copied()
    }

    // O workspace do nó aberto, para alterar
    fn workspace_atual_mut(&mut self) -> Option<&mut No> {
        let id = self.workspace_atual()?.id.clone();
        modelo::achar_mut(&mut self.data.banco.collection, &id)
    }

    // Altera a requisição aberta; diz se algo mudou
    fn alterar(&mut self, mudar: impl FnOnce(&mut Requisicao) -> bool) -> bool {
        self.no_atual_mut()
            .and_then(|n| n.request.as_mut())
            .is_some_and(mudar)
    }

    // Altera a configuração da pasta aberta; diz se algo mudou
    fn alterar_pasta(&mut self, mudar: impl FnOnce(&mut ConfigPasta) -> bool) -> bool {
        self.no_atual_mut()
            .filter(|n| n.tipo == "folder")
            .map(|n| n.folder_config.get_or_insert_with(ConfigPasta::default))
            .is_some_and(mudar)
    }

    // A linha de aviso em cima do editor (vazia some)
    fn aviso(&self, ui: &mut Ui, texto: &str) {
        self.lblAviso.set_text(ui, texto);
        self.lblAviso.set_visible(ui, !texto.is_empty());
    }

    // Mostra o painel do tipo do nó (requisição, pasta, workspace) ou o estado vazio
    fn painel(&self, ui: &mut Ui, tipo: &str) {
        self.estVazio.set_visible(ui, tipo.is_empty());
        self.pnlNome.set_visible(ui, !tipo.is_empty());
        self.pnlRequisicao.set_visible(ui, tipo == "request");
        if tipo != "request" {
            self.pnlWs.set_visible(ui, false);
        }
        self.pnlPasta.set_visible(ui, tipo == "folder");
        self.pnlWorkspace.set_visible(ui, tipo == "workspace");
        let dica = match tipo {
            "folder" => "Nome da pasta",
            "workspace" => "Nome do workspace",
            _ => "Nome da requisição",
        };
        let _ = ui.set_prop(self.edtNome.id(), "placeholder", dica);
    }

    // Os controles da auth da requisição
    fn controles_requisicao(&self) -> ControlesAuth {
        ControlesAuth {
            tipo: self.cmbAuth,
            onde: self.cmbApiKeyOnde,
            painel1: self.pnlAuth1,
            painel2: self.pnlAuth2,
            rotulo1: self.lblAuth1,
            rotulo2: self.lblAuth2,
            campo1: self.edtAuth1,
            campo2: self.edtAuth2,
            dica: self.lblAuthHerdada,
        }
    }

    // Os controles da auth da pasta
    fn controles_pasta(&self) -> ControlesAuth {
        ControlesAuth {
            tipo: self.cmbAuthPasta,
            onde: self.cmbApiKeyOndePasta,
            painel1: self.pnlAuthPasta1,
            painel2: self.pnlAuthPasta2,
            rotulo1: self.lblAuthPasta1,
            rotulo2: self.lblAuthPasta2,
            campo1: self.edtAuthPasta1,
            campo2: self.edtAuthPasta2,
            dica: self.lblAuthPastaDica,
        }
    }
    // #endregion

    // #region Importar e exportar
    // Abre o painel para colar um cURL
    pub fn btnColarCurl_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.pnlCurl.set_visible(ui, true);
        self.frmHttp_resize(ui, self.form);
        self.memCurl.set_text(ui, "");
        ui.set_focus(self.memCurl.id());
    }

    // Fecha o painel do cURL
    pub fn btnCurlFechar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.pnlCurl.set_visible(ui, false);
        self.frmHttp_resize(ui, self.form);
    }

    // Cria a requisição do cURL colado (na pasta aberta)
    pub fn btnCurlCriar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let texto = self.memCurl.text(ui);
        match intercambio::de_curl(&texto) {
            Ok(r) => {
                let mut no = modelo::nova_requisicao(&r.name);
                let id = no.id.clone();
                no.request = Some(Requisicao { id, ..r });
                self.pnlCurl.set_visible(ui, false);
                self.frmHttp_resize(ui, self.form);
                self.log(ui, &format!("Requisição criada do cURL: {}", no.name));
                self.incluir(ui, no);
            }
            Err(erro) => {
                self.lblCurl.set_text(ui, format!("✖ {erro}"));
            }
        }
    }

    // Escolhe o arquivo para importar
    pub fn btnImportar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if let Some(caminho) = self.caminho_qa(ui) {
            return self.importar_arquivo(ui, &caminho);
        }
        self.dlgImportar.execute(ui);
    }

    // Modo QA (AURAFETCH_QA_TOKEN): o campo de caminho troca os diálogos nativos, que o MCP
    // não alcança; fora do modo QA o campo nem aparece
    fn caminho_qa(&self, ui: &mut Ui) -> Option<String> {
        if !modo_qa() {
            return None;
        }
        Some(self.edtQaCaminho.text(ui).trim().to_string()).filter(|c| !c.is_empty())
    }

    // Lê o arquivo e junta os workspaces dele à coleção (nada é apagado)
    pub fn dlgImportar_select(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::OpenDialog,
        value: Vec<String>,
    ) {
        let Some(caminho) = value.into_iter().next() else {
            return;
        };
        self.importar_arquivo(ui, &caminho);
    }

    // Importa um arquivo de coleção; diz no console e num aviso o que entrou
    pub fn importar_arquivo(&mut self, ui: &mut Ui, caminho: &str) {
        use crate::compartilhado::arquivo;
        let nome = arquivo::nome_para_mensagem("", caminho);
        let lido = arquivo::conferir_arquivo(caminho)
            .map_err(|e| format!("{nome}: {e}."))
            .and_then(|m| {
                if m.len() > 50 * 1024 * 1024 {
                    Err(format!("{nome} passa de 50 MB."))
                } else {
                    std::fs::read_to_string(caminho)
                        .map_err(|e| format!("{nome}: {}.", arquivo::erro(&e)))
                }
            })
            .and_then(|texto| intercambio::importar(&texto));
        match lido {
            Ok(importado) => {
                let origem = importado.origem;
                let primeiro = importado
                    .workspaces
                    .first()
                    .map(|w| w.name.clone())
                    .unwrap_or_default();
                let avisos = importado.avisos.clone();
                let quantos = intercambio::juntar(&mut self.data.banco, importado);
                let novo = self.data.banco.collection.last().map(|w| w.id.clone());
                let texto = format!(
                    "{} de {origem} ({primeiro}{}).",
                    crate::compartilhado::texto::plural(
                        quantos,
                        "workspace importado",
                        "workspaces importados"
                    ),
                    if quantos > 1 { "…" } else { "" }
                );
                for aviso in &avisos {
                    self.log(ui, &format!("⚠ {aviso}"));
                }
                let resumo = if avisos.is_empty() {
                    format!("✔ {texto}")
                } else {
                    format!(
                        "⚠ {texto} {} (veja o Console).",
                        crate::compartilhado::texto::plural(
                            avisos.len(),
                            "item ficou de fora ou mudou",
                            "itens ficaram de fora ou mudaram"
                        )
                    )
                };
                self.depois_de_mudar(ui, novo);
                self.aviso_colecao(ui, &resumo);
                crate::compartilhado::avisos::sucesso(ui, "Coleção importada", &resumo);
            }
            Err(erro) => {
                self.aviso_colecao(ui, &format!("✖ Não importou: {erro}"));
                crate::compartilhado::avisos::erro(ui, "Não importou", &erro);
            }
        }
    }

    // Escolhe onde exportar (o workspace do nó aberto, ou tudo)
    pub fn btnExportar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if let Some(caminho) = self.caminho_qa(ui) {
            return self.dlgExportar_select(ui, self.dlgExportar, vec![caminho]);
        }
        let nome = self
            .workspace_atual()
            .map_or("aurafetch_workspace".to_string(), |w| {
                let base: String = w
                    .name
                    .chars()
                    .map(|c| if c.is_alphanumeric() { c } else { '_' })
                    .collect();
                format!("aurafetch_{base}")
            });
        let _ = ui.set_prop(self.dlgExportar.id(), "file_name", format!("{nome}.json"));
        self.dlgExportar.execute(ui);
    }

    // Grava o JSON exportado (mesmo formato do React)
    pub fn dlgExportar_select(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::SaveDialog,
        value: Vec<String>,
    ) {
        let Some(destino) = value.into_iter().next() else {
            return;
        };
        // Já existe: pergunta antes de substituir (na própria tela)
        if std::path::Path::new(&destino).is_file() {
            let pergunta = format!(
                "Já existe {}. Substituir pelo export?",
                crate::compartilhado::arquivo::nome_para_mensagem("", &destino)
            );
            return self.confirmar(
                ui,
                Acao::SobrescreverExportacao(destino),
                &pergunta,
                "Substituir",
            );
        }
        self.gravar_exportacao(ui, &destino);
    }

    // Grava o export só para o dono (0600: pode ter tokens e senhas)
    fn gravar_exportacao(&mut self, ui: &mut Ui, destino: &str) {
        let destino = destino.to_string();
        let id = self.workspace_atual().map(|w| w.id.clone());
        let resultado = intercambio::exportar(&self.data.banco, id.as_deref()).and_then(|texto| {
            crate::compartilhado::arquivo::gravar_privado(&destino, texto.as_bytes())
        });
        match resultado {
            Ok(()) => {
                self.aviso_colecao(ui, &format!("✔ Exportado em {destino}"));
                crate::compartilhado::avisos::sucesso(ui, "Coleção exportada", &destino);
            }
            Err(erro) => {
                self.aviso_colecao(ui, &format!("✖ Não exportou: {erro}"));
                crate::compartilhado::avisos::erro(ui, "Não exportou", &erro);
            }
        }
    }
    // #endregion

    // #region Código
    // Escolheu a aba Código: gera o snippet
    pub fn tabResposta_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::TabControl,
        _value: i64,
    ) {
        self.atualizar_codigo(ui);
    }

    // Trocou a linguagem
    pub fn cmbCodigo_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        _value: String,
    ) {
        self.atualizar_codigo(ui);
    }

    // Copia o snippet
    pub fn btnCopiarCodigo_click(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Button,
    ) -> Result<(), String> {
        let texto = self.memCodigoGerado.text(ui);
        if texto.is_empty() {
            return Ok(());
        }
        self.clpArea.copy_text(ui, &texto)?;
        crate::compartilhado::avisos::copiado(ui, &texto);
        Ok(())
    }

    // Gera o snippet da requisição aberta na linguagem escolhida
    fn atualizar_codigo(&mut self, ui: &mut Ui) {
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
    // #endregion

    // #region WebSocket
    // Conecta o WebSocket da requisição aberta (ou desconecta, se já está conectado)
    fn alternar_ws(&mut self, ui: &mut Ui, id: String, r: Requisicao) {
        // Desconectar vale em qualquer estado (conectando, conectado ou travado): fecha e libera já
        if let Some(c) = self.data.ws.take() {
            let _ = c.comandos.send(websocket::Comando::Fechar);
            self.log(ui, "WebSocket: Desconectado.");
            self.anotar_ws(ui, "info", "Desconectado.");
            return self.ws_terminou(ui, "Desconectado");
        }
        let pedido = match montagem::montar(
            &self.data.banco,
            &id,
            &Requisicao {
                method: "GET".into(),
                body_type: "none".into(),
                ..r.clone()
            },
        ) {
            Ok(p) => p,
            Err(erro) => return self.falha_antes_do_envio(ui, &erro),
        };
        // ureq não monta ws://, mas a montagem só troca variáveis, query e headers
        let url = pedido.url.clone();
        self.log(
            ui,
            &format!(
                "🔌 Conectando em {}",
                crate::compartilhado::texto::valor(&url)
            ),
        );
        self.anotar_ws(ui, "info", &format!("Conectando em {url}…"));
        self.data.ws = Some(websocket::conectar(
            &url,
            &pedido.headers,
            envio::PRAZO_PADRAO,
        ));
        self.data.ws_req = Some(id);
        self.btnEnviar.set_text(ui, "Desconectar");
        self.lblStatus.set_text(ui, "Conectando…");
        self.tmrWs.set_enabled(ui, true);
    }

    // Lê os eventos da conexão (a cada 100 ms)
    pub fn tmrWs_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        let mut eventos = Vec::new();
        for c in [self.data.ws.as_ref(), self.data.ws_fechando.as_ref()]
            .into_iter()
            .flatten()
        {
            while let Ok(e) = c.eventos.try_recv() {
                eventos.push(e);
                if eventos.len() >= 200 {
                    break;
                }
            }
        }
        for evento in eventos {
            match evento {
                websocket::Evento::Conectada(url) => {
                    self.lblStatus.set_text(ui, "✔ Conectado");
                    self.btnWsEnviar.set_enabled(ui, true);
                    self.log(ui, &format!("✔ WebSocket conectado: {url}"));
                    self.anotar_ws(ui, "info", &format!("Conectado a {url}"));
                }
                websocket::Evento::Recebida(texto) => self.anotar_ws(ui, "received", &texto),
                websocket::Evento::Erro(erro) => {
                    self.log(ui, &format!("✖ WebSocket: {erro}"));
                    self.anotar_ws(ui, "error", &erro);
                    // Erro antes de conectar: a conexão já acabou
                    if !self.btnWsEnviar.enabled(ui) {
                        self.ws_terminou(ui, "✖ Não conectou");
                    }
                }
                websocket::Evento::Fechada(motivo) => {
                    self.log(ui, &format!("WebSocket: {motivo}"));
                    self.anotar_ws(ui, "info", &motivo);
                    self.ws_terminou(ui, "Desconectado");
                }
            }
        }
    }

    // A conexão acabou: volta os botões
    fn ws_terminou(&mut self, ui: &mut Ui, status: &str) {
        self.data.ws = None;
        self.data.ws_fechando = None;
        self.tmrWs.set_enabled(ui, false);
        self.btnWsEnviar.set_enabled(ui, false);
        self.lblStatus.set_text(ui, status);
        let ws = self.requisicao_atual().is_some_and(|r| r.method == "WS");
        self.btnEnviar
            .set_text(ui, if ws { "Conectar" } else { "Enviar" });
    }

    // Enter na mensagem envia
    pub fn edtWsMensagem_keyDown(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Edit,
        value: KeyEvent,
    ) -> Result<(), String> {
        crate::compartilhado::teclas::enter_clica(ui, &value, self.btnWsEnviar.id());
        Ok(())
    }

    // Envia a mensagem (com as variáveis trocadas)
    pub fn btnWsEnviar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let texto = self.edtWsMensagem.text(ui);
        let (Some(c), Some(id)) = (self.data.ws.as_ref(), self.data.ws_req.clone()) else {
            return;
        };
        if texto.is_empty() {
            return;
        }
        let final_ = montagem::escopo(&self.data.banco, &id).aplicar(&texto);
        if c.comandos
            .send(websocket::Comando::Enviar(final_.clone()))
            .is_ok()
        {
            self.anotar_ws(ui, "sent", &final_);
            self.edtWsMensagem.set_text(ui, "");
        }
    }

    // Apaga as mensagens guardadas
    pub fn btnWsLimpar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if self.alterar(|r| troca(&mut r.ws_messages, Some(Vec::new()))) {
            self.agendar_gravacao(ui);
        }
        self.mostrar_ws(ui);
    }

    // Guarda uma mensagem na requisição conectada (as últimas 200) e mostra
    fn anotar_ws(&mut self, ui: &mut Ui, tipo: &str, texto: &str) {
        let Some(id) = self.data.ws_req.clone() else {
            return;
        };
        let Some(r) = modelo::achar_mut(&mut self.data.banco.collection, &id)
            .and_then(|n| n.request.as_mut())
        else {
            return;
        };
        let lista = r.ws_messages.get_or_insert_with(Vec::new);
        lista.push(modelo::MensagemWs {
            id: modelo::novo_id(),
            tipo: tipo.into(),
            text: websocket::cortar(texto),
            timestamp: chrono::Utc::now().timestamp_millis(),
        });
        let sobra = lista.len().saturating_sub(WS_MAXIMO);
        lista.drain(..sobra);
        if self.data.atual.as_deref() == Some(id.as_str()) {
            self.mostrar_ws(ui);
        }
        self.agendar_gravacao(ui);
    }

    // Mostra as mensagens da requisição aberta no lugar do corpo da resposta
    fn mostrar_ws(&mut self, ui: &mut Ui) {
        let linhas: Vec<String> = self
            .requisicao_atual()
            .and_then(|r| r.ws_messages.clone())
            .unwrap_or_default()
            .iter()
            .map(linha_ws)
            .collect();
        if linhas.is_empty() {
            estados::mostrar(
                ui,
                self.estResposta.id(),
                self.memResposta.id(),
                Estado::Vazio {
                    titulo: "Sem mensagens",
                    texto: "Clique em Conectar; as mensagens enviadas (→) e recebidas (←) aparecem aqui.",
                    icone: "material:swap_horiz",
                },
            );
        } else {
            self.estResposta.set_visible(ui, false);
            self.memResposta.set_visible(ui, true);
        }
        crate::compartilhado::realce::sintaxe_segura(ui, self.memResposta.id(), "", "");
        self.memResposta.set_text(ui, linhas.join("\n"));
        self.btnWsLimpar.set_enabled(ui, !linhas.is_empty());
    }

    // Mostra o editor certo para WS (Params e Headers sim; Body e Auth não)
    fn modo_ws(&mut self, ui: &mut Ui, ws: bool) {
        self.pnlWs.set_visible(ui, ws);
        let conectada = self.data.ws.is_some() && self.data.ws_req == self.data.atual;
        self.btnWsEnviar.set_enabled(ui, conectada);
        self.btnEnviar.set_text(
            ui,
            if conectada {
                "Desconectar"
            } else if self.data.em_voo.is_some() && self.data.em_voo == self.data.atual {
                "Cancelar"
            } else if ws {
                "Conectar"
            } else {
                "Enviar"
            },
        );
        let _ = ui.set_prop(
            self.tabCorpoResposta.id(),
            "caption",
            if ws { "Mensagens" } else { "Corpo" },
        );
        self.btnCopiarResposta.set_visible(ui, !ws);
        self.btnSalvarResposta.set_visible(ui, !ws);
        if ws {
            self.lblStatus.set_text(
                ui,
                if conectada {
                    "✔ Conectado"
                } else {
                    "WebSocket"
                },
            );
            self.mostrar_ws(ui);
        }
    }
    // #endregion

    // #region GraphQL
    // As variáveis do GraphQL (JSON)
    pub fn memGraphqlVariaveis_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::CodeEditor,
        value: String,
    ) {
        if self.alterar(|r| troca(&mut r.graphql_variables, Some(value.clone()))) {
            self.agendar_gravacao(ui);
        }
    }
    // #endregion

    // #region Script da pasta
    // O código do script da pasta
    pub fn memScript_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::CodeEditor,
        value: String,
    ) {
        let novo = (!value.is_empty()).then_some(value);
        if self.alterar_pasta(|c| troca(&mut c.setup_script, novo)) {
            self.agendar_gravacao(ui);
        }
    }

    // Roda o script da pasta num processo isolado; o resultado vai para o Console
    pub fn btnRodarScript_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(id) = self.data.atual.clone() else {
            return;
        };
        let codigo = self
            .pasta_atual()
            .and_then(|c| c.setup_script.clone())
            .unwrap_or_default();
        if codigo.trim().is_empty() {
            self.lblScript.set_text(ui, "Escreva o script primeiro.");
            return;
        }
        let entrada = self.entrada_script(&id, codigo);
        self.btnRodarScript.set_enabled(ui, false);
        self.btnRodarScript.set_text(ui, "Rodando…");
        self.lblScript.set_text(ui, "Rodando o script…");
        let nome = modelo::achar(&self.data.banco.collection, &id)
            .map(|n| n.name.clone())
            .unwrap_or_default();
        self.log(ui, &format!("▶ Script da pasta \"{nome}\""));
        let dono = self.form.id();
        ui.background(
            dono,
            move || script::rodar(&entrada),
            move |ui, saida| {
                ui.with_form::<FrmHttp>(dono, move |form, ui| form.script_terminou(ui, &id, saida));
            },
        );
    }

    // Monta a entrada do script: variáveis da pasta, das pastas acima, ambiente e globais
    fn entrada_script(&self, id: &str, codigo: String) -> script::Entrada {
        let trilha = modelo::caminho(&self.data.banco.collection, id);
        let vars = |n: &No| {
            n.folder_config
                .as_ref()
                .and_then(|c| c.variables.clone())
                .unwrap_or_default()
        };
        let pasta = trilha.last().map(|n| vars(n)).unwrap_or_default();
        let pastas_acima = trilha
            .iter()
            .rev()
            .skip(1)
            .filter(|n| n.tipo == "folder")
            .map(|n| vars(n))
            .collect();
        script::Entrada {
            codigo,
            pasta,
            pastas_acima,
            ambiente: trilha.first().and_then(|w| montagem::ambiente_ativo(w)),
            globais: self.data.banco.globals.clone(),
            prazo_rede_ms: envio::PRAZO_PADRAO.as_millis() as u64,
        }
    }

    // Aplica o que o script mudou, escreve no Console e resume ao lado do botão
    fn script_terminou(&mut self, ui: &mut Ui, id: &str, saida: script::Saida) {
        self.btnRodarScript.set_enabled(ui, true);
        self.btnRodarScript.set_text(ui, "Rodar script");
        aplicar_mudancas_script(&mut self.data.banco, id, &saida);
        let mut linhas: Vec<String> = Vec::new();
        for l in &saida.logs {
            let marca = match l.tipo.as_str() {
                "error" => "✖ ",
                "warn" => "⚠ ",
                "success" => "✔ ",
                _ => "",
            };
            linhas.push(format!("{marca}{}", l.texto));
        }
        for t in &saida.testes {
            linhas.push(match &t.erro {
                None => format!("✔ teste: {}", t.nome),
                Some(e) => format!("✖ teste: {} — {e}", t.nome),
            });
        }
        for linha in &linhas {
            self.log(ui, &format!("  {linha}"));
        }
        let falhas = saida.testes.iter().filter(|t| !t.ok).count();
        let resumo = match (&saida.erro, saida.testes.len()) {
            (Some(e), _) => format!("✖ {e}"),
            (None, 0) => format!("✔ Script rodou em {} ms.", saida.tempo_ms),
            (None, n) if falhas == 0 => format!(
                "✔ {} em {} ms.",
                crate::compartilhado::texto::plural(n, "teste passou", "testes passaram"),
                saida.tempo_ms
            ),
            (None, n) => format!("✖ {falhas} de {n} testes falharam ({} ms).", saida.tempo_ms),
        };
        self.log(ui, &resumo);
        linhas.push(resumo.clone());
        self.memSaidaScript.set_text(ui, linhas.join("\n"));
        self.lblScript.set_text(ui, resumo);
        self.tabResposta.set_tab_index(ui, 2);
        // A pasta aberta mostra as variáveis novas
        if self.data.atual.as_deref() == Some(id) {
            if let Some(no) = modelo::achar(&self.data.banco.collection, id).cloned() {
                let vars = no
                    .folder_config
                    .and_then(|c| c.variables)
                    .unwrap_or_default();
                self.memVariaveisPasta
                    .set_text(ui, pares::escrever_variaveis(&vars));
            }
        }
        self.mostrar_ambientes_do_workspace(ui);
        self.gravar_agora(ui);
    }
    // #endregion

    /// `on_key_down`: `Err(mensagem)` recusa (o `?` repassa); `ui.suppress_key()` engole a tecla.

    // #region Confirmação
    // Delete na árvore exclui o nó escolhido (com a confirmação); Escape fecha a confirmação
    pub fn trvColecao_keyDown(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::TreeView,
        value: KeyEvent,
    ) -> Result<(), String> {
        match value.key {
            Key::Delete => self.pedir_exclusao(ui),
            Key::Escape => self.fechar_confirmacao(ui),
            _ => {}
        }
        Ok(())
    }

    // Desistiu
    pub fn btnConfirmaNao_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.fechar_confirmacao(ui);
    }

    // Confirmou: faz o que estava pedido
    pub fn btnConfirmaSim_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(acao) = self.data.confirmar.take() else {
            return self.fechar_confirmacao(ui);
        };
        self.fechar_confirmacao(ui);
        match acao {
            Acao::ExcluirNo(id) => {
                let nome = modelo::achar(&self.data.banco.collection, &id)
                    .map(|n| n.name.clone())
                    .unwrap_or_default();
                let pai = self.pai_de(&id);
                modelo::remover(&mut self.data.banco.collection, &id);
                self.log(ui, &format!("Excluído: {nome}"));
                crate::compartilhado::avisos::sucesso(ui, "Excluído", &nome);
                self.depois_de_mudar(ui, pai);
            }
            Acao::ExcluirAmbiente(id) => {
                if let Some(config) = self
                    .workspace_atual_mut()
                    .and_then(|w| w.workspace_config.as_mut())
                {
                    config.environments.retain(|a| a.id != id);
                    if config.active_environment_id.as_deref() == Some(id.as_str()) {
                        config.active_environment_id =
                            config.environments.first().map(|a| a.id.clone());
                    }
                }
                self.gravar_agora(ui);
                let primeiro = self.ambientes().first().map(|a| a.id.clone());
                self.mostrar_ambiente_editado(ui, primeiro);
                self.mostrar_ambientes_do_workspace(ui);
            }
            Acao::SobrescreverExportacao(destino) => self.gravar_exportacao(ui, &destino),
            Acao::LimparHistorico => {
                if let Some(config) = self
                    .workspace_atual_mut()
                    .and_then(|w| w.workspace_config.as_mut())
                {
                    config.history.clear();
                }
                self.mostrar_historico(ui);
                self.gravar_agora(ui);
            }
        }
    }

    // Mostra a barra de confirmação no topo do editor (sem diálogo do sistema)
    fn confirmar(&mut self, ui: &mut Ui, acao: Acao, pergunta: &str, botao: &str) {
        self.data.confirmar = Some(acao);
        self.lblConfirma.set_text(ui, pergunta);
        self.btnConfirmaSim.set_text(ui, botao);
        self.pnlConfirma.set_visible(ui, true);
        ui.set_focus(self.btnConfirmaNao.id());
    }

    // Esconde a barra e esquece o pedido
    fn fechar_confirmacao(&mut self, ui: &mut Ui) {
        self.data.confirmar = None;
        self.pnlConfirma.set_visible(ui, false);
    }

    // Pede para excluir o nó aberto
    fn pedir_exclusao(&mut self, ui: &mut Ui) {
        let Some(id) = self.data.atual.clone() else {
            return;
        };
        let Some(no) = modelo::achar(&self.data.banco.collection, &id) else {
            return;
        };
        let quantas = crate::compartilhado::texto::plural(
            contar_requisicoes(no),
            "requisição",
            "requisições",
        );
        let o_que = match no.tipo.as_str() {
            "request" => format!("a requisição \"{}\"", no.name),
            "folder" => format!("a pasta \"{}\" ({quantas})", no.name),
            _ => format!(
                "o workspace \"{}\" ({quantas}, ambientes e histórico)",
                no.name
            ),
        };
        let pergunta = format!("Excluir {o_que}? Não dá para desfazer.");
        self.confirmar(ui, Acao::ExcluirNo(id), &pergunta, "Excluir");
    }
    // #endregion
}

// #region Auxiliares sem tela
// O app foi aberto para QA automatizado (o mesmo token que liga o MCP)
fn modo_qa() -> bool {
    std::env::var("AURAFETCH_QA_TOKEN").is_ok_and(|t| !t.trim().is_empty())
}

// Põe na coleção o que o script mudou: ambiente ativo, globais e variáveis da pasta
fn aplicar_mudancas_script(banco: &mut Banco, id: &str, saida: &script::Saida) {
    let aplicar = |lista: &mut Vec<modelo::Variavel>, mudancas: &[script::Mudanca]| {
        for (chave, valor) in mudancas {
            match valor {
                Some(v) => match lista.iter_mut().find(|x| &x.key == chave) {
                    Some(x) => x.value = v.clone(),
                    None => lista.push(modelo::Variavel {
                        id: modelo::novo_id(),
                        key: chave.clone(),
                        value: v.clone(),
                    }),
                },
                None => lista.retain(|x| &x.key != chave),
            }
        }
    };
    aplicar(&mut banco.globals, &saida.globais);
    if let Some(pasta) = modelo::achar_mut(&mut banco.collection, id) {
        let config = pasta.folder_config.get_or_insert_with(ConfigPasta::default);
        aplicar(config.variables.get_or_insert_with(Vec::new), &saida.pasta);
    }
    let workspace = modelo::caminho(&banco.collection, id)
        .first()
        .map(|w| w.id.clone());
    if let Some(config) = workspace
        .and_then(|w| modelo::achar_mut(&mut banco.collection, &w))
        .and_then(|w| w.workspace_config.as_mut())
    {
        let ativo = config.active_environment_id.clone();
        if let Some(a) = config
            .environments
            .iter_mut()
            .find(|a| Some(&a.id) == ativo.as_ref())
        {
            aplicar(&mut a.variables, &saida.ambiente);
        }
    }
}

// Mostra os campos e rótulos do tipo de auth nos controles dados
fn mostrar_auth_em(ui: &mut Ui, c: ControlesAuth, a: &Auth, dica: &str) {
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
                .map(|o| o.access_token.clone())
                .unwrap_or_default(),
            String::new(),
        ),
        _ => (None, None, String::new(), String::new()),
    };
    let _ = c.tipo;
    c.painel1.set_visible(ui, um.is_some());
    c.painel2.set_visible(ui, dois.is_some());
    c.rotulo1.set_text(ui, um.unwrap_or(""));
    c.rotulo2.set_text(ui, dois.unwrap_or(""));
    c.campo1.set_text(ui, valor1);
    c.campo2.set_text(ui, valor2);
    c.onde.set_visible(ui, a.tipo == "apikey");
    c.onde.set_item_index(
        ui,
        if a.api_key_in.as_deref() == Some("query") {
            1
        } else {
            0
        },
    );
    c.dica.set_text(ui, dica);
}

// Grava o campo 1 ou 2 da auth no lugar certo do tipo; diz se mudou
fn campo_auth(auth: &mut Auth, campo: u8, valor: &str) -> bool {
    let novo = Some(valor.to_string());
    match (auth.tipo.as_str(), campo) {
        ("bearer", 1) => troca(&mut auth.token, novo),
        ("basic", 1) => troca(&mut auth.username, novo),
        ("basic", 2) => troca(&mut auth.password, novo),
        ("apikey", 1) => troca(&mut auth.api_key_key, novo),
        ("apikey", 2) => troca(&mut auth.api_key_value, novo),
        ("oauth2", 1) => {
            let config = auth.oauth2_config.get_or_insert_with(OAuth2::default);
            troca(&mut config.access_token, valor.to_string())
        }
        _ => false,
    }
}

// O tipo de auth do índice do combo
fn tipo_auth(indice: i64) -> &'static str {
    usize::try_from(indice)
        .ok()
        .and_then(|i| AUTH.get(i))
        .copied()
        .unwrap_or("inherit")
}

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

// O nome do ambiente (vazio aparece como "(sem nome)")
fn nome_ambiente(a: &Ambiente) -> String {
    if a.name.trim().is_empty() {
        "(sem nome)".into()
    } else {
        a.name.clone()
    }
}

// Uma linha da conversa do WebSocket: "→ 10:09:24  texto"
fn linha_ws(m: &modelo::MensagemWs) -> String {
    let hora = chrono::DateTime::from_timestamp_millis(m.timestamp)
        .map(|d| {
            d.with_timezone(&chrono::Local)
                .format("%H:%M:%S")
                .to_string()
        })
        .unwrap_or_default();
    let seta = match m.tipo.as_str() {
        "sent" => "→",
        "received" => "←",
        "error" => "✖",
        _ => "•",
    };
    format!("{seta} {hora}  {}", m.text)
}

// Uma linha do histórico: "201  POST  Criar — 18/12 10:09"
fn linha_historico(h: &Historico) -> String {
    let quando = chrono::DateTime::parse_from_rfc3339(&h.timestamp)
        .map(|d| {
            d.with_timezone(&chrono::Local)
                .format("%d/%m %H:%M")
                .to_string()
        })
        .unwrap_or_default();
    let status = if h.status == 0 {
        "erro".to_string()
    } else {
        h.status.to_string()
    };
    format!(
        "{status}  {}  {} — {quando}",
        h.method,
        if h.request_name.is_empty() {
            &h.url
        } else {
            &h.request_name
        }
    )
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
