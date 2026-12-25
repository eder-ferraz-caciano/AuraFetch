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
use crate::modulos::http::{armazenamento, intercambio, montagem, pares, runner, websocket};

// #region Assuntos
// Os auxiliares de cada assunto da tela, num arquivo cada (os handlers ficam aqui)
mod arvore;
mod editor;
mod pasta_workspace;
mod historico;
mod tela_envio;
mod resposta;
mod gravacao;
mod auxiliares;
mod importar_exportar;
mod tela_websocket;
mod tela_runner;
mod confirmacao;
// #endregion

// #region Estado
/// O estado da tela: a coleção carregada, o nó aberto, o envio em andamento e o console.
#[derive(Default)]
pub struct Data {
    banco: Banco,
    arquivo: PathBuf,
    carregado: bool,
    /// O sinal que corta o download do envio em andamento (Cancelar).
    cancelar_envio: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    /// O aviso de chaveiro indisponível já apareceu (uma vez por sessão).
    aviso_cofre: bool,
    /// O id do nó aberto no editor.
    atual: Option<String>,
    /// O caminho (índices) de cada id na árvore mostrada.
    caminhos: Caminhos,
    /// O número do envio: a resposta de um envio cancelado é descartada.
    geracao: u64,
    /// A requisição sendo enviada agora (o botão dela vira Cancelar).
    em_voo: Option<String>,
    /// O Runner rodando agora (um por vez).
    execucao: Option<Execucao>,
    /// O último relatório do Runner.
    relatorio: Option<UltimoRelatorio>,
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
    /// A conexão aberta já respondeu (Conectada); antes disso um erro encerra.
    ws_conectada: bool,
}

/// O que espera confirmação na barra do topo.
enum Acao {
    ExcluirNo(String),
    ExcluirAmbiente(String),
    LimparHistorico,
    SobrescreverExportacao(String),
    /// Exportar de novo no mesmo arquivo, agora com senhas e tokens (pedido explícito).
    ExportarComSegredos(String),
    SobrescreverRelatorio(String),
}

/// O primeiro item do combo de passos (só rótulo).
const ROTULO_INSERIR_PASSO: &str = "＋ Inserir passo…";

/// Uma execução do Runner em andamento.
struct Execucao {
    dono: String,
    parar: std::sync::Arc<std::sync::atomic::AtomicBool>,
    eventos: std::sync::mpsc::Receiver<runner::Evento>,
    linhas: Vec<String>,
    repeticoes: u32,
    /// Passos a rodar (todas as repetições) e já rodados, para o "Rodando… 3/20".
    total: usize,
    feitos: usize,
    /// Quando começou: um clique duplo em Rodar não vira Parar na hora.
    inicio: std::time::Instant,
}

/// O último relatório (do nó dono), para mostrar e exportar.
struct UltimoRelatorio {
    dono: String,
    relatorio: runner::Relatorio,
    linhas: Vec<String>,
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

    // Colunas proporcionais à largura (a coleção encolhe até 170 px para a URL ter ≥ 250 px
    // em 760×640) e editor da requisição proporcional à altura
    pub fn frmHttp_resize(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        let Some(r) = ui.absolute_rect(self.form.id()) else {
            return;
        };
        let (largura, altura) = (f64::from(r.width), f64::from(r.height));
        if largura > 0.0 {
            let colecao = (largura * 0.27).clamp(170.0, 340.0).round();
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
        // Logo abaixo do original (workspace também, entre os workspaces)
        let _ = modelo::inserir_depois(&mut self.data.banco.collection, &id, copia);
        self.depois_de_mudar(ui, Some(novo));
    }

    // Exclui o nó aberto, depois de confirmar
    pub fn btnExcluir_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.pedir_exclusao(ui);
    }

    // #endregion

