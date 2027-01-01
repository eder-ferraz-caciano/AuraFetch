//! Do nó da coleção ao pedido pronto: variáveis `{{x}}` (pasta, ambiente, globais), path
//! params, query, headers e auth herdados das pastas, e o corpo de cada tipo. Igual ao React.

use base64::Engine;

use super::modelo::{Ambiente, Auth, Banco, No, Opcoes, Par, Requisicao, Variavel, caminho};

// #region Tipos
/// O pedido pronto para enviar.
#[derive(Debug, Clone, PartialEq)]
pub struct Pedido {
    pub metodo: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub corpo: Vec<u8>,
    /// Variáveis `{{x}}` que ficaram sem valor (para avisar no console).
    pub sem_valor: Vec<String>,
    /// Prazo, redirecionamentos, TLS e proxy (já com as variáveis aplicadas).
    pub opcoes: Opcoes,
    /// Os cookies do workspace (None: a requisição não usa cookies).
    pub cookies: Option<super::cookies::Pote>,
}

/// Onde procurar as variáveis: ambiente ativo, pastas (da mais funda para a raiz) e globais.
#[derive(Debug, Clone, Default)]
pub struct Escopo {
    pub pastas: Vec<Vec<Variavel>>,
    pub ambiente: Option<Ambiente>,
    pub globais: Vec<Variavel>,
}

/// Maior arquivo enviado (form-data ou binary), como no React.
pub const LIMITE_ARQUIVO: u64 = 50 * 1024 * 1024;
// #endregion

// #region Variáveis
// O escopo de variáveis do nó: as pastas do caminho, o ambiente ativo do workspace e as globais
pub fn escopo(banco: &Banco, id: &str) -> Escopo {
    let trilha = caminho(&banco.collection, id);
    let ambiente = ambiente_efetivo(banco, id).map(|(a, _)| a);
    // Em cada pasta (da mais funda para a raiz): os valores só do ambiente vencem os gerais
    let mut pastas = Vec::new();
    for no in trilha.iter().rev().filter(|n| n.tipo == "folder") {
        let Some(c) = no.folder_config.as_ref() else { continue };
        if let (Some(a), Some(sobre)) = (&ambiente, &c.environment_overrides)
            && let Some(o) = sobre.iter().find(|o| o.name == a.name || o.id == a.id)
            && !o.variables.is_empty()
        {
            pastas.push(o.variables.clone());
        }
        if let Some(v) = &c.variables {
            pastas.push(v.clone());
        }
    }
    Escopo {
        pastas,
        ambiente,
        globais: banco.globals.clone(),
    }
}

/// De onde veio o ambiente efetivo de um nó.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrigemAmbiente {
    Requisicao,
    Pasta,
    Workspace,
}

// O ambiente em que o nó roda: o escolhido na requisição, senão o padrão da pasta mais funda,
// senão o ativo do workspace (um id que não existe mais é ignorado)
pub fn ambiente_efetivo(banco: &Banco, id: &str) -> Option<(Ambiente, OrigemAmbiente)> {
    let trilha = caminho(&banco.collection, id);
    let workspace = trilha.first()?;
    let ambientes = &workspace.workspace_config.as_ref()?.environments;
    let achar = |eid: &Option<String>| {
        eid.as_deref()
            .filter(|e| !e.is_empty())
            .and_then(|e| ambientes.iter().find(|a| a.id == e))
            .cloned()
    };
    if let Some(a) = trilha
        .last()
        .and_then(|n| n.request.as_ref())
        .and_then(|r| achar(&r.environment_id))
    {
        return Some((a, OrigemAmbiente::Requisicao));
    }
    for no in trilha.iter().rev().filter(|n| n.tipo == "folder") {
        if let Some(a) = no.folder_config.as_ref().and_then(|c| achar(&c.environment_id)) {
            return Some((a, OrigemAmbiente::Pasta));
        }
    }
    ambiente_ativo(workspace).map(|a| (a, OrigemAmbiente::Workspace))
}

// O método muda dados (pede confirmação em produção)?
pub fn metodo_altera(metodo: &str) -> bool {
    // Só os seguros passam (GET, HEAD, OPTIONS, TRACE); qualquer outro (PURGE, MOVE...) pode mudar dados
    !matches!(metodo.trim().to_uppercase().as_str(), "GET" | "HEAD" | "OPTIONS" | "TRACE")
}

/// Uma variável que o nó enxerga: o valor (secreta: mascarado) e de onde vem.
#[derive(Debug, Clone, PartialEq)]
pub struct Visivel {
    pub chave: String,
    pub valor: String,
    pub origem: String,
    pub descricao: Option<String>,
}

// As variáveis que valem no nó, uma por chave, na precedência do envio (pasta > ambiente > global)
pub fn variaveis_visiveis(banco: &Banco, id: &str) -> Vec<Visivel> {
    let trilha = caminho(&banco.collection, id);
    let ambiente = ambiente_efetivo(banco, id).map(|(a, _)| a);
    let mut grupos: Vec<(String, Vec<Variavel>)> = Vec::new();
    for no in trilha.iter().rev().filter(|n| n.tipo == "folder") {
        let Some(c) = no.folder_config.as_ref() else { continue };
        if let (Some(a), Some(sobre)) = (&ambiente, &c.environment_overrides)
            && let Some(o) = sobre.iter().find(|o| o.name == a.name || o.id == a.id)
        {
            grupos.push((format!("pasta \"{}\" · só em {}", no.name, a.name), o.variables.clone()));
        }
        if let Some(v) = &c.variables {
            grupos.push((format!("pasta \"{}\"", no.name), v.clone()));
        }
    }
    if let Some(a) = &ambiente {
        grupos.push((format!("ambiente {}", a.name), a.variables.clone()));
    }
    grupos.push(("global".into(), banco.globals.clone()));
    let mut saida: Vec<Visivel> = Vec::new();
    for (origem, lista) in grupos {
        for v in lista {
            if v.key.is_empty() || saida.iter().any(|x| x.chave == v.key) {
                continue;
            }
            saida.push(Visivel {
                valor: if v.secret && !v.value.is_empty() { "••••••".into() } else { v.value.clone() },
                chave: v.key,
                origem: origem.clone(),
                descricao: v.description,
            });
        }
    }
    saida
}

// As variáveis usadas num texto, com o valor e a origem (as que faltam: "sem valor")
pub fn explicar_variaveis(banco: &Banco, id: &str, texto: &str) -> Vec<String> {
    let visiveis = variaveis_visiveis(banco, id);
    let mut vistas = Vec::new();
    let mut resto = texto;
    while let Some(i) = resto.find("{{") {
        let depois = &resto[i + 2..];
        let Some(f) = depois.find("}}") else { break };
        let chave = depois[..f].trim().to_string();
        resto = &depois[f + 2..];
        if chave.is_empty() || chave.starts_with('$') || chave.contains('{') || vistas.iter().any(|(c, _)| c == &chave) {
            continue;
        }
        let linha = match visiveis.iter().find(|v| v.chave == chave) {
            Some(v) => format!("{{{{{chave}}}}} = {} ({})", crate::compartilhado::texto::valor(&v.valor), v.origem),
            None => format!("{{{{{chave}}}}}: sem valor (defina no ambiente, na pasta ou nas globais)"),
        };
        vistas.push((chave, linha));
    }
    vistas.into_iter().map(|(_, l)| l).collect()
}

