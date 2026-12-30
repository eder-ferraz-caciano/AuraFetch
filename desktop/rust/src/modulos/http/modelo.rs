//! Os tipos da coleção, no mesmo JSON do AuraFetch React (camelCase). Campos que este app
//! ainda não conhece ficam em `extra` e voltam intactos ao gravar.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

// #region Tipos
/// Linha chave/valor com liga-desliga (headers, query, params).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Par {
    pub id: String,
    pub key: String,
    pub value: String,
    pub enabled: bool,
}

/// Variável de ambiente, de pasta ou global.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Variavel {
    pub id: String,
    pub key: String,
    pub value: String,
    /// Secreta: o valor fica no chaveiro do sistema, não no arquivo (no editor: `!chave`).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub secret: bool,
    /// Para que serve (só aparece no formulário de variáveis).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Um ambiente (dev, prod…) com as suas variáveis.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Ambiente {
    pub id: String,
    pub name: String,
    pub variables: Vec<Variavel>,
    /// Ambiente de produção: faixa vermelha e confirmação antes de mudar dados. Sem a marca,
    /// vale o nome (prod, produção, production).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub production: Option<bool>,
}

impl Ambiente {
    // É produção? A marca vence; sem ela, o nome decide
    pub fn e_producao(&self) -> bool {
        self.production.unwrap_or_else(|| {
            // Sem invisíveis nem homóglifos: "prd" + U+200B e "prоd" cirílico ainda são produção
            let n = crate::compartilhado::confusos::dobrar(&self.name).replace(char::is_whitespace, "");
            n.contains("prod") || n.contains("prd") || n.contains("produ")
        })
    }
}

/// Configuração do OAuth 2 (o token obtido fica em `access_token`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OAuth2 {
    pub client_id: String,
    pub client_secret: String,
    pub access_token_url: String,
    pub auth_url: String,
    pub scope: String,
    pub access_token: String,
}

/// A autenticação de uma requisição ou pasta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Auth {
    /// none, bearer, basic, apikey, inherit ou oauth2.
    #[serde(rename = "type")]
    pub tipo: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_value: Option<String>,
    /// header ou query.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_in: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oauth2_config: Option<OAuth2>,
}

impl Default for Auth {
    // Sem autenticação
    fn default() -> Self {
        Auth {
            tipo: "none".into(),
            token: None,
            username: None,
            password: None,
            api_key_key: None,
            api_key_value: None,
            api_key_in: None,
            oauth2_config: None,
        }
    }
}

/// Arquivo escolhido no disco (form-data e binary).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ArquivoEscolhido {
    pub name: String,
    pub path: String,
}

/// Campo do form-data: texto ou arquivo.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CampoForm {
    pub id: String,
    pub key: String,
    pub value: String,
    /// text ou file.
    #[serde(rename = "type")]
    pub tipo: String,
    pub enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_info: Option<ArquivoEscolhido>,
}

/// Mensagem do WebSocket guardada na requisição.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MensagemWs {
    pub id: String,
    /// sent, received, info ou error.
    #[serde(rename = "type")]
    pub tipo: String,
    pub text: String,
    pub timestamp: i64,
}

/// As opções de envio de uma requisição; `None` é o padrão do app.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Opcoes {
    /// Prazo em milissegundos (padrão 30 s).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u64>,
    /// Seguir os redirecionamentos (padrão sim).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follow_redirects: Option<bool>,
    /// Quantos redirecionamentos seguir (padrão 5).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_redirects: Option<u32>,
    /// Aceitar certificado inválido (autoassinado, vencido, de outro nome).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insecure_tls: Option<bool>,
    /// Proxy HTTP (http://host:porta); vazio usa HTTP(S)_PROXY do sistema.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy: Option<String>,
    /// Guardar e mandar os cookies do workspace (padrão sim).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cookies: Option<bool>,
}

impl Opcoes {
    // Nada definido: não vai para o arquivo
    pub fn vazia(&self) -> bool {
        self == &Opcoes::default()
    }
}

