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
    Variavel,
};
use crate::modulos::http::{armazenamento, intercambio, montagem, pares, runner, websocket};

// #region Assuntos
// Os auxiliares de cada assunto da tela, num arquivo cada (os handlers ficam aqui)
mod abertura;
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
mod opcoes;
mod ambientes_req;
mod tela_scripts;
mod grade_variaveis;
mod funcoes;
mod tela_mcp;
use funcoes::*;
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
    /// O resultado dos últimos testes: requisição, título ("Testes: 2 de 3") e linhas.
    testes: Option<(String, String, String)>,
    /// O arrasto na árvore: o nó, onde começou e se já passou do limite.
    arrastando: Option<(String, (f32, f32), bool)>,
    /// Os scripts de antes já rodaram para esta requisição (e a requisição que deixaram).
    scripts_prontos: Option<(String, Option<crate::modulos::http::script::PedidoJs>)>,
    /// Os scripts desta requisição podem mudar dados em produção (vale uma execução).
    scripts_prod_ok: Option<String>,
    /// A última resposta que foi aos scripts de depois (para repetir após confirmar).
    resposta_scripts: Option<(String, Resposta)>,
    /// A grade de variáveis está sendo enchida (os eventos dela não gravam).
    sincronizando_grade: bool,
    /// O interruptor do MCP como a tela decidiu (None: ainda não leu o arquivo).
    mcp_ligado: Option<bool>,
    /// O tamanho do registro de auditoria da última vez (redesenha quando cresce).
    mcp_tamanho: u64,
    /// A requisição já confirmada para enviar em produção (vale um envio).
    producao_confirmada: Option<String>,
    /// O status do último download (requisição, texto), para mostrar ao voltar a ela.
    ultimo_download: Option<(String, String)>,
    /// O campo de renomear está aberto.
    renomeando: bool,
    /// A requisição sendo reenviada pelo Repetir.
    repetindo: Option<String>,
    /// O download para arquivo em andamento (Baixar…).
    download: Option<opcoes::Download>,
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
    /// Enviar em produção um método que muda dados.
    EnviarEmProducao(String),
    /// Deixar os scripts (da requisição; true = fase de antes) mudarem dados em produção.
    ScriptsEmProducao(String, bool),
    /// Um script parado num envio em produção espera o sim (true) ou o não.
    ScriptPergunta(std::sync::mpsc::Sender<bool>),
    /// Uma proposta de envio do assistente (id na fila, id da requisição).
    PropostaMcp(String, String),
    /// Rodar o Runner (dono) com passos que mudam dados em produção.
    RodarRunnerEmProducao(String),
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
        self.carregar_colecao(ui);
    }

    // Colunas proporcionais à largura (a coleção encolhe até 170 px para a URL ter ≥ 250 px
    // em 760×640) e editor da requisição proporcional à altura
    pub fn frmHttp_resize(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        self.ajustar_layout(ui);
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
            // O erro do envio anterior não vale mais para a URL nova
            if self.lblAviso.text(ui).starts_with('✖') {
                self.aviso(ui, "");
            }
            self.agendar_gravacao(ui);
        }
        self.atualizar_dica_url(ui);
        // A query da URL vira as linhas de Params; :id ou {id} novo aparece para preencher
        let mut novos = false;
        self.alterar(|r| {
            let query = pares::query_pela_url(&r.url, &r.query_params);
            novos = troca(&mut r.query_params, query);
            novos |= pares::incluir_path_params(&r.url, &mut r.params);
            novos
        });
        if novos && let Some(r) = self.requisicao_atual().cloned() {
            self.memParams
                .set_text(ui, pares::escrever_params(&r.query_params, &r.params));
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
            let url = pares::url_pela_query(&r.url, &query);
            troca(&mut r.query_params, query) | troca(&mut r.params, caminho) | troca(&mut r.url, url)
        });
        if mudou {
            self.agendar_gravacao(ui);
            // A URL acompanha a query (sem mexer no cursor se nada mudou)
            if let Some(url) = self.requisicao_atual().map(|r| r.url.clone())
                && self.edtUrl.text(ui) != url
            {
                self.edtUrl.set_text(ui, url);
            }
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
                let mut campos = pares::ler_form(&value, &r.form_data);
                // No urlencoded não há arquivo: "@usuario" é texto
                if r.body_type == "urlencoded" {
                    for c in &mut campos {
                        if let Some(a) = c.file_info.take() {
                            c.tipo = "text".into();
                            c.value = format!("@{}", a.path);
                        }
                    }
                }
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
        // No modo QA, pelo campo de caminho (vários separados por ;)
        match self.caminho_qa(ui) {
            Some(Some(caminhos)) => {
                let lista = caminhos.split(';').map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).collect();
                return self.dlgArquivo_select(ui, self.dlgArquivo, lista);
            }
            Some(None) => return,
            None => {}
        }
        self.dlgArquivo.execute(ui);
    }

    // Guarda o arquivo escolhido
    pub fn dlgArquivo_select(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::OpenDialog,
        value: Vec<String>,
    ) {
        if self
            .requisicao_atual()
            .is_some_and(|r| r.body_type == "form-data")
        {
            return self.anexar_arquivos(ui, value);
        }
        let Some(caminho) = value.into_iter().next() else {
            return;
        };
        let nome = crate::compartilhado::arquivo::nome_do_arquivo(&caminho).to_string();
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
        // Gerais ou só de um ambiente, conforme o "Valores para"
        if self.gravar_variaveis_pasta(ui, &value) {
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
        self.trocar_ambiente_ativo(ui);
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
            self.encher_grade(ui, grade_variaveis::Nivel::Ambiente);
        }
    }

    // Cria um ambiente (o primeiro vira o ativo)
    pub fn btnNovoAmbiente_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.criar_ambiente(ui);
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
            self.encher_grade(ui, grade_variaveis::Nivel::Globais);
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
        self.enviar_requisicao(ui);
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
    // Copia um caso de teste (YAML) que a resposta de agora passaria
    pub fn btnVirarTeste_click(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Button,
    ) -> Result<(), String> {
        let Some((yaml, trocados)) = self.caso_da_resposta() else {
            return Ok(());
        };
        self.clpArea.copy_text(ui, &yaml)?;
        let detalhe = if trocados.is_empty() {
            "Uma suíte com o caso: cole numa suíte nova, ou só o item de casos: numa suíte que já existe (tela Testes de API).".to_string()
        } else {
            // Cada campo com o nome que ficou (QA r4: citava {{token}} fixo)
            format!(
                "Segredos viraram variáveis: {}. Defina-as no ambiente da suíte, de preferência com chaveiro:.",
                trocados.join(", ")
            )
        };
        crate::compartilhado::avisos::sucesso(ui, "Caso de teste copiado", &detalhe);
        Ok(())
    }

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
        if self.data.resposta.is_none() {
            return;
        }
        // No modo QA, pelo campo de caminho
        match self.caminho_qa(ui) {
            Some(Some(caminho)) => {
                return self.dlgSalvarResposta_select(ui, self.dlgSalvarResposta, vec![caminho]);
            }
            Some(None) => return,
            None => {}
        }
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
        // O retorno fica no aviso e no console, além do toast
        let destino = destino.clone();
        match std::fs::write(&destino, &r.corpo) {
            Ok(()) => {
                let texto = format!("✔ Resposta salva em {destino} ({} B).", r.corpo.len());
                self.aviso(ui, &texto);
                self.log(ui, &texto);
                crate::compartilhado::avisos::sucesso(ui, "Resposta salva", &destino);
            }
            Err(e) => {
                let motivo = crate::compartilhado::rede::erro_pt(&e.to_string());
                let texto = format!("✖ Não salvou a resposta em {destino}: {motivo}");
                self.aviso(ui, &texto);
                self.log(ui, &texto);
                crate::compartilhado::avisos::erro(ui, "Não salvou a resposta", &motivo);
            }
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
        self.criar_do_curl(ui);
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


    // Escolhe onde exportar (o workspace do nó aberto, ou tudo)
    pub fn btnExportar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.escolher_exportacao(ui);
    }

    // Grava o JSON exportado (mesmo formato do React)
    pub fn dlgExportar_select(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::SaveDialog,
        value: Vec<String>,
    ) {
        self.exportar_para(ui, value);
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
        self.ler_eventos_ws(ui);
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
        self.guardar_runner(ui, value);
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
        self.rodar_runner(ui);
    }

    // Lê o andamento do Runner (a cada 100 ms) e fecha quando termina
    pub fn tmrRunner_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        self.ler_andamento_runner(ui);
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
        self.salvar_relatorio_em(ui, value);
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
        self.executar_confirmado(ui);
    }

    // #endregion

    // #region Opções, Testes, OAuth 2, Cookies, Baixar e Abrir
    // A URL do token OAuth 2
    pub fn edtOAuthUrl_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, value: String) {
        self.alterar_oauth(ui, |c| troca(&mut c.access_token_url, value));
    }

    // Pede o token client credentials e preenche o Access token
    pub fn btnObterToken_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.obter_token(ui);
    }

    // O Client ID do OAuth 2
    pub fn edtOAuthId_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, value: String) {
        self.alterar_oauth(ui, |c| troca(&mut c.client_id, value));
    }

    // O Client Secret do OAuth 2
    pub fn edtOAuthSegredo_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, value: String) {
        self.alterar_oauth(ui, |c| troca(&mut c.client_secret, value));
    }

    // O escopo do OAuth 2
    pub fn edtOAuthEscopo_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, value: String) {
        self.alterar_oauth(ui, |c| troca(&mut c.scope, value));
    }

    // O roteiro de testes da requisição (vazio não vai para o arquivo)
    pub fn memTestes_change(&mut self, ui: &mut Ui, _sender: crate::generated::CodeEditor, value: String) {
        let novo = (!value.trim().is_empty()).then_some(value);
        if self.alterar(|r| troca(&mut r.test_script, novo)) {
            self.agendar_gravacao(ui);
        }
    }

    // O prazo da requisição (0 = o padrão)
    pub fn nbxTimeout_change(&mut self, ui: &mut Ui, _sender: crate::generated::NumberBox, value: f64) {
        let ms = (value > 0.0).then(|| value.round() as u64);
        self.alterar_opcoes(ui, |o| o.timeout_ms = ms);
    }

    // Seguir redirecionamentos (o máximo só vale ligado)
    pub fn chkRedirecionar_change(&mut self, ui: &mut Ui, _sender: crate::generated::CheckBox, value: bool) {
        self.nbxMaxRedir.set_enabled(ui, value);
        self.alterar_opcoes(ui, |o| o.follow_redirects = (!value).then_some(false));
    }

    // Quantos redirecionamentos seguir
    pub fn nbxMaxRedir_change(&mut self, ui: &mut Ui, _sender: crate::generated::NumberBox, value: f64) {
        let max = value.clamp(0.0, 50.0).round() as u32;
        self.alterar_opcoes(ui, |o| o.max_redirects = (max != 5).then_some(max));
    }

    // Aceitar certificado TLS inválido (avisa no console)
    pub fn chkTlsInseguro_change(&mut self, ui: &mut Ui, _sender: crate::generated::CheckBox, value: bool) {
        if value {
            self.log(ui, "⚠ TLS inseguro ligado nesta requisição: o certificado do servidor não é conferido.");
        }
        self.alterar_opcoes(ui, |o| o.insecure_tls = value.then_some(true));
    }

    // Guardar e mandar os cookies do workspace
    pub fn chkCookies_change(&mut self, ui: &mut Ui, _sender: crate::generated::CheckBox, value: bool) {
        self.alterar_opcoes(ui, |o| o.cookies = (!value).then_some(false));
    }

    // O proxy da requisição (vazio: o do sistema)
    pub fn edtProxy_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, value: String) {
        let proxy = (!value.trim().is_empty()).then(|| value.trim().to_string());
        self.alterar_opcoes(ui, |o| o.proxy = proxy);
    }

    // Baixar para arquivo (ou cancelar o download em andamento); no modo QA, pelo campo de caminho
    pub fn btnBaixar_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if let Some(d) = self.data.download.as_ref() {
            // Cancelar só na requisição do download; noutra, avisa qual está baixando
            if self.data.atual.as_deref() == Some(d.requisicao.as_str()) {
                return self.cancelar_download(ui);
            }
            let nome = modelo::achar(&self.data.banco.collection, &d.requisicao)
                .map_or(String::new(), |n| n.name.clone());
            return self.aviso(
                ui,
                &format!("⚠ \"{nome}\" ainda está baixando: espere ou cancele nela."),
            );
        }
        match self.caminho_qa(ui) {
            Some(Some(caminho)) => return self.baixar_para(ui, caminho),
            Some(None) => return,
            None => {}
        }
        self.dlgBaixar.execute(ui);
    }

    // Abre o corpo da resposta no programa padrão do sistema
    pub fn btnAbrirResposta_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.abrir_resposta(ui);
    }

    // Apaga os cookies do workspace
    pub fn btnLimparCookies_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.limpar_cookies(ui);
    }

    // Escolheu o arquivo do download
    pub fn dlgBaixar_select(&mut self, ui: &mut Ui, _sender: crate::generated::SaveDialog, value: Vec<String>) {
        if let Some(destino) = value.into_iter().next() {
            self.baixar_para(ui, destino);
        }
    }

    // O andamento do download
    pub fn tmrBaixar_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        self.mostrar_progresso(ui);
    }
    // #endregion

    // #region Arrastar na árvore
    // Apertou na árvore: guarda o nó, que pode virar arrasto
    pub fn trvColecao_pointerDown(&mut self, ui: &mut Ui, _sender: crate::generated::TreeView, value: aylis::prelude::PointerEvent) {
        let (x, y) = (value.position.x, value.position.y);
        match value.button {
            aylis::prelude::PointerButton::Primary => self.comecar_arrasto(ui, x, y),
            // Botão direito: o menu é do item embaixo do mouse
            aylis::prelude::PointerButton::Secondary => {
                if let Some((id, _)) = self.no_no_ponto(ui, x, y)
                    && self.data.atual.as_deref() != Some(id.as_str())
                {
                    self.abrir(ui, Some(id));
                }
            }
            _ => {}
        }
    }

    // Andou: mostra para onde o nó vai
    pub fn trvColecao_pointerMove(&mut self, ui: &mut Ui, _sender: crate::generated::TreeView, value: aylis::prelude::PointerEvent) {
        let (x, y) = self.mouse_na_arvore(ui).unwrap_or((value.position.x, value.position.y));
        self.mover_arrasto(ui, x, y);
    }

    // Soltou: move o nó
    pub fn trvColecao_pointerUp(&mut self, ui: &mut Ui, _sender: crate::generated::TreeView, value: aylis::prelude::PointerEvent) {
        let (x, y) = self.mouse_na_arvore(ui).unwrap_or((value.position.x, value.position.y));
        self.terminar_arrasto(ui, x, y);
    }
    // #endregion

    // Buscar na coleção: a árvore mostra só o que casa (e os pais)
    pub fn edtBusca_change(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, _value: String) {
        self.redesenhar_arvore(ui);
    }

    // #region Template, console e repetição
    // Cria o workspace de exemplo (CRUD + login) e o abre
    pub fn btnTemplateCrud_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let w = modelo::workspace_crud();
        let id = w.id.clone();
        self.data.banco.collection.push(w);
        self.agendar_gravacao(ui);
        self.abrir(ui, Some(id));
        self.aviso_colecao(
            ui,
            "✔ Workspace de exemplo criado: ajuste base_url no ambiente DEV e rode o Login.",
        );
    }

    // Liga ou para o envio repetido da requisição aberta
    pub fn btnRepetir_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if self.data.repetindo.take().is_some() {
            return self.parar_repeticao(ui);
        }
        let Some(id) = self.data.atual.clone() else {
            return;
        };
        self.confirmar_numeros(ui);
        let intervalo = ui
            .get::<aylis::prelude::NumberBox>(self.nbxIntervalo.id())
            .and_then(|n| n.edit.text.trim().replace(',', ".").parse::<f64>().ok())
            .unwrap_or_else(|| self.nbxIntervalo.value(ui))
            .clamp(100.0, 3_600_000.0);
        self.nbxIntervalo.set_value(ui, intervalo);
        self.data.repetindo = Some(id);
        self.tmrRepetir.set_interval(ui, intervalo);
        self.tmrRepetir.set_enabled(ui, true);
        self.btnRepetir.set_text(ui, "Parar");
        self.log(ui, &format!("↻ Repetindo a cada {intervalo:.0} ms (Parar interrompe)."));
        self.enviar_requisicao(ui);
    }

    // Copia as linhas do console
    pub fn btnCopiarConsole_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let texto = self.memConsole.text(ui);
        if texto.trim().is_empty() {
            return crate::compartilhado::avisos::erro(ui, "Nada para copiar", "O console está vazio.");
        }
        match self.clpArea.copy_text(ui, &texto) {
            Ok(_) => crate::compartilhado::avisos::copiado(ui, &texto),
            Err(e) => crate::compartilhado::avisos::erro(ui, "Não copiou", &e.to_string()),
        }
    }

    // Mais um envio da repetição (pula se o anterior ainda não voltou; para se trocou de item)
    pub fn tmrRepetir_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        let Some(id) = self.data.repetindo.clone() else {
            return self.parar_repeticao(ui);
        };
        if self.data.atual.as_deref() != Some(id.as_str()) {
            self.data.repetindo = None;
            return self.parar_repeticao(ui);
        }
        if self.data.em_voo.is_none() {
            self.enviar_requisicao(ui);
        }
    }
    // #endregion

    // Sugestões nos headers: nomes comuns e os tipos de Content-Type/Accept
    pub fn memHeaders_completeRequest(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::CodeEditor,
        value: i64,
    ) -> Result<(), String> {
        if self.completar_variaveis(ui, self.memHeaders, value)? {
            return Ok(());
        }
        let texto = self.memHeaders.text(ui);
        let Some((lista, inicio)) = pares::sugestoes_header(&texto, value.max(0) as usize) else {
            return self.memHeaders.hide_suggestions(ui);
        };
        let itens = lista
            .into_iter()
            .map(|t| crate::generated::components::Suggestion {
                label: t.trim_end().to_string(),
                detail: String::new(),
                insert: t,
                kind: "keyword".into(),
            })
            .collect();
        self.memHeaders.show_suggestions(ui, itens, inicio as i64)
    }

    // #region Menu do item
    // O botão ⋯: abre o menu do item aberto, ao lado do botão
    pub fn btnMenuItem_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        if self.data.atual.is_none() {
            return self.aviso_colecao(ui, "⚠ Escolha um item na árvore.");
        }
        self.preparar_menu_item(ui);
        if let Some(r) = ui.absolute_rect(self.btnMenuItem.id()) {
            aylis::prelude::PopupMenu::popup_beside(ui, self.mnuItem.id(), r, self.btnMenuItem.id());
        }
    }

    // Enter confirma e Esc cancela o novo nome
    pub fn edtRenomear_keyDown(
        &mut self,
        ui: &mut Ui,
        _sender: crate::generated::Edit,
        value: aylis::prelude::KeyEvent,
    ) -> Result<(), String> {
        match value.key {
            aylis::prelude::Key::Enter => self.terminar_renomear(ui, true),
            aylis::prelude::Key::Escape => self.terminar_renomear(ui, false),
            _ => {}
        }
        Ok(())
    }

    // Saiu do campo: confirma, como na versão anterior
    pub fn edtRenomear_exit(&mut self, ui: &mut Ui, _sender: crate::generated::Edit) {
        self.terminar_renomear(ui, true);
    }

    // Duplo clique no item: renomear
    pub fn trvColecao_dblClick(&mut self, ui: &mut Ui, _sender: crate::generated::TreeView, _value: String) {
        self.comecar_renomear(ui);
    }

    // O menu vai abrir (botão direito na árvore): liga o que vale para o item
    pub fn mnuItem_popup(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) {
        self.preparar_menu_item(ui);
    }

    // Renomear
    pub fn mniRenomear_click(&mut self, ui: &mut Ui, _sender: crate::generated::MenuItem) {
        self.comecar_renomear(ui);
    }

    // Duplicar
    pub fn mniDuplicar_click(&mut self, ui: &mut Ui, _sender: crate::generated::MenuItem) {
        self.btnDuplicar_click(ui, self.btnDuplicar);
    }

    // Copiar como cURL
    pub fn mniCopiarCurl_click(&mut self, ui: &mut Ui, _sender: crate::generated::MenuItem) {
        self.copiar_como_curl(ui);
    }

    // Mover para cima
    pub fn mniMoverCima_click(&mut self, ui: &mut Ui, _sender: crate::generated::MenuItem) {
        self.mover_item(ui, -1);
    }

    // Mover para baixo
    pub fn mniMoverBaixo_click(&mut self, ui: &mut Ui, _sender: crate::generated::MenuItem) {
        self.mover_item(ui, 1);
    }

    // Mover para fora da pasta (fica logo depois dela)
    pub fn mniMoverFora_click(&mut self, ui: &mut Ui, _sender: crate::generated::MenuItem) {
        self.mover_item(ui, 0);
    }

    // Excluir (com a confirmação de sempre)
    pub fn mniExcluir_click(&mut self, ui: &mut Ui, _sender: crate::generated::MenuItem) {
        self.pedir_exclusao(ui);
    }
    // #endregion

    // HTML como código ou como texto renderizado
    pub fn cmbVisao_change(&mut self, ui: &mut Ui, _sender: crate::generated::ComboBox, _value: String) {
        if let Some(r) = self.data.resposta.clone() {
            self.mostrar_corpo_resposta(ui, &r);
        }
    }

    // #region Ambiente por requisição e pasta
    // Escolheu o ambiente desta requisição (Herdar = vazio)
    pub fn cmbAmbienteReq_change(&mut self, ui: &mut Ui, _sender: crate::generated::ComboBox, _value: String) {
        let i = self.cmbAmbienteReq.item_index(ui);
        let escolhido = (i > 0).then(|| self.ambientes().get(i as usize - 1).map(|a| a.id.clone())).flatten();
        if self.alterar(|r| troca(&mut r.environment_id, escolhido.clone())) {
            self.agendar_gravacao(ui);
        }
        self.atualizar_faixa_producao(ui);
        self.atualizar_dica_url(ui);
    }

    // Escolheu o ambiente padrão da pasta
    pub fn cmbAmbientePasta_change(&mut self, ui: &mut Ui, _sender: crate::generated::ComboBox, _value: String) {
        let i = self.cmbAmbientePasta.item_index(ui);
        let escolhido = (i > 0).then(|| self.ambientes().get(i as usize - 1).map(|a| a.id.clone())).flatten();
        if self.alterar_pasta(|c| troca(&mut c.environment_id, escolhido.clone())) {
            self.agendar_gravacao(ui);
        }
    }

    // "Valores para": troca a lista mostrada no editor de variáveis da pasta
    pub fn cmbVarPastaAmbiente_change(&mut self, ui: &mut Ui, _sender: crate::generated::ComboBox, _value: String) {
        self.mostrar_variaveis_pasta(ui);
    }

    // Marca ou desmarca o ambiente editado como produção
    pub fn chkProducao_change(&mut self, ui: &mut Ui, _sender: crate::generated::CheckBox, value: bool) {
        if self.alterar_ambiente(|a| troca(&mut a.production, Some(value))) {
            self.agendar_gravacao(ui);
            self.mostrar_ambientes_do_workspace(ui);
        }
    }
    // #endregion

    // #region Scripts
    // Escolheu um exemplo de script da requisição
    pub fn cmbExemplo_change(&mut self, ui: &mut Ui, _sender: crate::generated::ComboBox, _value: String) {
        self.inserir_exemplo(ui, false);
    }

    // Liga ou desliga os scripts no workspace (o botão das duas abas)
    pub fn btnLigarScripts_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.alternar_scripts(ui);
    }

    // Mudou o script de antes da requisição
    pub fn memPre_change(&mut self, ui: &mut Ui, _sender: crate::generated::CodeEditor, value: String) {
        self.gravar_script(ui, false, crate::modulos::http::script_fila::Fase::Antes, value);
    }

    // Mudou o script de depois da requisição
    pub fn memPos_change(&mut self, ui: &mut Ui, _sender: crate::generated::CodeEditor, value: String) {
        self.gravar_script(ui, false, crate::modulos::http::script_fila::Fase::Depois, value);
    }

    // Escolheu um exemplo de script da pasta
    pub fn cmbExemploPasta_change(&mut self, ui: &mut Ui, _sender: crate::generated::ComboBox, _value: String) {
        self.inserir_exemplo(ui, true);
    }

    // Mudou o script de antes da pasta
    pub fn memPrePasta_change(&mut self, ui: &mut Ui, _sender: crate::generated::CodeEditor, value: String) {
        self.gravar_script(ui, true, crate::modulos::http::script_fila::Fase::Antes, value);
    }

    // Mudou o script de depois da pasta
    pub fn memPosPasta_change(&mut self, ui: &mut Ui, _sender: crate::generated::CodeEditor, value: String) {
        self.gravar_script(ui, true, crate::modulos::http::script_fila::Fase::Depois, value);
    }
    // #endregion

    // #region Formulário de variáveis
    // + Variável (globais)
    pub fn btnNovaVarGlobais_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.nova_variavel(ui, grade_variaveis::Nivel::Globais);
    }

    // Excluir a variável da linha atual (globais)
    pub fn btnExcluirVarGlobais_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.excluir_variavel(ui, grade_variaveis::Nivel::Globais);
    }

    // Editar como texto (globais)
    pub fn chkVarTextoGlobais_change(&mut self, ui: &mut Ui, _sender: crate::generated::CheckBox, value: bool) {
        self.alternar_texto_variaveis(ui, grade_variaveis::Nivel::Globais, value);
    }

    // Gravou uma linha da grade (globais)
    pub fn cdsVarGlobais_afterPost(&mut self, ui: &mut Ui, _sender: crate::generated::ClientDataSet) {
        self.grade_mudou(ui, grade_variaveis::Nivel::Globais);
    }

    // Mudou de linha (cobre a exclusão) (globais)
    pub fn cdsVarGlobais_afterScroll(&mut self, ui: &mut Ui, _sender: crate::generated::ClientDataSet) {
        self.grade_mudou(ui, grade_variaveis::Nivel::Globais);
    }

    // + Variável (ambiente)
    pub fn btnNovaVarAmbiente_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.nova_variavel(ui, grade_variaveis::Nivel::Ambiente);
    }

    // Excluir a variável da linha atual (ambiente)
    pub fn btnExcluirVarAmbiente_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.excluir_variavel(ui, grade_variaveis::Nivel::Ambiente);
    }

    // Editar como texto (ambiente)
    pub fn chkVarTextoAmbiente_change(&mut self, ui: &mut Ui, _sender: crate::generated::CheckBox, value: bool) {
        self.alternar_texto_variaveis(ui, grade_variaveis::Nivel::Ambiente, value);
    }

    // Gravou uma linha da grade (ambiente)
    pub fn cdsVarAmbiente_afterPost(&mut self, ui: &mut Ui, _sender: crate::generated::ClientDataSet) {
        self.grade_mudou(ui, grade_variaveis::Nivel::Ambiente);
    }

    // Mudou de linha (cobre a exclusão) (ambiente)
    pub fn cdsVarAmbiente_afterScroll(&mut self, ui: &mut Ui, _sender: crate::generated::ClientDataSet) {
        self.grade_mudou(ui, grade_variaveis::Nivel::Ambiente);
    }

    // + Variável (pasta)
    pub fn btnNovaVarPasta_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.nova_variavel(ui, grade_variaveis::Nivel::Pasta);
    }

    // Excluir a variável da linha atual (pasta)
    pub fn btnExcluirVarPasta_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.excluir_variavel(ui, grade_variaveis::Nivel::Pasta);
    }

    // Editar como texto (pasta)
    pub fn chkVarTextoPasta_change(&mut self, ui: &mut Ui, _sender: crate::generated::CheckBox, value: bool) {
        self.alternar_texto_variaveis(ui, grade_variaveis::Nivel::Pasta, value);
    }

    // Gravou uma linha da grade (pasta)
    pub fn cdsVarPasta_afterPost(&mut self, ui: &mut Ui, _sender: crate::generated::ClientDataSet) {
        self.grade_mudou(ui, grade_variaveis::Nivel::Pasta);
    }

    // Mudou de linha (cobre a exclusão) (pasta)
    pub fn cdsVarPasta_afterScroll(&mut self, ui: &mut Ui, _sender: crate::generated::ClientDataSet) {
        self.grade_mudou(ui, grade_variaveis::Nivel::Pasta);
    }
    // #endregion

    // Pediu sugestão: as variáveis depois de {{
    pub fn memParams_completeRequest(&mut self, ui: &mut Ui, _sender: crate::generated::CodeEditor, value: i64) -> Result<(), String> {
        if !self.completar_variaveis(ui, self.memParams, value)? {
            self.memParams.hide_suggestions(ui)?;
        }
        Ok(())
    }

    // Pediu sugestão: as variáveis depois de {{
    pub fn memGraphqlVariaveis_completeRequest(&mut self, ui: &mut Ui, _sender: crate::generated::CodeEditor, value: i64) -> Result<(), String> {
        if !self.completar_variaveis(ui, self.memGraphqlVariaveis, value)? {
            self.memGraphqlVariaveis.hide_suggestions(ui)?;
        }
        Ok(())
    }

    // Pediu sugestão: as variáveis depois de {{
    pub fn memCorpo_completeRequest(&mut self, ui: &mut Ui, _sender: crate::generated::CodeEditor, value: i64) -> Result<(), String> {
        if !self.completar_variaveis(ui, self.memCorpo, value)? {
            self.memCorpo.hide_suggestions(ui)?;
        }
        Ok(())
    }

    // Pediu sugestão: as variáveis depois de {{
    pub fn memTestes_completeRequest(&mut self, ui: &mut Ui, _sender: crate::generated::CodeEditor, value: i64) -> Result<(), String> {
        if !self.completar_variaveis(ui, self.memTestes, value)? {
            self.memTestes.hide_suggestions(ui)?;
        }
        Ok(())
    }

    // Pediu sugestão: as variáveis depois de {{
    pub fn memHeadersPasta_completeRequest(&mut self, ui: &mut Ui, _sender: crate::generated::CodeEditor, value: i64) -> Result<(), String> {
        if !self.completar_variaveis(ui, self.memHeadersPasta, value)? {
            self.memHeadersPasta.hide_suggestions(ui)?;
        }
        Ok(())
    }

    // Pediu sugestão: as variáveis depois de {{
    pub fn memRunner_completeRequest(&mut self, ui: &mut Ui, _sender: crate::generated::CodeEditor, value: i64) -> Result<(), String> {
        if !self.completar_variaveis(ui, self.memRunner, value)? {
            self.memRunner.hide_suggestions(ui)?;
        }
        Ok(())
    }

    // Digitou {: abre a lista das variáveis
    pub fn memParams_suggest(&mut self, ui: &mut Ui, _sender: crate::generated::CodeEditor, _value: String) {
        let cursor = self.memParams.sel_start(ui);
        let _ = self.completar_variaveis(ui, self.memParams, cursor);
    }

    // Digitou {: abre a lista das variáveis
    pub fn memHeaders_suggest(&mut self, ui: &mut Ui, _sender: crate::generated::CodeEditor, _value: String) {
        let cursor = self.memHeaders.sel_start(ui);
        let _ = self.completar_variaveis(ui, self.memHeaders, cursor);
    }

    // Digitou {: abre a lista das variáveis
    pub fn memGraphqlVariaveis_suggest(&mut self, ui: &mut Ui, _sender: crate::generated::CodeEditor, _value: String) {
        let cursor = self.memGraphqlVariaveis.sel_start(ui);
        let _ = self.completar_variaveis(ui, self.memGraphqlVariaveis, cursor);
    }

    // Digitou {: abre a lista das variáveis
    pub fn memCorpo_suggest(&mut self, ui: &mut Ui, _sender: crate::generated::CodeEditor, _value: String) {
        let cursor = self.memCorpo.sel_start(ui);
        let _ = self.completar_variaveis(ui, self.memCorpo, cursor);
    }

    // Digitou {: abre a lista das variáveis
    pub fn memTestes_suggest(&mut self, ui: &mut Ui, _sender: crate::generated::CodeEditor, _value: String) {
        let cursor = self.memTestes.sel_start(ui);
        let _ = self.completar_variaveis(ui, self.memTestes, cursor);
    }

    // Digitou {: abre a lista das variáveis
    pub fn memHeadersPasta_suggest(&mut self, ui: &mut Ui, _sender: crate::generated::CodeEditor, _value: String) {
        let cursor = self.memHeadersPasta.sel_start(ui);
        let _ = self.completar_variaveis(ui, self.memHeadersPasta, cursor);
    }

    // Digitou {: abre a lista das variáveis
    pub fn memRunner_suggest(&mut self, ui: &mut Ui, _sender: crate::generated::CodeEditor, _value: String) {
        let cursor = self.memRunner.sel_start(ui);
        let _ = self.completar_variaveis(ui, self.memRunner, cursor);
    }

    /// `on_key_down`: `Err(mensagem)` recusa (o `?` repassa); `ui.suppress_key()` engole a tecla.
    // Esc nos botões da confirmação: fecha sem fazer nada
    pub fn btnConfirma_keyDown(&mut self, ui: &mut Ui, _sender: crate::generated::Button, value: aylis::prelude::KeyEvent) -> Result<(), String> {
        if value.key == Key::Escape {
            self.fechar_confirmacao(ui);
            ui.suppress_key();
        }
        Ok(())
    }

    // Liga ou desliga o assistente (MCP)
    pub fn chkMcp_change(&mut self, ui: &mut Ui, _sender: crate::generated::CheckBox, value: bool) {
        self.mudar_mcp(ui, value);
    }

    // Vigia o interruptor, o registro e a fila de propostas do MCP
    pub fn tmrMcp_timer(&mut self, ui: &mut Ui, _sender: crate::generated::Timer) {
        self.vigiar_mcp(ui);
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
}