// O ambiente ativo de um workspace
pub fn ambiente_ativo(workspace: &No) -> Option<Ambiente> {
    let config = workspace.workspace_config.as_ref()?;
    let ativo = config.active_environment_id.as_deref()?;
    config.environments.iter().find(|a| a.id == ativo).cloned()
}

impl Escopo {
    // O valor da variável, como na versão anterior: pastas (da mais funda para a raiz), depois o
    // ambiente ativo do workspace, depois globais (global < workspace < pasta)
    pub fn valor(&self, chave: &str) -> Option<String> {
        let procurar = |lista: &[Variavel]| {
            lista
                .iter()
                .find(|v| v.key == chave)
                .map(|v| v.value.clone())
        };
        self.pastas
            .iter()
            .find_map(|p| procurar(p))
            .or_else(|| self.ambiente.as_ref().and_then(|a| procurar(&a.variables)))
            .or_else(|| procurar(&self.globais))
    }

    // Os valores das variáveis secretas (!chave), já resolvidos, para mascarar em tela e histórico
    pub fn segredos(&self) -> Vec<String> {
        self.pastas
            .iter()
            .flatten()
            .chain(self.ambiente.iter().flat_map(|a| a.variables.iter()))
            .chain(&self.globais)
            .filter(|v| v.secret && !v.value.is_empty())
            .map(|v| self.aplicar(&v.value))
            .collect()
    }

    // Troca os {{x}} pelo valor (até 5 voltas, para variável que aponta para variável)
    pub fn aplicar(&self, texto: &str) -> String {
        self.resolver(texto, 0)
    }

    // Troca os {{}} com o aninhamento casado: o de dentro primeiro, e o valor de uma variável
    // entra pronto (um "}" no fim dele não fecha o {{ de fora)
    fn resolver(&self, texto: &str, profundidade: usize) -> String {
        if profundidade > 5 || !texto.contains("{{") {
            return texto.to_string();
        }
        let b = texto.as_bytes();
        let mut saida = String::with_capacity(texto.len());
        let mut i = 0;
        let mut copiado = 0;
        while i + 1 < b.len() {
            if !(b[i] == b'{' && b[i + 1] == b'{') {
                i += 1;
                continue;
            }
            // O "}}" que fecha este "{{", contando os de dentro
            let mut nivel = 1;
            let mut j = i + 2;
            let mut fim = None;
            while j + 1 < b.len() {
                if b[j] == b'{' && b[j + 1] == b'{' {
                    nivel += 1;
                    j += 2;
                } else if b[j] == b'}' && b[j + 1] == b'}' {
                    nivel -= 1;
                    if nivel == 0 {
                        fim = Some(j);
                        break;
                    }
                    j += 2;
                } else {
                    j += 1;
                }
            }
            let Some(fim) = fim else { break };
            let dentro = self.resolver(&texto[i + 2..fim], profundidade + 1);
            let chave = dentro.trim();
            let achado = match chave.strip_prefix('$') {
                // Com variável sem valor dentro, a dinâmica não roda (fica o aviso de "sem valor")
                Some(_) if chave.contains("{{") => None,
                Some(dinamica) => valor_dinamico(dinamica),
                None if chave.contains(['{', '}', '\n']) || chave.is_empty() => None,
                None => self.valor(chave).map(|v| self.resolver(&v, profundidade + 1)),
            };
            saida.push_str(&texto[copiado..i]);
            match achado {
                Some(v) => saida.push_str(&v),
                None => {
                    saida.push_str("{{");
                    saida.push_str(&dentro);
                    saida.push_str("}}");
                }
            }
            i = fim + 2;
            copiado = i;
        }
        saida.push_str(&texto[copiado..]);
        saida
    }
}

// A URL com as variáveis: na query, o "#" e o espaço que vieram de um valor são codificados
// (senão o "#" viraria o fim da URL)
fn url_resolvida(escopo: &Escopo, bruta: &str) -> String {
    let Some((base, resto)) = bruta.split_once('?') else {
        return escopo.aplicar(bruta);
    };
    let (query, fragmento) = match resto.split_once('#') {
        Some((q, f)) => (q, Some(f)),
        None => (resto, None),
    };
    let query = escopo.aplicar(query).replace('#', "%23").replace(' ', "%20");
    let mut url = format!("{}?{query}", escopo.aplicar(base));
    if let Some(f) = fragmento {
        url.push('#');
        url.push_str(&escopo.aplicar(f));
    }
    url
}

// As variáveis dinâmicas (o que os scripts da versão anterior faziam): $timestamp, $isoTimestamp,
// $uuid ($guid), $randomInt, $randomEmail, $randomBoolean, $sha256 x, $sha1 x, $md5 x, $base64 x, $hmacSha256 chave|texto
pub fn valor_dinamico(texto: &str) -> Option<String> {
    use base64::Engine;
    use hmac::Mac;
    use sha2::Digest;
    let (nome, argumento) = match texto.split_once(' ') {
        Some((n, a)) => (n, Some(a.trim())),
        None => (texto.trim(), None),
    };
    let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
    Some(match (nome, argumento) {
        ("timestamp", None) => chrono::Utc::now().timestamp().to_string(),
        ("timestampMs", None) => chrono::Utc::now().timestamp_millis().to_string(),
        ("isoTimestamp", None) => chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
        ("uuid" | "guid" | "randomUUID", None) => uuid::Uuid::new_v4().to_string(),
        ("randomEmail", None) => format!("usuario{}@exemplo.test", uuid::Uuid::new_v4().as_u128() % 100000),
        ("randomBoolean", None) => (uuid::Uuid::new_v4().as_u128() % 2 == 0).to_string(),
        ("randomInt", None) => (uuid::Uuid::new_v4().as_u128() % 1001).to_string(),
        ("sha256", Some(a)) => hex(&sha2::Sha256::digest(a.as_bytes())),
        ("sha1", Some(a)) => hex(&sha1::Sha1::digest(a.as_bytes())),
        ("md5", Some(a)) => hex(&md5::Md5::digest(a.as_bytes())),
        ("base64", Some(a)) => base64::engine::general_purpose::STANDARD.encode(a),
        ("hmacSha256", Some(a)) => {
            let (chave, msg) = a.split_once('|')?;
            let mut mac = hmac::Hmac::<sha2::Sha256>::new_from_slice(chave.as_bytes()).ok()?;
            mac.update(msg.as_bytes());
            hex(&mac.finalize().into_bytes())
        }
        _ => return None,
    })
}