/// Uma requisição.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Requisicao {
    pub id: String,
    pub name: String,
    /// GET, POST, PUT, DELETE, PATCH ou WS.
    pub method: String,
    pub url: String,
    pub auth: Auth,
    pub headers: Vec<Par>,
    pub query_params: Vec<Par>,
    pub params: Vec<Par>,
    pub body: String,
    /// json, form-data, urlencoded, binary, none, graphql ou ws.
    pub body_type: String,
    pub form_data: Vec<CampoForm>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graphql_query: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graphql_variables: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ws_messages: Option<Vec<MensagemWs>>,
    pub binary_file: Option<ArquivoEscolhido>,
    /// Prazo, redirecionamentos, TLS e proxy desta requisição (vazio: o padrão).
    #[serde(skip_serializing_if = "Opcoes::vazia")]
    pub options: Opcoes,
    /// Testes e extrações que rodam depois da resposta (sintaxe do Runner).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_script: Option<String>,
    /// O ambiente em que esta requisição roda (id); vazio herda da pasta ou do workspace.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environment_id: Option<String>,
    /// JavaScript antes do envio (com os scripts ligados no workspace).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pre_request_script: Option<String>,
    /// JavaScript depois da resposta (com os scripts ligados no workspace).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_response_script: Option<String>,
    /// Campos que este app não usa, preservados.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Default for Requisicao {
    // A requisição nova do React: GET em {{base_url}}, auth herdada, JSON
    fn default() -> Self {
        Requisicao {
            environment_id: None,
            post_response_script: None,
            pre_request_script: None,
            id: novo_id(),
            name: "Nova Requisição".into(),
            method: "GET".into(),
            url: "{{base_url}}/".into(),
            auth: Auth {
                tipo: "inherit".into(),
                ..Auth::default()
            },
            headers: vec![par("Accept", "application/json")],
            query_params: Vec::new(),
            params: Vec::new(),
            body: String::new(),
            body_type: "json".into(),
            form_data: Vec::new(),
            graphql_query: None,
            graphql_variables: None,
            ws_messages: None,
            binary_file: None,
            options: Opcoes::default(),
            test_script: None,
            extra: Map::new(),
        }
    }
}

/// O que a pasta passa para as requisições dela.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ConfigPasta {
    pub auth: Auth,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variables: Option<Vec<Variavel>>,
    /// Script antigo (JavaScript do React/Postman): guardado, mas não roda mais.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub setup_script: Option<String>,
    /// O Runner declarativo da pasta (texto; veja modulos::http::runner).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runner: Option<String>,
    /// Os scripts antigos daqui já viraram Runner: reimportar não converte de novo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scripts_convertidos: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<Vec<Par>>,
    /// O ambiente padrão das requisições daqui (id); vazio herda de cima.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environment_id: Option<String>,
    /// Valores da pasta só para um ambiente (pelo nome do ambiente): vencem as variáveis da pasta.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environment_overrides: Option<Vec<Ambiente>>,
    /// JavaScript antes de cada requisição daqui (com os scripts ligados no workspace).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pre_request_script: Option<String>,
    /// JavaScript depois de cada resposta daqui.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_response_script: Option<String>,
}

/// Uma linha do histórico de envios.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Historico {
    pub id: String,
    pub request_id: String,
    pub request_name: String,
    pub method: String,
    pub url: String,
    pub timestamp: String,
    pub status: i64,
}

/// O que o workspace guarda: ambientes, o ativo e o histórico.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ConfigWorkspace {
    pub environments: Vec<Ambiente>,
    pub active_environment_id: Option<String>,
    pub history: Vec<Historico>,
    /// O Runner declarativo da coleção inteira.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runner: Option<String>,
    /// Os scripts antigos das requisições daqui já viraram Runner.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scripts_convertidos: Option<bool>,
    /// Os cookies recebidos (os de sessão saem ao abrir o app).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cookies: Option<super::cookies::Pote>,
    /// Scripts em JavaScript ligados (desligados por padrão).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scripts_enabled: Option<bool>,
}

/// Um nó da árvore: workspace, pasta ou requisição.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct No {
    pub id: String,
    pub name: String,
    /// workspace, folder ou request.
    #[serde(rename = "type")]
    pub tipo: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<No>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<Requisicao>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder_config: Option<ConfigPasta>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace_config: Option<ConfigWorkspace>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expanded: Option<bool>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// O arquivo inteiro: a coleção e as variáveis globais (o "Exportar" do React).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Banco {
    pub collection: Vec<No>,
    pub globals: Vec<Variavel>,
}
// #endregion