    // #region Editor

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
        let ws = self.requisicao_atual().is_some_and(|r| r.method == "WS");
        // Só um método trocado de verdade limpa a resposta (abrir o item também passa aqui)
        if !ws && mudou {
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

    // #endregion

    // #region Pasta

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

    // #endregion

    // #region Workspace e ambientes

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

    // #endregion

    // #region Histórico e console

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

    // #endregion

    // #region Envio
    // "Enviar de novo" da resposta descartada
    pub fn estResposta_action(&mut self, ui: &mut Ui, _sender: crate::generated::EmptyState) {
        self.btnEnviar_click(ui, self.btnEnviar);
    }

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
        if r.method == "WS" || (self.data.ws.is_some() && self.ws_aberto()) {
            return self.alternar_ws(ui, id, r);
        }
        let pedido = match montagem::montar(&self.data.banco, &id, &r) {
            Ok(p) => p,
            Err(erro) => return self.falha_antes_do_envio(ui, &erro),
        };
        if let Some(ambiente) = self.ambiente_do_atual() {
            self.log(ui, &format!("Ambiente: {}", nome_ambiente(&ambiente)));
        }
        // JSON inválido e header sem ":" não impedem o envio, mas avisam
        let avisos = montagem::avisos(&r, &pedido);
        for aviso in &avisos {
            self.log(ui, &format!("⚠ {aviso}"));
        }
        if pedido.sem_valor.is_empty() {
            match avisos.first() {
                Some(a) => self.aviso(ui, &format!("⚠ {a}")),
                None => self.aviso(ui, ""),
            }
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
        // O Cancelar liga este sinal: o download do corpo para no pedaço seguinte
        let cancelar = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.data.cancelar_envio = Some(cancelar.clone());
        ui.background(
            dono,
            move || envio::enviar_cancelavel(&pedido, envio::PRAZO_PADRAO, &cancelar),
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

    /// Quantas respostas ficam guardadas por requisição (as mais recentes).
    const RESPOSTAS_GUARDADAS: usize = 10;
    /// Acima disso, só as 2 respostas mais novas guardam o corpo.
    const CORPO_GUARDADO: usize = 1024 * 1024;
    /// Marca, no começo do texto, a resposta descartada (não é erro).
    const DESCARTADA: &'static str = "\u{1}";

    // #endregion

    // #region Resposta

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

    // A pausa acabou: grava
    pub fn tmrGravar_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        self.gravar_agora(ui);
    }

    // #endregion

    // #region Auxiliares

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
        match self.caminho_qa(ui) {
            Some(Some(caminho)) => return self.importar_arquivo(ui, &caminho),
            Some(None) => return,
            None => {}
        }
        self.dlgImportar.execute(ui);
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
        match self.caminho_qa(ui) {
            Some(Some(caminho)) => {
                return self.dlgExportar_select(ui, self.dlgExportar, vec![caminho]);
            }
            Some(None) => return,
            None => {}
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
        // Já existe: pergunta antes de substituir (na própria tela); o aviso antigo sai
        if std::path::Path::new(&destino).is_file() {
            self.aviso_colecao(ui, "");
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

    // #endregion

    // #region WebSocket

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
                    self.data.ws_conectada = true;
                    if self.ws_aberto() {
                        self.lblStatus.set_text(ui, "✔ Conectado");
                        self.btnWsEnviar.set_enabled(ui, true);
                    }
                    self.log(ui, &format!("✔ WebSocket conectado: {url}"));
                    self.anotar_ws(ui, "info", &format!("Conectado a {url}"));
                }
                websocket::Evento::Recebida(texto) => self.anotar_ws(ui, "received", &texto),
                websocket::Evento::Erro(erro) => {
                    self.log(ui, &format!("✖ WebSocket: {erro}"));
                    self.anotar_ws(ui, "error", &erro);
                    // Erro antes de conectar: a conexão já acabou
                    if !self.data.ws_conectada {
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

    // #region Runner

    // Guarda o texto do Runner na pasta ou no workspace aberto
    pub fn memRunner_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::CodeEditor,
        value: String,
    ) {
        let novo = Some(value.clone()).filter(|t| !t.trim().is_empty());
        let mudou = self.no_atual_mut().is_some_and(|n| match n.tipo.as_str() {
            "folder" => troca(
                &mut n
                    .folder_config
                    .get_or_insert_with(ConfigPasta::default)
                    .runner,
                novo,
            ),
            "workspace" => troca(
                &mut n
                    .workspace_config
                    .get_or_insert_with(Default::default)
                    .runner,
                novo,
            ),
            _ => false,
        });
        if mudou {
            self.agendar_gravacao(ui);
        }
        let rodando = self
            .data
            .execucao
            .as_ref()
            .is_some_and(|e| Some(&e.dono) == self.data.atual.as_ref());
        if !rodando
            && self
                .data
                .relatorio
                .as_ref()
                .is_none_or(|r| Some(&r.dono) != self.data.atual.as_ref())
        {
            self.validar_runner(ui, &value);
        }
    }

    // Escolheu uma requisição no combo: vira um passo no fim do texto
    pub fn cmbRunnerPasso_change(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::ComboBox,
        value: String,
    ) {
        if value.trim().is_empty() || self.cmbRunnerPasso.item_index(ui) <= 0 {
            return;
        }
        let atual = self.memRunner.text(ui);
        let separador = if atual.trim().is_empty() {
            ""
        } else if atual.ends_with('\n') {
            "\n"
        } else {
            "\n\n"
        };
        let novo = format!("{atual}{separador}passo {value}\n  espera status = 200\n");
        self.memRunner.set_text(ui, novo);
        self.cmbRunnerPasso.set_item_index(ui, 0);
        ui.set_focus(self.memRunner.id());
    }

    // Rodar (ou Parar, se este Runner está rodando)
    pub fn btnRodarRunner_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(dono) = self.data.atual.clone() else {
            return;
        };
        if let Some(e) = self.data.execucao.as_ref() {
            if e.dono == dono {
                // Clique duplo em Rodar: o segundo clique não para o que acabou de começar
                if e.inicio.elapsed() < std::time::Duration::from_millis(500) {
                    return;
                }
                e.parar.store(true, std::sync::atomic::Ordering::SeqCst);
                self.lblRunner.set_text(ui, "Parando…");
                return;
            }
            // Outro Runner rodando: diz qual, em vez de não fazer nada
            let outro = modelo::achar(&self.data.banco.collection, &e.dono)
                .map(|n| n.name.clone())
                .unwrap_or_default();
            let aviso = format!(
                "Já há um Runner rodando em \"{}\": pare ou espere ele terminar.",
                crate::compartilhado::texto::valor(&outro)
            );
            self.lblRunner.set_text(ui, aviso.clone());
            crate::compartilhado::avisos::erro(ui, "Runner ocupado", &aviso);
            return;
        }
        let texto = self.memRunner.text(ui);
        let plano = match runner::analisar(&texto) {
            Ok(p) => p,
            Err(erros) => return self.runner_com_erros(ui, &erros),
        };
        let passos = match runner::preparar(&self.data.banco, &dono, &plano) {
            Ok(p) => p,
            Err(erros) => return self.runner_com_erros(ui, &erros),
        };
        let nome = modelo::achar(&self.data.banco.collection, &dono)
            .map(|n| n.name.clone())
            .unwrap_or_default();
        self.log(
            ui,
            &format!("▶ Runner de \"{nome}\": {} passos", passos.len()),
        );
        let parar = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (tx, rx) = std::sync::mpsc::channel();
        let cabecalho = format!(
            "Runner de \"{nome}\" — {}",
            crate::compartilhado::datas::agora_iso()
        );
        self.data.execucao = Some(Execucao {
            dono: dono.clone(),
            parar: parar.clone(),
            eventos: rx,
            linhas: vec![cabecalho, String::new()],
            repeticoes: plano.repetir,
            total: passos.len() * plano.repetir as usize,
            feitos: 0,
            inicio: std::time::Instant::now(),
        });
        let banco = self.data.banco.clone();
        std::thread::spawn(move || {
            runner::executar(
                banco,
                dono,
                nome,
                plano,
                passos,
                parar,
                tx,
                envio::PRAZO_PADRAO,
            );
        });
        self.tmrRunner.set_enabled(ui, true);
        self.mostrar_estado_runner(ui);
    }

    // Lê o andamento do Runner (a cada 100 ms) e fecha quando termina
    pub fn tmrRunner_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        let Some(e) = self.data.execucao.as_mut() else {
            self.tmrRunner.set_enabled(ui, false);
            return;
        };
        let mut fim = None;
        let mut novas = Vec::new();
        while let Ok(evento) = e.eventos.try_recv() {
            match evento {
                runner::Evento::Passo(r) => {
                    e.feitos += 1;
                    novas.extend(runner::linhas_do_passo(&r, e.repeticoes));
                }
                runner::Evento::Definicoes(d) => novas.extend(runner::linhas_das_definicoes(&d)),
                runner::Evento::Fim(relatorio, gravacoes) => {
                    fim = Some((relatorio, gravacoes));
                    break;
                }
            }
        }
        e.linhas.extend(novas.iter().cloned());
        let dono = e.dono.clone();
        for linha in &novas {
            self.log(ui, linha);
        }
        match fim {
            Some((relatorio, gravacoes)) => self.runner_terminou(ui, dono, relatorio, gravacoes),
            None if !novas.is_empty() && self.data.atual.as_ref() == Some(&dono) => {
                self.mostrar_estado_runner(ui)
            }
            None => {}
        }
    }

    // Exportar o último relatório (JSON); no modo QA, pelo campo de caminho
    pub fn btnRelatorio_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        match self.caminho_qa(ui) {
            Some(Some(caminho)) => {
                return self.dlgRelatorio_select(ui, self.dlgRelatorio, vec![caminho]);
            }
            Some(None) => return,
            None => {}
        }
        self.dlgRelatorio.execute(ui);
    }

    // Escolheu onde salvar o relatório: confirma se já existe
    pub fn dlgRelatorio_select(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::SaveDialog,
        value: Vec<String>,
    ) {
        let Some(destino) = value.into_iter().next() else {
            return;
        };
        if std::path::Path::new(&destino).is_file() {
            let pergunta = format!(
                "Já existe {}. Substituir pelo relatório?",
                crate::compartilhado::arquivo::nome_para_mensagem("", &destino)
            );
            self.aviso_colecao(ui, "");
            return self.confirmar(
                ui,
                Acao::SobrescreverRelatorio(destino),
                &pergunta,
                "Substituir",
            );
        }
        self.gravar_relatorio(ui, &destino);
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
            Acao::ExportarComSegredos(destino) => self.exportar_em(ui, &destino, true),
            Acao::SobrescreverRelatorio(destino) => self.gravar_relatorio(ui, &destino),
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

    // #endregion

    // Esc na barra de confirmação: o mesmo que "Não"
    pub fn btnConfirmaNao_keyDown(&mut self, ui: &mut Ui, _sender: crate::generated::Button, value: aylis::prelude::KeyEvent) -> Result<(), String> {
        self.esc_fecha_confirmacao(ui, &value);
        Ok(())
    }

    // Esc com o foco no botão de confirmar: também cancela
    pub fn btnConfirmaSim_keyDown(&mut self, ui: &mut Ui, _sender: crate::generated::Button, value: aylis::prelude::KeyEvent) -> Result<(), String> {
        self.esc_fecha_confirmacao(ui, &value);
        Ok(())
    }

    // Esc no cURL colado: fecha o painel, como o botão Fechar
    pub fn memCurl_keyDown(&mut self, ui: &mut Ui, _sender: crate::generated::CodeEditor, value: aylis::prelude::KeyEvent) -> Result<(), String> {
        if value.key == Key::Escape {
            self.pnlCurl.set_visible(ui, false);
            self.frmHttp_resize(ui, self.form);
            ui.suppress_key();
        }
        Ok(())
    }

    // Esc fecha a barra de confirmação sem executar a ação
    fn esc_fecha_confirmacao(&mut self, ui: &mut Ui, value: &aylis::prelude::KeyEvent) {
        if value.key == Key::Escape {
            self.fechar_confirmacao(ui);
            ui.suppress_key();
        }
    }
}

// #region Auxiliares sem tela
// O app foi aberto para QA automatizado (o mesmo token que liga o MCP)
fn modo_qa() -> bool {
    cfg!(feature = "qa") && std::env::var("AURAFETCH_QA_TOKEN").is_ok_and(|t| !t.trim().is_empty())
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
// Quantas requisições há dentro do nó (pastas incluídas)
fn contar(no: &No) -> usize {
    usize::from(no.tipo == "request")
        + no.children
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .map(contar)
            .sum::<usize>()
}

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