// Troca cada segredo (cru ou codificado para URL) por •••• (os maiores primeiro)
pub fn mascarar(texto: &str, segredos: &[String]) -> String {
    let mut lista: Vec<String> = segredos
        .iter()
        .filter(|s| s.chars().count() >= 3)
        .flat_map(|s| [s.clone(), codificar(s), codificar_form(s)])
        .collect();
    lista.sort_by_key(|s| std::cmp::Reverse(s.len()));
    lista.dedup();
    let mut saida = texto.to_string();
    for s in lista {
        saida = saida.replace(&s, "••••");
    }
    saida
}

// Os segredos de um envio: variáveis secretas e os valores da auth (token, senha, API key)
pub fn segredos_do_envio(banco: &Banco, id: &str, r: &Requisicao) -> Vec<String> {
    let escopo = escopo(banco, id);
    let auth = if r.auth.tipo == "inherit" { auth_efetiva(banco, id) } else { r.auth.clone() };
    let mut lista = escopo.segredos();
    for v in [&auth.token, &auth.password, &auth.api_key_value].into_iter().flatten() {
        if !v.trim().is_empty() {
            lista.push(escopo.aplicar(v.trim()));
        }
    }
    if let Some(o) = &auth.oauth2_config {
        for v in [&o.access_token, &o.client_secret] {
            if !v.trim().is_empty() {
                lista.push(escopo.aplicar(v.trim()));
            }
        }
    }
    lista
}

// Os nomes {{x}} que sobraram num texto já resolvido
pub fn sem_valor(texto: &str) -> Vec<String> {
    let mut nomes = Vec::new();
    let mut resto = texto;
    while let Some(inicio) = resto.find("{{") {
        let depois = &resto[inicio + 2..];
        let Some(fim) = depois.find("}}") else { break };
        // Aninhado ({{$base64 {{x}}}}): o nome é o do {{ mais de dentro
        if let Some(dentro) = depois[..fim].rfind("{{") {
            resto = &depois[dentro..];
            continue;
        }
        let nome = depois[..fim].trim().to_string();
        if !nome.is_empty() && !nome.starts_with('$') && !nomes.contains(&nome) {
            nomes.push(nome);
        }
        resto = &depois[fim + 2..];
    }
    nomes
}
// #endregion

// #region Herança
// A auth que vale para o nó: a dele, ou (com inherit) a da pasta mais funda que define uma
pub fn auth_efetiva(banco: &Banco, id: &str) -> Auth {
    let trilha = caminho(&banco.collection, id);
    let mut herdada = Auth::default();
    for no in &trilha {
        if no.id == id {
            if let Some(r) = &no.request {
                return if r.auth.tipo == "inherit" {
                    herdada
                } else {
                    r.auth.clone()
                };
            }
            return no
                .folder_config
                .as_ref()
                .map_or(herdada, |c| c.auth.clone());
        }
        if let Some(c) = &no.folder_config {
            if c.auth.tipo != "none" && c.auth.tipo != "inherit" {
                herdada = c.auth.clone();
            }
        }
    }
    herdada
}

// A auth que as pastas acima do nó passam para ele
pub fn auth_herdada(banco: &Banco, id: &str) -> Auth {
    let mut herdada = Auth::default();
    for no in caminho(&banco.collection, id).iter().filter(|n| n.id != id) {
        if let Some(c) = &no.folder_config {
            if c.auth.tipo != "none" && c.auth.tipo != "inherit" {
                herdada = c.auth.clone();
            }
        }
    }
    herdada
}

// Os headers das pastas do caminho, da raiz para dentro
pub fn headers_herdados(banco: &Banco, id: &str) -> Vec<Par> {
    caminho(&banco.collection, id)
        .iter()
        .filter(|n| n.id != id || n.tipo == "folder")
        .filter_map(|n| n.folder_config.as_ref().and_then(|c| c.headers.clone()))
        .flatten()
        .collect()
}
// #endregion

// #region Montagem
// Monta o pedido de uma requisição da coleção
pub fn montar(banco: &Banco, id: &str, requisicao: &Requisicao) -> Result<Pedido, String> {
    let escopo = escopo(banco, id);
    // A auth da requisição em edição; com inherit, a da pasta
    let auth = if requisicao.auth.tipo == "inherit" {
        auth_herdada(banco, id)
    } else {
        requisicao.auth.clone()
    };
    let herdados = headers_herdados(banco, id);
    montar_com(requisicao, &escopo, &auth, &herdados)
}