// #region Criação
// Um id novo (uuid v4, como o React)
pub fn novo_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

// Um par chave/valor ligado
pub fn par(chave: &str, valor: &str) -> Par {
    Par {
        id: novo_id(),
        key: chave.into(),
        value: valor.into(),
        enabled: true,
    }
}

// Um workspace vazio, com um ambiente "Padrão" com base_url
pub fn novo_workspace(nome: &str) -> No {
    let ambiente = Ambiente {
        production: None,
        id: novo_id(),
        name: "Padrão".into(),
        variables: vec![Variavel {
            description: None,
            id: novo_id(),
            key: "base_url".into(),
            value: "https://jsonplaceholder.typicode.com".into(),
            secret: false,
        }],
    };
    // Uma requisição de exemplo, como no React (a API pública do JSONPlaceholder)
    let mut exemplo = nova_requisicao("Exemplo: buscar um todo");
    if let Some(r) = exemplo.request.as_mut() {
        r.url = "{{base_url}}/todos/1".into();
    }
    No {
        id: novo_id(),
        name: nome.into(),
        tipo: "workspace".into(),
        children: Some(vec![exemplo]),
        workspace_config: Some(ConfigWorkspace {
            scripts_enabled: None,
            active_environment_id: Some(ambiente.id.clone()),
            environments: vec![ambiente],
            history: Vec::new(),
            runner: None,
            scripts_convertidos: None,
            cookies: None,
        }),
        expanded: Some(true),
        ..No::default()
    }
}

// Uma pasta vazia, sem autenticação
pub fn nova_pasta(nome: &str) -> No {
    No {
        id: novo_id(),
        name: nome.into(),
        tipo: "folder".into(),
        children: Some(Vec::new()),
        folder_config: Some(ConfigPasta::default()),
        expanded: Some(true),
        ..No::default()
    }
}

// Um nó de requisição com a requisição padrão
pub fn nova_requisicao(nome: &str) -> No {
    let mut requisicao = Requisicao::default();
    requisicao.name = nome.into();
    No {
        id: requisicao.id.clone(),
        name: nome.into(),
        tipo: "request".into(),
        request: Some(requisicao),
        ..No::default()
    }
}
// #endregion

// #region Árvore
// Procura um nó pelo id
pub fn achar<'a>(nos: &'a [No], id: &str) -> Option<&'a No> {
    for no in nos {
        if no.id == id {
            return Some(no);
        }
        if let Some(achado) = no.children.as_deref().and_then(|f| achar(f, id)) {
            return Some(achado);
        }
    }
    None
}

// Procura um nó pelo id, para alterar
pub fn achar_mut<'a>(nos: &'a mut [No], id: &str) -> Option<&'a mut No> {
    for no in nos {
        if no.id == id {
            return Some(no);
        }
        if let Some(achado) = no.children.as_deref_mut().and_then(|f| achar_mut(f, id)) {
            return Some(achado);
        }
    }
    None
}

// O caminho da raiz até o nó (inclusive): workspace, pastas, requisição
pub fn caminho<'a>(nos: &'a [No], id: &str) -> Vec<&'a No> {
    for no in nos {
        if no.id == id {
            return vec![no];
        }
        if let Some(filhos) = no.children.as_deref() {
            let resto = caminho(filhos, id);
            if !resto.is_empty() {
                let mut cheio = vec![no];
                cheio.extend(resto);
                return cheio;
            }
        }
    }
    Vec::new()
}

// Tira o nó da árvore e o devolve
pub fn remover(nos: &mut Vec<No>, id: &str) -> Option<No> {
    if let Some(i) = nos.iter().position(|n| n.id == id) {
        return Some(nos.remove(i));
    }
    for no in nos.iter_mut() {
        if let Some(filhos) = no.children.as_mut() {
            if let Some(tirado) = remover(filhos, id) {
                return Some(tirado);
            }
        }
    }
    None
}

