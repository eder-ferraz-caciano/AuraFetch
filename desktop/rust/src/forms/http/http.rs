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
        // Logo abaixo do original (workspace também, entre os workspaces)
        let _ = modelo::inserir_depois(&mut self.data.banco.collection, &id, copia);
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
        // Trocar de item não cancela o envio nem fecha o WebSocket: os dois ficam presos à
        // requisição deles, e a resposta (ou a conversa) volta quando ela é reaberta
        self.data.atual = id.clone();
        self.fechar_confirmacao(ui);
        self.edtQaCaminho.set_visible(ui, modo_qa());
        self.mostrar_sem_resposta(ui);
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
                    // Depois do editor: preencher o método não pode apagar a resposta guardada
                    if r.method != "WS" {
                        self.restaurar_resposta(ui);
                    }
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
        self.abrir_runner(ui, no);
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
        self.abrir_runner(ui, no);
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

    // Cancela a espera: a tela volta na hora e a resposta, se chegar, é descartada (o ureq não
    // interrompe uma requisição em andamento; o socket fecha sozinho no prazo)
    fn cancelar_envio(&mut self, ui: &mut Ui) {
        self.data.geracao += 1;
        if let Some(sinal) = self.data.cancelar_envio.take() {
            sinal.store(true, std::sync::atomic::Ordering::SeqCst);
        }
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
    /// Acima disso, só as 2 respostas mais novas guardam o corpo.
    const CORPO_GUARDADO: usize = 1024 * 1024;
    /// Marca, no começo do texto, a resposta descartada (não é erro).
    const DESCARTADA: &'static str = "\u{1}";

    // Guarda a resposta (ou o erro) da requisição, substituindo a anterior dela
    fn guardar_resposta(&mut self, id: &str, resultado: Result<Resposta, String>) {
        self.data.ultimas.retain(|(i, _)| i != id);
        // Memória: só as 2 últimas guardam um corpo grande inteiro (8 envios de 5,7 MB
        // deixavam o app em 240 MB); as mais antigas viram um aviso para enviar de novo
        let total = self.data.ultimas.len();
        for (_, guardada) in self.data.ultimas.iter_mut().take(total.saturating_sub(1)) {
            if let Ok(r) = guardada
                && r.corpo.len() > Self::CORPO_GUARDADO
            {
                let tamanho =
                    format!("{:.1}", r.corpo.len() as f64 / 1_048_576.0).replace('.', ",");
                *guardada = Err(format!(
                    "{}A resposta ({tamanho} MB) não ficou guardada, para economizar memória.",
                    Self::DESCARTADA
                ));
            }
        }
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
            Some(Err(aviso)) if aviso.starts_with(Self::DESCARTADA) => {
                // Descartada para economizar memória: informação, com "Enviar de novo"
                let aviso = &aviso[Self::DESCARTADA.len()..];
                self.mostrar_sem_resposta(ui);
                estados::mostrar(
                    ui,
                    self.estResposta.id(),
                    self.memResposta.id(),
                    Estado::Info {
                        titulo: "Resposta não guardada",
                        texto: aviso,
                        acao: "Enviar de novo",
                    },
                );
                self.lblStatus.set_text(ui, aviso);
            }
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
        // No arquivo, só a marca: as senhas e tokens vão para o chaveiro do sistema
        let (copia, aviso) = crate::modulos::http::segredos::para_gravar(&self.data.banco);
        if let Some(aviso) = aviso
            && !self.data.aviso_cofre
        {
            self.data.aviso_cofre = true;
            self.aviso(ui, &format!("⚠ {aviso}"));
            self.log(ui, &format!("⚠ {aviso}"));
        }
        if let Err(erro) = armazenamento::gravar(&self.data.arquivo, &copia) {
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
        match self.caminho_qa(ui) {
            Some(Some(caminho)) => return self.importar_arquivo(ui, &caminho),
            Some(None) => return,
            None => {}
        }
        self.dlgImportar.execute(ui);
    }

    // Modo QA (AURAFETCH_QA_TOKEN): o campo de caminho troca os diálogos nativos, que o MCP
    // não alcança; fora do modo QA o campo nem aparece
    // None: abre o diálogo; Some(None): caminho recusado (já avisado); Some(Some(c)): usa c
    fn caminho_qa(&mut self, ui: &mut Ui) -> Option<Option<String>> {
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

    // Grava o export só para o dono (0600: pode ter tokens e senhas)
    fn gravar_exportacao(&mut self, ui: &mut Ui, destino: &str) {
        self.exportar_em(ui, destino, false);
    }

    // Grava o export; sem `com_segredos`, as senhas e tokens ficam de fora e a barra oferece
    // exportar de novo com eles
    fn exportar_em(&mut self, ui: &mut Ui, destino: &str, com_segredos: bool) {
        let destino = destino.to_string();
        let workspace = self
            .workspace_atual()
            .map(|w| (w.id.clone(), w.name.clone(), contar(w)));
        let id = workspace.as_ref().map(|w| w.0.clone());
        let segredos = if com_segredos {
            0
        } else {
            crate::modulos::http::segredos::contar(&self.data.banco)
        };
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
                let fora = match segredos {
                    0 if com_segredos => " (com senhas e tokens)".to_string(),
                    0 => String::new(),
                    n => format!(
                        " ({} de fora)",
                        crate::compartilhado::texto::plural(n, "senha/token", "senhas/tokens")
                    ),
                };
                self.aviso_colecao(ui, &format!("✔ Exportado {oque}{fora} em {destino}"));
                crate::compartilhado::avisos::sucesso(ui, &format!("Exportado {oque}"), &destino);
                if segredos > 0 {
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
            let era_esta = self.ws_aberto();
            // A conexão era de outra requisição: o histórico dela diz por que fechou
            let motivo = if era_esta {
                "Desconectado.".to_string()
            } else {
                format!(
                    "Desconectado: a requisição \"{}\" conectou (uma conexão WebSocket por vez).",
                    crate::compartilhado::texto::valor(&r.name)
                )
            };
            self.log(ui, &format!("WebSocket: {motivo}"));
            self.anotar_ws(ui, "info", &motivo);
            self.ws_terminou(ui, "Desconectado");
            // Era a conexão de outra requisição (uma por vez): fecha aquela e conecta esta
            if era_esta {
                return;
            }
            self.redesenhar_arvore(ui);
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
        // A requisição dona primeiro: a anotação vai para ela, não para a conexão anterior
        self.data.ws_req = Some(id.clone());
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

    // A requisição do WebSocket é a que está aberta no editor
    fn ws_aberto(&self) -> bool {
        self.data.ws_req.is_some() && self.data.ws_req == self.data.atual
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

    // A conexão acabou: volta os botões
    fn ws_terminou(&mut self, ui: &mut Ui, status: &str) {
        let aberto = self.ws_aberto();
        self.data.ws = None;
        self.data.ws_fechando = None;
        self.data.ws_conectada = false;
        self.tmrWs.set_enabled(ui, false);
        // A requisição aberta é outra: o status e os botões dela não mudam
        if !aberto {
            return;
        }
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
        let ligada = self.data.ws.is_some() && self.ws_aberto();
        let conectada = ligada && self.data.ws_conectada;
        self.btnWsEnviar.set_enabled(ui, conectada);
        self.btnEnviar.set_text(
            ui,
            if ligada {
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
                } else if ligada {
                    "Conectando…"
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

    // #region Runner
    // Abre o Runner do nó (pasta ou workspace): o painel vai para a aba dele e é preenchido
    fn abrir_runner(&mut self, ui: &mut Ui, no: &No) {
        let aba = if no.tipo == "folder" {
            self.tabRunnerPasta.id()
        } else {
            self.tabRunnerWorkspace.id()
        };
        let _ = ui.set_parent(self.pnlRunner.id(), Some(aba));
        let texto = if no.tipo == "folder" {
            no.folder_config.as_ref().and_then(|c| c.runner.clone())
        } else {
            no.workspace_config.as_ref().and_then(|c| c.runner.clone())
        };
        self.memRunner
            .set_text(ui, texto.clone().unwrap_or_default());
        // O primeiro item é o rótulo; os outros, as requisições daqui de dentro
        let nomes: Vec<String> = std::iter::once(ROTULO_INSERIR_PASSO.to_string())
            .chain(runner::nomes_de_requisicoes(&self.data.banco, &no.id))
            .collect();
        self.cmbRunnerPasso.set_items(ui, &nomes);
        self.cmbRunnerPasso.set_item_index(ui, 0);
        // Script antigo guardado: não roda mais, precisa virar passos
        // Script antigo guardado na pasta, ou linhas que a conversão deixou comentadas
        let antigo = no
            .folder_config
            .as_ref()
            .and_then(|c| c.setup_script.as_deref())
            .is_some_and(|t| !t.trim().is_empty())
            || texto
                .as_deref()
                .is_some_and(|t| t.contains("# não convertido:"));
        self.lblRunnerAviso.set_text(
            ui,
            if antigo {
                "⚠ Há script JavaScript antigo aqui (da pasta ou das requisições), guardado sem executar: o que ficou como \"# não convertido\" precisa ser refeito como passos do Runner."
            } else {
                ""
            },
        );
        self.lblRunnerAviso.set_visible(ui, antigo);
        self.mostrar_estado_runner(ui);
    }

    // Botão, resumo e relatório conforme o Runner do nó aberto (rodando, com relatório ou novo)
    fn mostrar_estado_runner(&mut self, ui: &mut Ui) {
        let atual = self.data.atual.clone().unwrap_or_default();
        let rodando_aqui = self.data.execucao.as_ref().is_some_and(|e| e.dono == atual);
        let rodando_outro = self.data.execucao.is_some() && !rodando_aqui;
        self.btnRodarRunner
            .set_text(ui, if rodando_aqui { "Parar" } else { "Rodar" });
        let _ = ui.set_prop(
            self.btnRodarRunner.id(),
            "icon",
            if rodando_aqui {
                "material:stop"
            } else {
                "material:play_arrow"
            },
        );
        self.btnRodarRunner.set_enabled(ui, !rodando_outro);
        if let Some(e) = self.data.execucao.as_ref().filter(|e| e.dono == atual) {
            let texto = e.linhas.join("\n");
            self.memRelatorio.set_text(ui, texto);
            let progresso = format!("Rodando… {}/{}", e.feitos, e.total);
            self.lblRunner.set_text(ui, progresso);
            self.btnRelatorio.set_enabled(ui, false);
            return;
        }
        match self.data.relatorio.as_ref().filter(|r| r.dono == atual) {
            Some(r) => {
                let (linhas, resumo) = (r.linhas.join("\n"), runner::resumo(&r.relatorio));
                self.memRelatorio.set_text(ui, linhas);
                self.lblRunner.set_text(ui, resumo);
                self.btnRelatorio.set_enabled(ui, true);
            }
            None => {
                self.memRelatorio.set_text(ui, "");
                self.btnRelatorio.set_enabled(ui, false);
                let texto = self.memRunner.text(ui);
                self.validar_runner(ui, &texto);
                if rodando_outro {
                    self.lblRunner
                        .set_text(ui, "Outro Runner está rodando: espere ele terminar.");
                }
            }
        }
    }

    // Resume no rótulo se o texto do Runner está certo (ou a primeira linha errada)
    fn validar_runner(&mut self, ui: &mut Ui, texto: &str) {
        let resumo = if texto.trim().is_empty() {
            "Passos declarativos: requisições, extrações e asserções. Nada de código.".to_string()
        } else {
            match runner::analisar(texto) {
                Ok(p) => format!(
                    "✔ {}{}",
                    crate::compartilhado::texto::plural(p.passos.len(), "passo", "passos"),
                    if p.repetir > 1 {
                        format!(", {} vezes", p.repetir)
                    } else {
                        String::new()
                    }
                ),
                Err(erros) => format!(
                    "✖ {}{}",
                    erros[0],
                    if erros.len() > 1 {
                        format!(" (+{})", erros.len() - 1)
                    } else {
                        String::new()
                    }
                ),
            }
        };
        self.lblRunner.set_text(ui, resumo);
    }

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

    // O texto tem erros (ou passos sem requisição): lista no relatório, sem rodar nada
    fn runner_com_erros(&mut self, ui: &mut Ui, erros: &[String]) {
        self.data.relatorio = None;
        let titulo = format!(
            "✖ O Runner não rodou: {}.",
            crate::compartilhado::texto::plural(erros.len(), "erro", "erros")
        );
        self.lblRunner.set_text(ui, titulo.clone());
        let texto = std::iter::once(titulo)
            .chain(erros.iter().cloned())
            .collect::<Vec<_>>()
            .join("\n");
        self.memRelatorio.set_text(ui, texto);
        self.btnRelatorio.set_enabled(ui, false);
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

    // Grava as variáveis na coleção, guarda o relatório e avisa
    fn runner_terminou(
        &mut self,
        ui: &mut Ui,
        dono: String,
        relatorio: runner::Relatorio,
        gravacoes: Vec<runner::Gravacao>,
    ) {
        self.tmrRunner.set_enabled(ui, false);
        let mut linhas = self
            .data
            .execucao
            .take()
            .map(|e| e.linhas)
            .unwrap_or_default();
        for g in &gravacoes {
            runner::gravar(&mut self.data.banco, &dono, &g.variavel, &g.valor, g.escopo);
        }
        let resumo = runner::resumo(&relatorio);
        linhas.push(String::new());
        linhas.push(resumo.clone());
        self.log(ui, &format!("Runner: {resumo}"));
        if relatorio.passos_com_falha == 0 && !relatorio.interrompido {
            crate::compartilhado::avisos::sucesso(ui, "Runner", &resumo);
        } else {
            crate::compartilhado::avisos::erro(ui, "Runner", &resumo);
        }
        self.data.relatorio = Some(UltimoRelatorio {
            dono: dono.clone(),
            relatorio,
            linhas,
        });
        if !gravacoes.is_empty() {
            self.agendar_gravacao(ui);
        }
        // O nó aberto mostra as variáveis novas (o Runner fica com o relatório)
        if self.data.atual.is_some() {
            let atual = self.data.atual.clone();
            self.abrir(ui, atual);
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

    // Grava o relatório em JSON (0600: pode ter tokens extraídos)
    fn gravar_relatorio(&mut self, ui: &mut Ui, destino: &str) {
        // Só o relatório da pasta (ou workspace) aberta: nunca o de outra
        let Some(r) = self
            .data
            .relatorio
            .as_ref()
            .filter(|r| Some(&r.dono) == self.data.atual.as_ref())
        else {
            return self.aviso_colecao(
                ui,
                "✖ Não há relatório desta pasta para exportar: rode o Runner dela primeiro.",
            );
        };
        let resultado = serde_json::to_string_pretty(&r.relatorio)
            .map_err(|e| e.to_string())
            .and_then(|t| crate::compartilhado::arquivo::gravar_privado(destino, t.as_bytes()));
        match resultado {
            Ok(()) => {
                self.aviso_colecao(ui, &format!("✔ Relatório salvo em {destino}"));
                crate::compartilhado::avisos::sucesso(ui, "Relatório salvo", destino);
            }
            Err(e) => {
                self.aviso_colecao(ui, &format!("✖ Não salvou o relatório: {e}"));
                crate::compartilhado::avisos::erro(ui, "Não salvou o relatório", &e);
            }
        }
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