// Monta o pedido com escopo, auth e headers já resolvidos (os scripts também usam)
pub fn montar_com(
    r: &Requisicao,
    escopo: &Escopo,
    auth: &Auth,
    herdados: &[Par],
) -> Result<Pedido, String> {
    let v = |t: &str| escopo.aplicar(t);
    let mut url = url_resolvida(escopo, r.url.trim());
    for p in r
        .params
        .iter()
        .filter(|p| p.enabled && !p.key.trim().is_empty())
    {
        let chave = p.key.trim();
        let valor = v(p.value.trim());
        url = url
            .replace(&format!(":{chave}"), &valor)
            .replace(&format!("{{{chave}}}"), &valor);
    }
    // A URL e a query andam espelhadas: só soma o que não está na URL (dado antigo ou importado)
    let na_url: Vec<(String, String)> = super::pares::query_da_url(&r.url)
        .into_iter()
        .map(|(_, k, v)| (k, v))
        .collect();
    let query: Vec<String> = r
        .query_params
        .iter()
        .filter(|q| q.enabled && !q.key.trim().is_empty())
        .filter(|q| !na_url.iter().any(|(k, v)| *k == q.key && *v == q.value))
        .map(|q| {
            format!(
                "{}={}",
                codificar(&v(q.key.trim())),
                codificar(&v(q.value.trim()))
            )
        })
        .collect();
    juntar_query(&mut url, &query);

    let mut headers: Vec<(String, String)> = Vec::new();
    for h in herdados.iter().chain(&r.headers) {
        if h.enabled && !h.key.trim().is_empty() && !h.value.trim().is_empty() {
            definir(&mut headers, &v(h.key.trim()), &v(h.value.trim()));
        }
    }
    aplicar_auth(auth, &v, &mut headers, &mut url);

    let metodo = r.method.to_uppercase();
    if !METODOS_HTTP.contains(&metodo.as_str()) {
        return Err(format!(
            "Método {} não suportado: escolha GET, POST, PUT, PATCH, DELETE, HEAD ou OPTIONS.",
            crate::compartilhado::texto::valor(&metodo)
        ));
    }
    let corpo = if matches!(metodo.as_str(), "POST" | "PUT" | "PATCH" | "DELETE") {
        corpo(r, &v, &mut headers)?
    } else {
        Vec::new()
    };

    if url.is_empty() {
        return Err(
            "A URL está vazia: digite o endereço, como https://api.exemplo.com/users.".into(),
        );
    }
    // Só a query (?q=1) sem endereço: a URL está vazia
    if url.starts_with('?') || url.starts_with('#') {
        return Err(
            "A URL está vazia: digite o endereço, como https://api.exemplo.com/users.".into(),
        );
    }
    if !url.contains("://") {
        return Err(if url.starts_with("{{") {
            // Só o nome da variável ({{x}}), não o resto da URL
            let nome = url.find("}}").map_or(url.as_str(), |fim| &url[..fim + 2]);
            format!(
                "A variável {} não tem valor: escolha um ambiente ativo ou defina-a.",
                crate::compartilhado::texto::valor(nome)
            )
        } else {
            format!(
                "A URL {} não começa com http:// ou https://.",
                crate::compartilhado::texto::valor(&url)
            )
        });
    }
    // Porta fora de 1..65535 (http://h:99999): mensagem própria, não "URL inválida"
    let autoridade = url
        .split_once("://")
        .map_or("", |(_, r)| r.split(['/', '?', '#']).next().unwrap_or(""));
    let hospedeiro = autoridade.rsplit_once('@').map_or(autoridade, |(_, h)| h);
    // IPv6 sem porta ([::1]) não conta: a porta vem depois do "]"
    if let Some((_, porta)) = hospedeiro.rsplit_once(':').filter(|(h, _)| !h.contains('[') || h.ends_with(']'))
        && !porta.is_empty()
        && porta.chars().all(|c| c.is_ascii_digit())
        && porta.parse::<u32>().map_or(true, |n| n == 0 || n > 65535)
    {
        return Err(format!(
            "A porta {} não existe: use um número de 1 a 65535.",
            crate::compartilhado::texto::valor(porta)
        ));
    }
    // Content-Type só vai quando há corpo (o GET sem corpo não declara tipo)
    if corpo.is_empty() {
        headers.retain(|(k, _)| !k.eq_ignore_ascii_case("content-type"));
    }
    credenciais_da_url(&mut url, &mut headers);
    validar_headers(&headers)?;
    let mut faltando = sem_valor(&url);
    for (k, valor) in &headers {
        faltando.extend(sem_valor(k).into_iter().chain(sem_valor(valor)));
    }
    // O corpo de texto também (o binário não se lê como variável)
    if r.body_type != "binary"
        && let Ok(texto) = std::str::from_utf8(&corpo)
    {
        faltando.extend(sem_valor(texto));
    }
    faltando.sort();
    faltando.dedup();
    // Variável que tem valor mas não se resolve: forma um ciclo (a -> b -> a)
    if let Some(nome) = faltando.iter().find(|n| escopo.valor(n).is_some()) {
        return Err(format!(
            "A variável {} forma um ciclo com outra variável (ou com ela mesma): troque um dos valores por um texto.",
            crate::compartilhado::texto::valor(&format!("{{{{{nome}}}}}"))
        ));
    }
    Ok(Pedido {
        metodo,
        url,
        headers,
        corpo,
        sem_valor: faltando,
        opcoes: Opcoes {
            proxy: r.options.proxy.as_deref().map(|p| v(p.trim())),
            ..r.options.clone()
        },
        cookies: None,
    })
}

// usuário:senha@ na URL vira auth Basic (se a requisição não tiver outra) e sai da URL
fn credenciais_da_url(url: &mut String, headers: &mut Vec<(String, String)>) {
    let Some((esquema, resto)) = url.split_once("://") else {
        return;
    };
    let fim_host = resto.find(['/', '?', '#']).unwrap_or(resto.len());
    let Some(arroba) = resto[..fim_host].rfind('@') else {
        return;
    };
    let credencial = &resto[..arroba];
    let (usuario, senha) = credencial.split_once(':').unwrap_or((credencial, ""));
    let decodificar = |t: &str| {
        let mut bytes = Vec::new();
        let b = t.as_bytes();
        let mut i = 0;
        while i < b.len() {
            if b[i] == b'%' && i + 2 < b.len() {
                if let Some(x) = std::str::from_utf8(&b[i + 1..i + 3])
                    .ok()
                    .and_then(|h| u8::from_str_radix(h, 16).ok())
                {
                    bytes.push(x);
                    i += 3;
                    continue;
                }
            }
            bytes.push(b[i]);
            i += 1;
        }
        String::from_utf8_lossy(&bytes).into_owned()
    };
    if !headers
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("authorization"))
    {
        use base64::Engine;
        let par = format!("{}:{}", decodificar(usuario), decodificar(senha));
        headers.push((
            "Authorization".into(),
            format!(
                "Basic {}",
                base64::engine::general_purpose::STANDARD.encode(par)
            ),
        ));
    }
    *url = format!("{esquema}://{}", &resto[arroba + 1..]);
}

/// Os métodos HTTP que o AuraFetch envia (o WS vai pelo WebSocket).
pub const METODOS_HTTP: [&str; 7] = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];

// Confere nome e valor de cada header: HTTP só aceita ASCII visível (e espaço/tab no valor)
pub fn validar_headers(headers: &[(String, String)]) -> Result<(), String> {
    for (nome, valor) in headers {
        let origem = if nome.eq_ignore_ascii_case("authorization") {
            "O header Authorization (montado pela Auth)".to_string()
        } else {
            format!("O header \"{}\"", crate::compartilhado::texto::valor(nome))
        };
        if let Some(c) = nome
            .chars()
            .find(|c| !(c.is_ascii_graphic() && !"()<>@,;:\\\"/[]?={}".contains(*c)))
        {
            return Err(format!(
                "{origem} tem um caractere inválido no nome ({}). Use só letras sem acento, números e - _ .",
                mostrar_caractere(c)
            ));
        }
        if let Some(c) = valor
            .chars()
            .find(|c| !(c.is_ascii_graphic() || *c == ' ' || *c == '\t'))
        {
            return Err(format!(
                "{origem} tem um caractere fora do ASCII no valor ({}). HTTP não aceita acento ou emoji em header: tire o caractere ou codifique o valor (por exemplo, com %XX ou Base64).",
                mostrar_caractere(c)
            ));
        }
    }
    Ok(())
}

// Um caractere para a mensagem (invisível vira U+XXXX)
fn mostrar_caractere(c: char) -> String {
    if c.is_control()
        || c.is_whitespace()
        || matches!(c as u32, 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x2069 | 0xFEFF)
    {
        format!("U+{:04X}", c as u32)
    } else {
        format!("\"{c}\"")
    }
}