// Põe o nó dentro do destino (pasta ou workspace); sem destino válido, recusa
pub fn inserir(nos: &mut [No], destino: &str, no: No) -> Result<(), No> {
    match achar_mut(nos, destino) {
        Some(pai) if pai.tipo != "request" => {
            pai.children.get_or_insert_with(Vec::new).push(no);
            pai.expanded = Some(true);
            Ok(())
        }
        _ => Err(no),
    }
}

// Põe o nó logo depois do irmão `id`, em qualquer nível; sem o irmão, recusa
pub fn inserir_depois(nos: &mut Vec<No>, id: &str, no: No) -> Result<(), No> {
    if let Some(i) = nos.iter().position(|n| n.id == id) {
        nos.insert(i + 1, no);
        return Ok(());
    }
    let mut no = no;
    for irmao in nos.iter_mut() {
        if let Some(filhos) = irmao.children.as_mut() {
            match inserir_depois(filhos, id, no) {
                Ok(()) => return Ok(()),
                Err(devolvido) => no = devolvido,
            }
        }
    }
    Err(no)
}

// Copia um nó com ids novos (ele e todos os filhos)
pub fn duplicar(no: &No) -> No {
    let mut copia = no.clone();
    renovar_ids(&mut copia);
    copia.name = format!("{} (cópia)", no.name);
    if let Some(r) = copia.request.as_mut() {
        r.name = copia.name.clone();
    }
    copia
}

// Copia um nó com ids novos e o mesmo nome (para importar)
pub fn duplicar_mantendo_nome(no: &No) -> No {
    let mut copia = no.clone();
    renovar_ids(&mut copia);
    copia
}

// Troca os ids de um nó e dos filhos
fn renovar_ids(no: &mut No) {
    no.id = novo_id();
    if let Some(r) = no.request.as_mut() {
        r.id = no.id.clone();
    }
    for filho in no.children.iter_mut().flatten() {
        renovar_ids(filho);
    }
}
// #endregion

// #region Testes
/// Onde soltar um nó arrastado em relação ao alvo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Posicao {
    Antes,
    Dentro,
    Depois,
}

// Põe o nó logo antes do irmão `id`, em qualquer nível; sem o irmão, recusa
fn inserir_antes(nos: &mut Vec<No>, id: &str, no: No) -> Result<(), No> {
    if let Some(i) = nos.iter().position(|n| n.id == id) {
        nos.insert(i, no);
        return Ok(());
    }
    let mut no = no;
    for irmao in nos.iter_mut() {
        if let Some(filhos) = irmao.children.as_mut() {
            match inserir_antes(filhos, id, no) {
                Ok(()) => return Ok(()),
                Err(devolvido) => no = devolvido,
            }
        }
    }
    Err(no)
}

// Move o nó `id` para antes, dentro ou depois de `alvo` (arrastar na árvore). Recusa: mover
// workspace, soltar em si mesmo ou num descendente, pasta/requisição fora de um workspace,
// e "dentro" de uma requisição. Nada muda quando recusa.
pub fn mover(nos: &mut Vec<No>, id: &str, alvo: &str, posicao: Posicao) -> Result<(), String> {
    if id == alvo {
        return Err("Solte em outro lugar: o item não vai para dentro dele mesmo.".into());
    }
    let origem = achar(nos, id).ok_or("O item arrastado não existe mais.")?;
    if origem.tipo == "workspace" {
        return Err("Workspaces não se movem: arraste as pastas e requisições de dentro.".into());
    }
    if caminho(nos, alvo).iter().any(|n| n.id == id) {
        return Err("Uma pasta não vai para dentro dela mesma nem de uma subpasta sua.".into());
    }
    let destino = achar(nos, alvo).ok_or("O destino não existe mais.")?;
    match posicao {
        Posicao::Dentro if destino.tipo == "request" => {
            return Err("Solte dentro de uma pasta ou de um workspace.".into());
        }
        Posicao::Antes | Posicao::Depois if destino.tipo == "workspace" => {
            return Err("Fora de um workspace não há lugar: solte dentro dele.".into());
        }
        _ => {}
    }
    let no = remover(nos, id).ok_or("O item arrastado não existe mais.")?;
    let colocado = match posicao {
        Posicao::Dentro => inserir(nos, alvo, no),
        Posicao::Antes => inserir_antes(nos, alvo, no),
        Posicao::Depois => inserir_depois(nos, alvo, no),
    };
    colocado.map_err(|_| "Não achou o destino.".to_string())
}