// Põe a autenticação nos headers (ou na query, para API key em query)
fn aplicar_auth(
    auth: &Auth,
    v: &dyn Fn(&str) -> String,
    headers: &mut Vec<(String, String)>,
    url: &mut String,
) {
    let texto = |o: &Option<String>| o.as_deref().unwrap_or("").to_string();
    match auth.tipo.as_str() {
        "bearer" if !texto(&auth.token).is_empty() => {
            definir(
                headers,
                "Authorization",
                &format!("Bearer {}", v(&texto(&auth.token))),
            );
        }
        "oauth2" => {
            if let Some(t) = auth
                .oauth2_config
                .as_ref()
                .map(|c| c.access_token.clone())
                .filter(|t| !t.is_empty())
            {
                definir(headers, "Authorization", &format!("Bearer {}", v(&t)));
            }
        }
        "basic" if !texto(&auth.username).is_empty() => {
            let par = format!(
                "{}:{}",
                v(&texto(&auth.username)),
                v(&texto(&auth.password))
            );
            let b64 = base64::engine::general_purpose::STANDARD.encode(par);
            definir(headers, "Authorization", &format!("Basic {b64}"));
        }
        "apikey"
            if !texto(&auth.api_key_key).is_empty() && !texto(&auth.api_key_value).is_empty() =>
        {
            let (chave, valor) = (v(&texto(&auth.api_key_key)), v(&texto(&auth.api_key_value)));
            if auth.api_key_in.as_deref() != Some("query") {
                definir(headers, &chave, &valor);
            } else {
                juntar_query(
                    url,
                    &[format!("{}={}", codificar(&chave), codificar(&valor))],
                );
            }
        }
        _ => {}
    }
}

// O corpo de cada tipo, com o Content-Type quando o usuário não pôs um
// Avisos que não impedem o envio: corpo JSON inválido e linha de header sem ":"
pub fn avisos(r: &Requisicao, pedido: &Pedido) -> Vec<String> {
    let mut lista = Vec::new();
    let json = pedido
        .headers
        .iter()
        .any(|(k, v)| k.eq_ignore_ascii_case("content-type") && v.contains("json"));
    if r.body_type == "json"
        && json
        && !pedido.corpo.is_empty()
        && let Err(e) = serde_json::from_slice::<serde_json::Value>(&pedido.corpo)
    {
        lista.push(format!(
            "O corpo não é um JSON válido (linha {}, coluna {}); vai assim mesmo.",
            e.line(),
            e.column().max(1)
        ));
    }
    for p in r.params.iter().filter(|p| p.enabled && !p.key.trim().is_empty()) {
        if p.value.trim().is_empty() {
            lista.push(format!(
                "O parâmetro de caminho :{} está vazio: o trecho dele sai vazio na URL.",
                p.key.trim()
            ));
        }
    }
    for h in r.headers.iter().filter(|h| h.enabled) {
        if !h.key.trim().is_empty() && h.value.trim().is_empty() {
            lista.push(format!(
                "A linha de header {} não tem \":\" (nome: valor) e foi ignorada.",
                crate::compartilhado::texto::valor(h.key.trim())
            ));
        }
    }
    lista
}

fn corpo(
    r: &Requisicao,
    v: &dyn Fn(&str) -> String,
    headers: &mut Vec<(String, String)>,
) -> Result<Vec<u8>, String> {
    let ativos = || {
        r.form_data
            .iter()
            .filter(|f| f.enabled && !f.key.is_empty())
    };
    Ok(match r.body_type.as_str() {
        "json" if !r.body.is_empty() => {
            padrao(headers, "application/json");
            v(&r.body).into_bytes()
        }
        "text" | "xml" if !r.body.is_empty() => {
            padrao(
                headers,
                if r.body_type == "xml" {
                    "application/xml"
                } else {
                    "text/plain; charset=utf-8"
                },
            );
            v(&r.body).into_bytes()
        }
        "graphql" if r.graphql_query.as_deref().is_some_and(|q| !q.is_empty()) => {
            let variaveis = match r
                .graphql_variables
                .as_deref()
                .map(str::trim)
                .filter(|t| !t.is_empty())
            {
                Some(t) => serde_json::from_str::<serde_json::Value>(&v(t)).map_err(|e| {
                    format!(
                        "As variáveis do GraphQL não são JSON válido (linha {}, coluna {}).",
                        e.line(),
                        e.column().max(1)
                    )
                })?,
                None => serde_json::json!({}),
            };
            // A especificação do GraphQL pede um objeto (nome → valor)
            if !variaveis.is_object() {
                return Err(
                    "As variáveis do GraphQL precisam ser um objeto JSON, como {\"id\": 1}.".into(),
                );
            }
            padrao(headers, "application/json");
            serde_json::json!({ "query": v(r.graphql_query.as_deref().unwrap_or("")), "variables": variaveis })
                .to_string()
                .into_bytes()
        }
        "urlencoded" => {
            padrao(headers, "application/x-www-form-urlencoded");
            ativos()
                .map(|f| {
                    format!(
                        "{}={}",
                        codificar_form(&v(&f.key)),
                        codificar_form(&v(&f.value))
                    )
                })
                .collect::<Vec<_>>()
                .join("&")
                .into_bytes()
        }
        "binary" => match &r.binary_file {
            Some(a) if !a.path.is_empty() => {
                // O tipo pela extensão (foto.png → image/png); sem extensão, octet-stream
                padrao(headers, super::mime::por_nome(&a.name));
                ler_arquivo(&a.path, &a.name)?
            }
            _ => return Err("Escolha o arquivo do corpo binário.".into()),
        },
        "form-data" => {
            let fronteira = format!("----AuraFetch{}", uuid::Uuid::new_v4().simple());
            let mut saida = Vec::new();
            for f in ativos() {
                let chave = nome_de_parte(&v(&f.key));
                saida.extend(format!("--{fronteira}\r\n").into_bytes());
                if f.tipo == "file" {
                    let Some(info) = f.file_info.as_ref().filter(|i| !i.path.is_empty()) else {
                        return Err(format!(
                            "Escolha o arquivo do campo {}.",
                            crate::compartilhado::texto::valor(&f.key)
                        ));
                    };
                    // Coleções já gravadas podem ter o caminho inteiro no nome
                    let nome = crate::compartilhado::arquivo::nome_do_arquivo(&info.name);
                    saida.extend(
                        format!(
                            "Content-Disposition: form-data; name=\"{chave}\"; filename=\"{}\"\r\nContent-Type: {}\r\n\r\n",
                            nome_de_parte(nome),
                            super::mime::por_nome(nome)
                        )
                        .into_bytes(),
                    );
                    saida.extend(ler_arquivo(&info.path, &info.name)?);
                } else {
                    saida.extend(
                        format!(
                            "Content-Disposition: form-data; name=\"{chave}\"\r\n\r\n{}",
                            v(&f.value)
                        )
                        .into_bytes(),
                    );
                }
                saida.extend(b"\r\n");
            }
            saida.extend(format!("--{fronteira}--\r\n").into_bytes());
            headers.retain(|(k, _)| !k.eq_ignore_ascii_case("content-type"));
            headers.push((
                "Content-Type".into(),
                format!("multipart/form-data; boundary={fronteira}"),
            ));
            saida
        }
        _ => Vec::new(),
    })
}
// #endregion

// #region Auxiliares
// Nome de campo ou de arquivo no Content-Disposition: aspas e quebras de linha escapadas
// (como os navegadores), para um nome não abrir outra parte
fn nome_de_parte(nome: &str) -> String {
    nome.replace('"', "%22")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
}

// Define o header (troca o valor de um com o mesmo nome, sem diferenciar maiúsculas)
fn definir(headers: &mut Vec<(String, String)>, chave: &str, valor: &str) {
    match headers
        .iter_mut()
        .find(|(k, _)| k.eq_ignore_ascii_case(chave))
    {
        Some(h) => h.1 = valor.to_string(),
        None => headers.push((chave.to_string(), valor.to_string())),
    }
}

// Põe o Content-Type só se ainda não há um
fn padrao(headers: &mut Vec<(String, String)>, tipo: &str) {
    if !headers
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("content-type"))
    {
        headers.push(("Content-Type".into(), tipo.into()));
    }
}

// Junta partes de query na URL (com ? ou &)
fn juntar_query(url: &mut String, partes: &[String]) {
    if partes.is_empty() {
        return;
    }
    url.push(if url.contains('?') { '&' } else { '?' });
    url.push_str(&partes.join("&"));
}

// encodeURIComponent
pub fn codificar(texto: &str) -> String {
    let mut saida = String::new();
    for b in texto.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            saida.push(b as char);
        } else {
            saida.push_str(&format!("%{b:02X}"));
        }
    }
    saida
}

// Codificação de formulário (espaço vira +)
pub fn codificar_form(texto: &str) -> String {
    codificar(texto).replace("%20", "+")
}