// Os números do Resumo do workspace: itens na raiz, pastas e requisições (em toda a árvore)
pub fn contar(no: &No) -> (usize, usize, usize) {
    fn andar(nos: &[No], pastas: &mut usize, reqs: &mut usize) {
        for n in nos {
            match n.tipo.as_str() {
                "folder" => *pastas += 1,
                "request" => *reqs += 1,
                _ => {}
            }
            andar(n.children.as_deref().unwrap_or_default(), pastas, reqs);
        }
    }
    let filhos = no.children.as_deref().unwrap_or_default();
    let (mut pastas, mut reqs) = (0, 0);
    andar(filhos, &mut pastas, &mut reqs);
    (filhos.len(), pastas, reqs)
}

// O pai do nó (None na raiz)
pub fn pai<'a>(nos: &'a [No], id: &str) -> Option<&'a No> {
    let trilha = caminho(nos, id);
    (trilha.len() >= 2).then(|| trilha[trilha.len() - 2])
}

// Troca o nó de lugar com o vizinho de cima (-1) ou de baixo (+1), na mesma lista
pub fn mover_irmao(nos: &mut Vec<No>, id: &str, passo: i32) -> Result<(), String> {
    fn lista_de<'a>(nos: &'a mut Vec<No>, id: &str) -> Option<&'a mut Vec<No>> {
        if nos.iter().any(|n| n.id == id) {
            return Some(nos);
        }
        nos.iter_mut()
            .filter_map(|n| n.children.as_mut())
            .find_map(|f| lista_de(f, id))
    }
    let lista = lista_de(nos, id).ok_or("O item não existe mais.")?;
    let i = lista
        .iter()
        .position(|n| n.id == id)
        .ok_or("O item não existe mais.")?;
    let j = i as i64 + passo as i64;
    if j < 0 || j >= lista.len() as i64 {
        return Err(if passo < 0 {
            "Já é o primeiro da lista."
        } else {
            "Já é o último da lista."
        }
        .into());
    }
    lista.swap(i, j as usize);
    Ok(())
}

/// O workspace de exemplo (como o "Gerar Template CRUD + Login" da versão anterior): ambientes
/// DEV e PROD, uma pasta com Bearer {{token_acesso}}, o login que guarda o token e o CRUD.
pub fn workspace_crud() -> No {
    let var = |k: &str, v: &str| Variavel {
        description: None,
        id: novo_id(),
        key: k.into(),
        value: v.into(),
        secret: false,
    };
    let ambiente = |nome: &str, base: &str| Ambiente {
        production: None,
        id: novo_id(),
        name: nome.into(),
        variables: vec![var("base_url", base), var("token_acesso", "")],
    };
    let rota = |nome: &str, metodo: &str, caminho: &str, corpo: &str| {
        let mut no = nova_requisicao(nome);
        if let Some(r) = no.request.as_mut() {
            r.method = metodo.into();
            r.url = format!("{{{{base_url}}}}{caminho}");
            r.auth.tipo = "inherit".into();
            if caminho.contains(":id") {
                r.params = vec![Par {
                    id: novo_id(),
                    key: "id".into(),
                    value: "1".into(),
                    enabled: true,
                }];
            }
            if corpo.is_empty() {
                r.body_type = "none".into();
            } else {
                r.body_type = "json".into();
                r.body = corpo.into();
            }
        }
        no
    };
    let mut login = rota(
        "Login",
        "POST",
        "/login",
        "{\n  \"usuario\": \"admin\",\n  \"senha\": \"{{senha}}\"\n}",
    );
    if let Some(r) = login.request.as_mut() {
        r.auth.tipo = "none".into();
        r.test_script = Some("espera status = 200\ntoken_acesso = json token -> ambiente".into());
    }
    let mut pasta = nova_pasta("API (CRUD)");
    if let Some(c) = pasta.folder_config.as_mut() {
        c.auth.tipo = "bearer".into();
        c.auth.token = Some("{{token_acesso}}".into());
    }
    pasta.children = Some(vec![
        rota("Listar", "GET", "/items", ""),
        rota("Buscar por id", "GET", "/items/:id", ""),
        rota(
            "Criar",
            "POST",
            "/items",
            "{\n  \"nome\": \"Item de exemplo\"\n}",
        ),
        rota(
            "Atualizar",
            "PUT",
            "/items/:id",
            "{\n  \"nome\": \"Item alterado\"\n}",
        ),
        rota("Excluir", "DELETE", "/items/:id", ""),
    ]);
    pasta.expanded = Some(true);
    let mut w = novo_workspace("Workspace de Exemplo (CRUD)");
    let dev = ambiente("DEV", "http://localhost:3000");
    if let Some(c) = w.workspace_config.as_mut() {
        c.active_environment_id = Some(dev.id.clone());
        c.environments = vec![dev, ambiente("PROD", "https://api.exemplo.com")];
    }
    w.children = Some(vec![login, pasta]);
    w.expanded = Some(true);
    w
}

#[cfg(test)]
mod testes {
    use super::*;

    // A cópia entra logo abaixo do original, não no fim da pasta
    #[test]
    fn mover_irmao_e_pai() {
        let mut w = novo_workspace("W");
        let (a, b) = (nova_requisicao("A"), nova_requisicao("B"));
        let (ia, ib, iw) = (a.id.clone(), b.id.clone(), w.id.clone());
        w.children = Some(vec![a, b]);
        let mut nos = vec![w];
        assert_eq!(pai(&nos, &ib).map(|n| n.id.clone()), Some(iw.clone()));
        assert!(pai(&nos, &iw).is_none());
        mover_irmao(&mut nos, &ib, -1).unwrap();
        assert_eq!(nos[0].children.as_ref().unwrap()[0].id, ib);
        assert!(mover_irmao(&mut nos, &ib, -1).is_err());
        assert!(mover_irmao(&mut nos, &ia, 1).is_err());
    }

    #[test]
    fn duplicar_fica_abaixo_do_original() {
        let mut nos = vec![nova_pasta("P")];
        for nome in ["A", "B", "C"] {
            let mut r = nova_pasta(nome);
            r.id = nome.into();
            nos[0].children.get_or_insert_with(Vec::new).push(r);
        }
        let copia = duplicar(&nos[0].children.as_ref().unwrap()[0]);
        assert!(inserir_depois(&mut nos, "A", copia).is_ok());
        let nomes: Vec<&str> = nos[0]
            .children
            .as_ref()
            .unwrap()
            .iter()
            .map(|n| n.name.as_str())
            .collect();
        assert_eq!(nomes, ["A", "A (cópia)", "B", "C"]);
    }