// Lê um arquivo para enviar, com o limite de 50 MB
fn ler_arquivo(caminho: &str, nome: &str) -> Result<Vec<u8>, String> {
    use crate::compartilhado::arquivo;
    let nome = arquivo::nome_para_mensagem(nome, caminho);
    let tamanho = arquivo::conferir_arquivo(caminho)
        .map_err(|e| format!("Não li o arquivo {nome}: {e}."))?
        .len();
    if tamanho > LIMITE_ARQUIVO {
        return Err(format!(
            "O arquivo {nome} tem {} MB; o limite é 50 MB.",
            tamanho / 1024 / 1024
        ));
    }
    std::fs::read(caminho).map_err(|e| format!("Não li o arquivo {nome}: {}.", arquivo::erro(&e)))
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn baixos_do_qa_r11() {
        let escopo = Escopo {
            pastas: vec![vec![Variavel { description: None,
                id: "p".into(),
                key: "rota".into(),
                value: "echo".into(),
                secret: false,
            }]],
            ambiente: Some(Ambiente { production: None,
                id: "a".into(),
                name: "A".into(),
                variables: vec![Variavel { description: None,
                    id: "e".into(),
                    key: "rota".into(),
                    value: "env".into(),
                    secret: false,
                }],
            }),
            globais: vec![],
        };
        assert_eq!(
            escopo.aplicar("/{{rota}}"),
            "/echo",
            "a pasta vence o ambiente (global < workspace < pasta), como na versão anterior"
        );
        let mut r = Requisicao {
            url: "http://eu:s%40nha@h/x".into(),
            method: "GET".into(),
            ..Default::default()
        };
        r.headers = vec![Par {
            id: "1".into(),
            key: "Content-Type".into(),
            value: "application/json".into(),
            enabled: true,
        }];
        let p = montar_com(&r, &Escopo::default(), &Auth::default(), &[]).unwrap();
        assert_eq!(p.url, "http://h/x");
        assert!(
            p.headers.iter().all(|(k, _)| k != "Content-Type"),
            "GET sem corpo não leva Content-Type"
        );
        assert_eq!(
            p.headers
                .iter()
                .find(|(k, _)| k == "Authorization")
                .unwrap()
                .1,
            "Basic ZXU6c0BuaGE="
        );
        r.method = "POST".into();
        r.body_type = "xml".into();
        r.body = "<a/>".into();
        r.headers.clear();
        let p = montar_com(&r, &Escopo::default(), &Auth::default(), &[]).unwrap();
        assert_eq!(p.corpo, b"<a/>");
        assert!(
            p.headers
                .iter()
                .any(|(k, v)| k == "Content-Type" && v == "application/xml")
        );
    }

    #[test]
    fn metodo_fora_da_lista_e_recusado() {
        let mut r = Requisicao {
            url: "http://h".into(),
            method: "FOO".into(),
            ..Default::default()
        };
        let e = montar_com(&r, &Escopo::default(), &Auth::default(), &[]).unwrap_err();
        assert!(
            e.starts_with("Método \"FOO\" não suportado")
                || e.starts_with("Método FOO não suportado"),
            "{e}"
        );
        r.method = "HEAD".into();
        assert!(montar_com(&r, &Escopo::default(), &Auth::default(), &[]).is_ok());
        r.method = "POST".into();
        r.body_type = "binary".into();
        let e = montar_com(&r, &Escopo::default(), &Auth::default(), &[]).unwrap_err();
        assert!(
            !e.contains("No such") && !e.contains("Is a directory"),
            "{e}"
        );
    }

    #[test]
    fn headers_com_acento_dao_erro_claro() {
        let e = validar_headers(&[("X-Acento".into(), "ção".into())]).unwrap_err();
        assert!(
            e.starts_with("O header \"X-Acento\" tem um caractere fora do ASCII no valor (\"ç\")"),
            "{e}"
        );
        let e = validar_headers(&[("Authorization".into(), "Bearer tok ção".into())]).unwrap_err();
        assert!(
            e.starts_with("O header Authorization (montado pela Auth)"),
            "{e}"
        );
        let e = validar_headers(&[("Nome Ruim".into(), "x".into())]).unwrap_err();
        assert!(e.contains("caractere inválido no nome (U+0020)"), "{e}");
        assert!(validar_headers(&[("X-Ok".into(), "a b\tc".into())]).is_ok());
        let mut r = Requisicao {
            url: String::new(),
            method: "GET".into(),
            ..Default::default()
        };
        assert!(
            montar_com(&r, &Escopo::default(), &Auth::default(), &[])
                .unwrap_err()
                .starts_with("A URL está vazia")
        );
        r.url = "http://h".into();
        assert!(montar_com(&r, &Escopo::default(), &Auth::default(), &[]).is_ok());
    }
    use crate::modulos::http::modelo::*;

    // Workspace com ambiente (base_url, token), pasta com bearer e variável, requisição
    fn banco() -> Banco {
        let mut w = novo_workspace("W");
        let amb = &mut w.workspace_config.as_mut().unwrap().environments[0];
        amb.variables = vec![
            Variavel { description: None,
                id: "1".into(),
                key: "base_url".into(),
                value: "http://h:1".into(),
                secret: false,
            },
            Variavel { description: None,
                id: "2".into(),
                key: "token".into(),
                value: "{{segredo}}".into(),
                secret: false,
            },
        ];
        let mut pasta = nova_pasta("P");
        let c = pasta.folder_config.as_mut().unwrap();
        c.auth = Auth {
            tipo: "bearer".into(),
            token: Some("{{token}}".into()),
            ..Auth::default()
        };
        c.variables = Some(vec![Variavel { description: None,
            id: "3".into(),
            key: "id".into(),
            value: "7".into(),
            secret: false,
        }]);
        c.headers = Some(vec![par("X-Pasta", "sim")]);
        let mut req = nova_requisicao("R");
        req.id = "r".into();
        let r = req.request.as_mut().unwrap();
        r.url = "{{base_url}}/users/:id".into();
        r.params = vec![par("id", "{{id}}")];
        r.query_params = vec![par("q", "a b&c")];
        pasta.children = Some(vec![req]);
        w.children = Some(vec![pasta]);
        Banco {
            collection: vec![w],
            globals: vec![Variavel { description: None,
                id: "g".into(),
                key: "segredo".into(),
                value: "xyz".into(),
                secret: false,
            }],
        }
    }

    // A mensagem traz só o nome da variável, não o resto da URL
    #[test]
    fn variavel_sem_valor_so_o_nome() {
        let mut r = Requisicao::default();
        r.url = "{{naoexiste}}/x".into();
        let erro = montar_com(&r, &Escopo::default(), &Auth::default(), &[]).unwrap_err();
        assert!(
            erro.contains("{{naoexiste}}") && !erro.contains("/x"),
            "{erro}"
        );
    }

    // JSON inválido e header sem ":" avisam (sem impedir o envio)
    #[test]
    fn porta_invalida_e_ciclo() {
        let mut r = Requisicao::default();
        r.method = "GET".into();
        r.url = "http://h:99999/x".into();
        let erro = montar_com(&r, &Escopo::default(), &Auth::default(), &[]).unwrap_err();
        assert!(erro.starts_with("A porta \"99999\" não existe") || erro.starts_with("A porta 99999 não existe"), "{erro}");
        r.url = "http://[::1]/x".into();
        assert!(montar_com(&r, &Escopo::default(), &Auth::default(), &[]).is_ok());
        r.url = "http://u:p@h:8080/x".into();
        assert!(montar_com(&r, &Escopo::default(), &Auth::default(), &[]).is_ok());
        let var = |k: &str, v: &str| Variavel { key: k.into(), value: v.into(), ..Default::default() };
        let e = Escopo { globais: vec![var("a", "{{b}}"), var("b", "{{a}}")], ..Default::default() };
        r.url = "http://h/{{a}}".into();
        let erro = montar_com(&r, &e, &Auth::default(), &[]).unwrap_err();
        assert!(erro.contains("forma um ciclo"), "{erro}");
        r.url = "http://h/{{nada}}".into();
        assert_eq!(montar_com(&r, &e, &Auth::default(), &[]).unwrap().sem_valor, ["nada"]);
    }

    #[test]
    fn ambiente_por_requisicao_pasta_e_workspace() {
        let amb = |id: &str, nome: &str, base: &str| Ambiente {
            id: id.into(),
            name: nome.into(),
            variables: vec![Variavel { key: "base".into(), value: base.into(), ..Default::default() }],
            production: None,
        };
        let mut w = crate::modulos::http::modelo::novo_workspace("W");
        let c = w.workspace_config.as_mut().unwrap();
        c.environments = vec![amb("dev", "DEV", "http://dev"), amb("prd", "Produção", "http://prod")];
        c.active_environment_id = Some("dev".into());
        let mut pasta = crate::modulos::http::modelo::nova_pasta("P");
        let mut r1 = crate::modulos::http::modelo::nova_requisicao("A");
        let r2 = crate::modulos::http::modelo::nova_requisicao("B");
        let (i1, i2, ip) = (r1.id.clone(), r2.id.clone(), pasta.id.clone());
        r1.request.as_mut().unwrap().environment_id = Some("prd".into());
        pasta.children = Some(vec![r1, r2]);
        w.children = Some(vec![pasta]);
        let mut banco = Banco { collection: vec![w], globals: vec![] };
        // Requisição escolhe PROD; a vizinha herda o ativo do workspace
        let (a, o) = ambiente_efetivo(&banco, &i1).unwrap();
        assert_eq!((a.name.as_str(), o), ("Produção", OrigemAmbiente::Requisicao));
        assert!(a.e_producao());
        let (a, o) = ambiente_efetivo(&banco, &i2).unwrap();
        assert_eq!((a.name.as_str(), o), ("DEV", OrigemAmbiente::Workspace));
        // A pasta com padrão PROD e um valor só para PROD
        let p = crate::modulos::http::modelo::achar_mut(&mut banco.collection, &ip).unwrap();
        let cfg = p.folder_config.as_mut().unwrap();
        cfg.environment_id = Some("prd".into());
        cfg.variables = Some(vec![Variavel { key: "base".into(), value: "http://pasta".into(), ..Default::default() }]);
        cfg.environment_overrides = Some(vec![Ambiente {
            id: "prd".into(),
            name: "Produção".into(),
            variables: vec![Variavel { key: "base".into(), value: "http://pasta-prod".into(), ..Default::default() }],
            production: None,
        }]);
        let (a, o) = ambiente_efetivo(&banco, &i2).unwrap();
        assert_eq!((a.name.as_str(), o), ("Produção", OrigemAmbiente::Pasta));
        assert_eq!(escopo(&banco, &i2).aplicar("{{base}}"), "http://pasta-prod");
        // Id apagado: volta ao workspace
        let p = crate::modulos::http::modelo::achar_mut(&mut banco.collection, &ip).unwrap();
        p.folder_config.as_mut().unwrap().environment_id = Some("sumiu".into());
        assert_eq!(ambiente_efetivo(&banco, &i2).unwrap().1, OrigemAmbiente::Workspace);
        assert_eq!(escopo(&banco, &i2).aplicar("{{base}}"), "http://pasta");
        assert!(metodo_altera("delete") && !metodo_altera("GET"));
        // O que cada {{}} vale e de onde vem
        let vis = variaveis_visiveis(&banco, &i2);
        assert_eq!(vis.iter().find(|v| v.chave == "base").unwrap().origem, "pasta \"P\"");
        let linhas = explicar_variaveis(&banco, &i2, "{{base}}/x/{{nada}}/{{base}}/{{$uuid}}");
        assert_eq!(linhas.len(), 2, "{linhas:?}");
        assert!(linhas[0].starts_with("{{base}} = http://pasta (pasta"), "{linhas:?}");
        assert!(linhas[1].starts_with("{{nada}}: sem valor"), "{linhas:?}");
    }

    #[test]
    fn segredo_mascarado() {
        let e = Escopo {
            globais: vec![Variavel { key: "tok".into(), value: "s3gr3do x".into(), secret: true, ..Default::default() }],
            ..Default::default()
        };
        assert_eq!(e.segredos(), ["s3gr3do x"]);
        assert_eq!(
            mascarar("http://h/?t=s3gr3do%20x&u=s3gr3do+x", &e.segredos()),
            "http://h/?t=••••&u=••••"
        );
    }

    #[test]
    fn dinamica_com_valor_terminado_em_chave() {
        let e = Escopo {
            globais: vec![
                Variavel { key: "segredo".into(), value: "k".into(), ..Default::default() },
                Variavel { key: "assinar".into(), value: "POST\n{\"a\":{\"b\":1}}".into(), ..Default::default() },
            ],
            ..Default::default()
        };
        let feito = e.aplicar("X: {{$hmacSha256 {{segredo}}|{{assinar}}}}");
        let esperado = format!("X: {}", valor_dinamico("hmacSha256 k|POST\n{\"a\":{\"b\":1}}").unwrap());
        assert_eq!(feito, esperado);
        assert!(!feito.ends_with('}'));
        assert_eq!(e.aplicar("{\"x\": {{segredo}}}"), "{\"x\": k}");
        assert_eq!(e.aplicar("{{nada}} e {{segredo}}"), "{{nada}} e k");
        assert_eq!(e.aplicar("{{$base64 {{nada}}}}"), "{{$base64 {{nada}}}}");
        assert_eq!(sem_valor("{{$base64 {{nada}}}}"), ["nada"]);
        let c = Escopo { globais: vec![Variavel { key: "cor".into(), value: "#f a".into(), ..Default::default() }], ..Default::default() };
        assert_eq!(url_resolvida(&c, "http://h/x?c={{cor}}#topo"), "http://h/x?c=%23f%20a#topo");
    }

    #[test]
    fn variaveis_dinamicas() {
        let e = Escopo {
            globais: vec![Variavel { key: "senha".into(), value: "abc".into(), ..Default::default() }],
            ..Default::default()
        };
        assert_eq!(
            e.aplicar("{{$sha256 {{senha}}}}"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(e.aplicar("{{$md5 abc}}"), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(e.aplicar("{{$base64 {{senha}}}}"), "YWJj");
        assert_eq!(
            e.aplicar("{{$hmacSha256 key|The quick brown fox jumps over the lazy dog}}"),
            "f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8"
        );
        let ts: i64 = e.aplicar("{{$timestamp}}").parse().unwrap();
        assert!(ts > 1_700_000_000);
        assert_eq!(e.aplicar("{{$uuid}}").len(), 36);
        assert_eq!(e.aplicar("{{$nada}}"), "{{$nada}}");
    }

    #[test]
    fn api_key_sem_lugar_vai_no_header_e_url_so_com_query() {
        let mut r = Requisicao::default();
        r.method = "GET".into();
        r.url = "http://h/x".into();
        let auth = Auth {
            tipo: "apikey".into(),
            api_key_key: Some("x-api-key".into()),
            api_key_value: Some("k".into()),
            api_key_in: None,
            ..Default::default()
        };
        let p = montar_com(&r, &Escopo::default(), &auth, &[]).unwrap();
        assert!(p.headers.iter().any(|(k, v)| k == "x-api-key" && v == "k"));
        assert_eq!(p.url, "http://h/x");
        r.url = "?q=1".into();
        let erro = montar_com(&r, &Escopo::default(), &Auth::default(), &[]).unwrap_err();
        assert!(erro.starts_with("A URL está vazia"), "{erro}");
    }

    #[test]
    fn avisos_de_json_invalido_e_header_sem_dois_pontos() {
        let mut r = Requisicao::default();
        r.method = "POST".into();
        r.url = "http://h/x".into();
        r.body = "{\"a\": 1, }".into();
        r.headers = vec![par("linha sem dois pontos", "")];
        let p = montar_com(&r, &Escopo::default(), &Auth::default(), &[]).unwrap();
        let a = avisos(&r, &p);
        assert!(
            a.iter()
                .any(|x| x.starts_with("O corpo não é um JSON válido")),
            "{a:?}"
        );
        assert!(a.iter().any(|x| x.contains("não tem \":\"")), "{a:?}");
        r.body = "{\"a\": 1}".into();
        r.headers.clear();
        let p = montar_com(&r, &Escopo::default(), &Auth::default(), &[]).unwrap();
        assert!(avisos(&r, &p).is_empty());
    }

    #[test]
    fn resolve_variaveis_auth_e_headers_herdados() {
        let b = banco();
        let r = achar(&b.collection, "r").unwrap().request.clone().unwrap();
        let p = montar(&b, "r", &r).unwrap();
        assert_eq!(p.url, "http://h:1/users/7?q=a%20b%26c");
        assert!(
            p.headers
                .contains(&("Authorization".into(), "Bearer xyz".into()))
        );
        assert!(p.headers.contains(&("X-Pasta".into(), "sim".into())));
        assert!(p.corpo.is_empty());
        assert!(p.sem_valor.is_empty());
    }

    #[test]
    fn corpos_e_auth_propria() {
        let b = banco();
        let mut r = achar(&b.collection, "r").unwrap().request.clone().unwrap();
        r.method = "post".into();
        r.headers.clear();
        r.auth = Auth {
            tipo: "basic".into(),
            username: Some("u".into()),
            password: Some("p".into()),
            ..Auth::default()
        };
        r.body_type = "urlencoded".into();
        r.form_data = vec![CampoForm {
            key: "a b".into(),
            value: "ç".into(),
            tipo: "text".into(),
            enabled: true,
            ..CampoForm::default()
        }];
        let p = montar(&b, "r", &r).unwrap();
        assert_eq!(String::from_utf8(p.corpo).unwrap(), "a+b=%C3%A7");
        assert!(
            p.headers
                .contains(&("Authorization".into(), "Basic dTpw".into()))
        );
        r.body_type = "graphql".into();
        r.graphql_query = Some("{ x }".into());
        r.graphql_variables = Some("{oops".into());
        assert!(montar(&b, "r", &r).unwrap_err().contains("GraphQL"));
        r.graphql_variables = Some("[1, 2]".into());
        assert!(
            montar(&b, "r", &r)
                .unwrap_err()
                .contains("precisam ser um objeto JSON")
        );
        r.body_type = "form-data".into();
        let p = montar(&b, "r", &r).unwrap();
        assert!(String::from_utf8_lossy(&p.corpo).contains("name=\"a b\"\r\n\r\nç"));
        assert!(
            p.headers.iter().any(
                |(k, v)| k == "Content-Type" && v.starts_with("multipart/form-data; boundary=")
            )
        );
    }

    #[test]
    fn avisa_o_que_falta() {
        let mut b = banco();
        b.collection[0]
            .workspace_config
            .as_mut()
            .unwrap()
            .active_environment_id = None;
        let r = achar(&b.collection, "r").unwrap().request.clone().unwrap();
        assert!(montar(&b, "r", &r).unwrap_err().contains("base_url"));
        let mut r2 = r.clone();
        r2.url = "http://x/{{nada}}".into();
        assert!(
            montar(&b, "r", &r2)
                .unwrap()
                .sem_valor
                .contains(&"nada".to_string())
        );
        assert_eq!(
            Escopo::default().aplicar("{{a}} {{ b }} {x}}"),
            "{{a}} {{ b }} {x}}"
        );
    }
}
// #endregion