    const REACT: &str = r#"{
  "collection": [
    {
      "id": "w1", "name": "Meu workspace", "type": "workspace", "expanded": true,
      "workspaceConfig": {
        "environments": [{ "id": "e1", "name": "Dev", "variables": [{ "id": "v1", "key": "base_url", "value": "http://localhost:3000" }] }],
        "activeEnvironmentId": "e1",
        "history": [{ "id": "h1", "requestId": "r1", "requestName": "Login", "method": "POST", "url": "{{base_url}}/login", "timestamp": "2026-01-01T00:00:00Z", "status": 200 }]
      },
      "children": [
        {
          "id": "p1", "name": "Auth", "type": "folder",
          "folderConfig": { "auth": { "type": "bearer", "token": "{{token}}" }, "setupScript": "aurafetch.log(1)" },
          "children": [
            {
              "id": "r1", "name": "Login", "type": "request",
              "request": {
                "id": "r1", "name": "Login", "method": "POST", "url": "{{base_url}}/login",
                "auth": { "type": "inherit" },
                "headers": [{ "id": "a", "key": "Content-Type", "value": "application/json", "enabled": true }],
                "queryParams": [], "params": [], "body": "{\"u\":1}", "bodyType": "json", "formData": [],
                "binaryFile": null, "campoNovoDoReact": 42
              }
            }
          ]
        }
      ]
    }
  ],
  "globals": [{ "id": "g1", "key": "token", "value": "abc" }]
}"#;

    #[test]
    fn le_e_grava_o_json_do_react_sem_perder_nada() {
        let banco: Banco = serde_json::from_str(REACT).unwrap();
        let w = &banco.collection[0];
        assert_eq!(w.tipo, "workspace");
        let r = achar(&banco.collection, "r1")
            .unwrap()
            .request
            .as_ref()
            .unwrap();
        assert_eq!(
            (r.method.as_str(), r.auth.tipo.as_str()),
            ("POST", "inherit")
        );
        assert_eq!(r.extra["campoNovoDoReact"], 42);
        let ida: Value = serde_json::from_str(REACT).unwrap();
        let volta: Value = serde_json::to_value(&banco).unwrap();
        assert_eq!(ida, volta);
    }

    #[test]
    fn campos_faltando_tem_padrao() {
        let no: No =
            serde_json::from_str(r#"{"id":"x","type":"request","request":{"url":"http://a"}}"#)
                .unwrap();
        let r = no.request.unwrap();
        assert_eq!(r.url, "http://a");
        assert!(r.headers.len() == 1 || r.headers.is_empty());
    }

    #[test]
    fn arvore_acha_move_e_duplica() {
        let mut banco: Banco = serde_json::from_str(REACT).unwrap();
        let ids: Vec<&str> = caminho(&banco.collection, "r1")
            .iter()
            .map(|n| n.id.as_str())
            .collect();
        assert_eq!(ids, ["w1", "p1", "r1"]);
        let r = remover(&mut banco.collection, "r1").unwrap();
        assert!(achar(&banco.collection, "r1").is_none());
        let copia = duplicar(&r);
        assert_ne!(copia.id, r.id);
        assert_eq!(copia.request.as_ref().unwrap().id, copia.id);
        inserir(&mut banco.collection, "w1", r).unwrap();
        assert!(inserir(&mut banco.collection, "r1", copia).is_err());
        assert_eq!(caminho(&banco.collection, "r1").len(), 2);
    }

    // Arrastar: dentro de pasta, reordenar, e as recusas (pasta em si mesma, workspace)
    #[test]
    fn mover_na_arvore() {
        let no = |id: &str, tipo: &str, filhos: Option<Vec<No>>| No {
            id: id.into(),
            tipo: tipo.into(),
            children: filhos,
            ..Default::default()
        };
        let sub = no("s", "folder", Some(vec![]));
        let pasta = no("p", "folder", Some(vec![sub]));
        let w = no(
            "w",
            "workspace",
            Some(vec![
                no("a", "request", None),
                no("b", "request", None),
                pasta,
            ]),
        );
        let mut nos = vec![w];
        let ids = |nos: &[No], pai: &str| -> Vec<String> {
            achar(nos, pai)
                .unwrap()
                .children
                .as_ref()
                .unwrap()
                .iter()
                .map(|n| n.id.clone())
                .collect()
        };
        mover(&mut nos, "b", "a", Posicao::Antes).unwrap();
        assert_eq!(ids(&nos, "w"), ["b", "a", "p"]);
        mover(&mut nos, "b", "p", Posicao::Depois).unwrap();
        assert_eq!(ids(&nos, "w"), ["a", "p", "b"]);
        mover(&mut nos, "a", "s", Posicao::Dentro).unwrap();
        assert_eq!(ids(&nos, "s"), ["a"]);
        let antes = nos.clone();
        assert!(mover(&mut nos, "p", "s", Posicao::Dentro).is_err());
        assert!(mover(&mut nos, "p", "a", Posicao::Antes).is_err());
        assert!(mover(&mut nos, "p", "p", Posicao::Dentro).is_err());
        assert!(mover(&mut nos, "w", "p", Posicao::Dentro).is_err());
        assert!(mover(&mut nos, "b", "p", Posicao::Antes).is_ok());
        let antes2 = nos.clone();
        assert!(mover(&mut nos, "b", "a", Posicao::Dentro).is_err());
        assert!(mover(&mut nos, "b", "w", Posicao::Antes).is_err());
        assert_eq!(nos, antes2);
        assert_ne!(nos, antes);
        mover(&mut nos, "s", "w", Posicao::Dentro).unwrap();
        assert_eq!(ids(&nos, "w"), ["b", "p", "s"]);
    }
}
// #endregion
