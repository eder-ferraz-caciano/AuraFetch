//! O MCP do Fluxos: a IA lista e lê projetos, visões, fluxos e ações, cria e edita rascunhos
//! de proposta e envia (`propor_mudanca`). Nada é aplicado direto: só a tela aceita. Cada
//! chamada entra no log de auditoria. Desligado por padrão (a chave `mcp_ligado` do SQLite,
//! que a tela liga); transporte stdio (`aura_fetch --mcp-fluxos`).
//!
//! Ponto de integração: o servidor MCP geral do AuraFetch, quando existir, registra as
//! ferramentas de [`Nucleo`] (cada uma é `fn(&Nucleo, serde_json::Value) -> Result<Value>`
//! pela [`Nucleo::chamar`]) e usa [`FERRAMENTAS`] para a lista; o [`ServidorFluxos`] abaixo é
//! o mesmo núcleo servido sozinho pelo `rmcp`.

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig};
use rmcp::{ErrorData, ServerHandler, ServiceExt, tool, tool_handler, tool_router};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::modulos::fluxos::dados::{Banco, auditoria, config, layout, projetos, propostas};
use crate::modulos::fluxos::modelo::{Mudanca, ProjetoCompleto, Visao};
use crate::modulos::fluxos::visoes;

/// As ferramentas, na ordem da lista (nome, descrição).
pub const FERRAMENTAS: [(&str, &str); 14] = [
    (
        "listar_projetos",
        "Lista os projetos do Fluxos (id, nome, descrição).",
    ),
    (
        "ler_projeto",
        "Lê um projeto: tabelas com campos (PK, FK, tipo, nulo, default, descrição) e índices, fluxos e ações.",
    ),
    (
        "listar_visoes",
        "As visões de um projeto: misto, tabelas, fluxos e fluxo:<id> para cada fluxo.",
    ),
    (
        "ler_visao",
        "Os nós e as ligações de uma visão (o que a tela desenha).",
    ),
    ("listar_fluxos", "Os fluxos de um projeto, com os passos."),
    (
        "ler_fluxo",
        "Um fluxo: os passos na ordem e, em cada um, a ação e as operações por tabela e campo.",
    ),
    (
        "listar_acoes",
        "As ações de um projeto, com as operações (INSERT, UPDATE, SELECT, DELETE) por tabela e campo.",
    ),
    (
        "ler_acao",
        "Uma ação: as operações por tabela e campo, na ordem.",
    ),
    (
        "listar_propostas",
        "As propostas de um projeto e o estado (rascunho, pendente, aceita, recusada).",
    ),
    (
        "criar_rascunho",
        "Cria um rascunho de proposta (nada muda no schema).",
    ),
    (
        "editar_rascunho",
        "Troca título, justificativa ou mudanças de um rascunho.",
    ),
    (
        "listar_areas",
        "As áreas de um projeto (grupos de tabelas no desenho): nome, cor, área-mãe, se está recolhida e as tabelas de cada uma.",
    ),
    (
        "propor_areas",
        "Propõe criar áreas e/ou levar tabelas de uma área para outra (vira proposta pendente; nada é aplicado direto).",
    ),
    (
        "propor_mudanca",
        "Envia uma proposta para o Eder aceitar ou recusar na tela: um rascunho existente (proposta) ou mudanças novas. Nada é aplicado direto.",
    ),
];

// #region Parâmetros
/// Um projeto pelo id ou pelo nome.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct ArgProjeto {
    /// O id (número) ou o nome do projeto.
    pub projeto: Value,
}

/// Uma visão de um projeto.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct ArgVisao {
    pub projeto: Value,
    /// misto, tabelas, fluxos ou fluxo:<id>.
    pub visao: String,
    /// Mostrar só esta área (e as filhas), pelo nome.
    #[serde(default)]
    pub area: Option<String>,
}

/// Uma área nova numa proposta.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AreaNova {
    pub area: String,
    /// #RRGGBB (vazio: a da paleta).
    #[serde(default)]
    pub cor: Option<String>,
    /// A área-mãe, pelo nome.
    #[serde(default)]
    pub pai: Option<String>,
}

/// Uma tabela levada para uma área (vazio: sem área).
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TabelaParaArea {
    pub tabela: String,
    pub area: String,
}

/// A proposta de áreas: as novas e as tabelas que mudam de área.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct ArgAreas {
    pub projeto: Value,
    pub titulo: Option<String>,
    #[serde(default)]
    pub justificativa: String,
    #[serde(default)]
    pub novas: Vec<AreaNova>,
    #[serde(default)]
    pub mover: Vec<TabelaParaArea>,
}

/// Um item (fluxo ou ação) de um projeto, pelo id ou pelo nome.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct ArgItem {
    pub projeto: Value,
    /// O id ou o nome.
    pub item: Value,
}

/// Um rascunho novo.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct ArgRascunho {
    pub projeto: Value,
    pub titulo: String,
    #[serde(default)]
    pub justificativa: String,
    /// As mudanças: nova_tabela, remover_tabela, novo_campo, remover_campo, alterar_campo,
    /// nova_area, mover_tabela.
    pub mudancas: Vec<Mudanca>,
}

/// A edição de um rascunho.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct ArgEdicao {
    pub proposta: i64,
    pub titulo: Option<String>,
    pub justificativa: Option<String>,
    pub mudancas: Option<Vec<Mudanca>>,
}

/// Envio: um rascunho pelo id, ou mudanças novas (vira rascunho e é enviado).
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct ArgProposta {
    pub proposta: Option<i64>,
    pub projeto: Option<Value>,
    pub titulo: Option<String>,
    #[serde(default)]
    pub justificativa: String,
    pub mudancas: Option<Vec<Mudanca>>,
}
// #endregion

// #region Núcleo
/// As ferramentas sem transporte (o servidor geral do AuraFetch pode usar direto).
pub struct Nucleo {
    banco: Banco,
}

impl Nucleo {
    // O núcleo sobre o banco do Fluxos
    pub fn novo(banco: Banco) -> Nucleo {
        Nucleo { banco }
    }

    // Chama uma ferramenta pelo nome e grava a auditoria (com o resultado ou o erro)
    pub fn chamar(&self, nome: &str, args: Value) -> Result<Value, String> {
        let texto_args = args.to_string();
        let resultado = self.executar(nome, args);
        let resumo = match &resultado {
            Ok(v) => format!(
                "ok: {}",
                v.to_string().chars().take(300).collect::<String>()
            ),
            Err(e) => format!("erro: {e}"),
        };
        let db = self.banco.db()?;
        auditoria::registrar(&db, "mcp", nome, &texto_args, &resumo)?;
        resultado
    }

    // A ferramenta em si (o MCP desligado recusa tudo)
    fn executar(&self, nome: &str, args: Value) -> Result<Value, String> {
        let db = self.banco.db()?;
        if !config::mcp_ligado(&db)? {
            return Err(
                "O MCP do Fluxos está desligado: ligue em Fluxos → MCP no AuraFetch.".into(),
            );
        }
        let ler = |v: Value| -> Result<Value, String> { Ok(v) };
        match nome {
            "listar_projetos" => ler(json!(projetos::listar(&db)?)),
            "ler_projeto" => {
                let a: ArgProjeto = argumentos(args)?;
                ler(json!(self.projeto(&a.projeto)?))
            }
            "listar_visoes" => {
                let a: ArgProjeto = argumentos(args)?;
                let p = self.projeto(&a.projeto)?;
                let mut v = vec![
                    json!({"visao": "misto", "nome": "Diagrama completo (fluxo + tabelas)"}),
                    json!({"visao": "tabelas", "nome": "Tabelas"}),
                    json!({"visao": "fluxos", "nome": "Todos os fluxos"}),
                ];
                v.extend(p.fluxos.iter().map(|f| json!({"visao": format!("fluxo:{}", f.id), "nome": format!("Fluxo {}", f.nome)})));
                ler(json!(v))
            }
            "ler_visao" => {
                let a: ArgVisao = argumentos(args)?;
                let p = self.projeto(&a.projeto)?;
                let visao = Visao::de_chave(&a.visao).ok_or_else(|| {
                    format!(
                        "Visão desconhecida: {} (use misto, tabelas, fluxos ou fluxo:<id>).",
                        a.visao
                    )
                })?;
                let pos = layout::ler(&db, p.projeto.id, &visao.chave())?;
                let cena = visoes::montar_com(&p, visao, &pos, a.area.as_deref())?;
                let nos: Vec<Value> = cena.nos.iter().map(|n| json!({"no": n.chave, "titulo": n.titulo, "x": n.x, "y": n.y, "largura": n.largura, "altura": n.altura, "linhas": n.linhas.iter().map(|l| &l.texto).collect::<Vec<_>>()})).collect();
                let ligacoes: Vec<Value> = cena
                    .ligacoes
                    .iter()
                    .map(|l| {
                        let tipo = match &l.tipo {
                            visoes::TipoLigacao::Fk { campo, ref_campo } => {
                                json!({"fk": campo, "referencia": ref_campo})
                            }
                            visoes::TipoLigacao::Operacao(ops) => json!({"operacoes": ops}),
                            visoes::TipoLigacao::Sequencia => json!("sequencia"),
                        };
                        json!({"de": l.de, "para": l.para, "tipo": tipo})
                    })
                    .collect();
                let areas: Vec<Value> = cena.areas.iter().map(|r| json!({"area": r.nome, "no": r.chave, "x": r.x, "y": r.y, "largura": r.largura, "altura": r.altura, "tabelas": r.tabelas, "mae": r.mae})).collect();
                ler(
                    json!({"visao": visao.chave(), "nos": nos, "ligacoes": ligacoes, "areas": areas}),
                )
            }
            "listar_fluxos" => {
                let a: ArgProjeto = argumentos(args)?;
                ler(json!(self.projeto(&a.projeto)?.fluxos))
            }
            "ler_fluxo" => {
                let a: ArgItem = argumentos(args)?;
                let p = self.projeto(&a.projeto)?;
                let f = p
                    .fluxos
                    .iter()
                    .find(|f| casa(&a.item, f.id, &f.nome))
                    .ok_or("Fluxo não encontrado.")?;
                let passos: Vec<Value> = f.passos.iter().enumerate().map(|(i, s)| json!({"ordem": i + 1, "nome": s.nome, "acao": s.acao_id.and_then(|id| p.acao(id))})).collect();
                ler(json!({"id": f.id, "nome": f.nome, "descricao": f.descricao, "passos": passos}))
            }
            "listar_acoes" => {
                let a: ArgProjeto = argumentos(args)?;
                ler(json!(self.projeto(&a.projeto)?.acoes))
            }
            "ler_acao" => {
                let a: ArgItem = argumentos(args)?;
                let p = self.projeto(&a.projeto)?;
                ler(json!(
                    p.acoes
                        .iter()
                        .find(|x| casa(&a.item, x.id, &x.nome))
                        .ok_or("Ação não encontrada.")?
                ))
            }
            "listar_propostas" => {
                let a: ArgProjeto = argumentos(args)?;
                let p = self.projeto(&a.projeto)?;
                ler(json!(propostas::listar(&db, p.projeto.id)?))
            }
            "criar_rascunho" => {
                let a: ArgRascunho = argumentos(args)?;
                let p = self.projeto(&a.projeto)?;
                let id =
                    propostas::criar(&db, &p, &a.titulo, &a.justificativa, "mcp", &a.mudancas)?;
                ler(json!({"proposta": id, "estado": "rascunho"}))
            }
            "editar_rascunho" => {
                let a: ArgEdicao = argumentos(args)?;
                let atual = propostas::ler(&db, a.proposta)?;
                let p = projetos::carregar(&db, atual.projeto_id)?;
                propostas::editar(
                    &db,
                    &p,
                    a.proposta,
                    a.titulo.as_deref(),
                    a.justificativa.as_deref(),
                    a.mudancas.as_deref(),
                )?;
                ler(json!({"proposta": a.proposta, "estado": "rascunho"}))
            }
            "listar_areas" => {
                let a: ArgProjeto = argumentos(args)?;
                let p = self.projeto(&a.projeto)?;
                let v: Vec<Value> = p
                    .areas
                    .iter()
                    .map(|r| {
                        let tabelas: Vec<&str> = p
                            .tabelas
                            .iter()
                            .filter(|t| t.area == r.nome)
                            .map(|t| t.nome.as_str())
                            .collect();
                        json!({"area": r.nome, "cor": visoes::cor_area(r), "pai": r.pai, "recolhida": r.recolhida, "tabelas": tabelas})
                    })
                    .collect();
                let soltas: Vec<&str> = p
                    .tabelas
                    .iter()
                    .filter(|t| p.area(&t.area).is_none())
                    .map(|t| t.nome.as_str())
                    .collect();
                ler(json!({"areas": v, "sem_area": soltas}))
            }
            "propor_areas" => {
                let a: ArgAreas = argumentos(args)?;
                let p = self.projeto(&a.projeto)?;
                let mut mudancas: Vec<Mudanca> = a
                    .novas
                    .into_iter()
                    .map(|n| Mudanca::NovaArea {
                        area: n.area,
                        cor: n.cor,
                        pai: n.pai,
                    })
                    .collect();
                mudancas.extend(a.mover.into_iter().map(|m| Mudanca::MoverTabela {
                    tabela: m.tabela,
                    area: m.area,
                }));
                let titulo = a.titulo.unwrap_or_else(|| "Áreas (proposta da IA)".into());
                let id = propostas::criar(&db, &p, &titulo, &a.justificativa, "mcp", &mudancas)?;
                propostas::enviar(&db, id)?;
                ler(
                    json!({"proposta": id, "estado": "pendente", "aviso": "Enviada: o Eder aceita ou recusa na tela do Fluxos. Nada foi aplicado."}),
                )
            }
            "propor_mudanca" => {
                let a: ArgProposta = argumentos(args)?;
                let id = match (a.proposta, a.projeto, a.mudancas) {
                    (Some(id), _, None) => id,
                    (None, Some(projeto), Some(mudancas)) => {
                        let p = self.projeto(&projeto)?;
                        let titulo = a.titulo.unwrap_or_else(|| "Proposta da IA".into());
                        propostas::criar(&db, &p, &titulo, &a.justificativa, "mcp", &mudancas)?
                    }
                    _ => {
                        return Err(
                            "Passe `proposta` (um rascunho) ou `projeto` com `mudancas`.".into(),
                        );
                    }
                };
                // O rascunho é conferido de novo contra o schema de agora
                let atual = propostas::ler(&db, id)?;
                let p = projetos::carregar(&db, atual.projeto_id)?;
                propostas::conferir(&p, &atual.mudancas)?;
                propostas::enviar(&db, id)?;
                ler(
                    json!({"proposta": id, "estado": "pendente", "aviso": "Enviada: o Eder aceita ou recusa na tela do Fluxos. Nada foi aplicado."}),
                )
            }
            outro => Err(format!("Ferramenta desconhecida: {outro}.")),
        }
    }

    // O projeto inteiro pelo id ou pelo nome
    fn projeto(&self, chave: &Value) -> Result<ProjetoCompleto, String> {
        let db = self.banco.db()?;
        let todos = projetos::listar(&db)?;
        let p = todos
            .iter()
            .find(|p| casa(chave, p.id, &p.nome))
            .ok_or_else(|| format!("Projeto não encontrado: {chave}."))?;
        projetos::carregar(&db, p.id)
    }
}

// O valor (número, texto com número ou nome) casa com o id ou o nome
fn casa(chave: &Value, id: i64, nome: &str) -> bool {
    match chave {
        Value::Number(n) => n.as_i64() == Some(id),
        Value::String(s) => {
            s.trim().parse::<i64>().ok() == Some(id) || s.trim().eq_ignore_ascii_case(nome)
        }
        _ => false,
    }
}

// Os argumentos no tipo da ferramenta
fn argumentos<T: serde::de::DeserializeOwned>(args: Value) -> Result<T, String> {
    serde_json::from_value(args).map_err(|e| {
        // Vindo de um valor (não de texto), o serde não tem linha: tira o "na linha 0"
        format!(
            "Argumentos inválidos: {}",
            super::texto::erro_json(&e).replace(" na linha 0, coluna 0", "")
        )
    })
}
// #endregion

// #region Servidor rmcp
/// O servidor MCP do Fluxos sozinho (stdio).
#[derive(Clone)]
pub struct ServidorFluxos {
    nucleo: std::sync::Arc<Nucleo>,
    tool_router: ToolRouter<ServidorFluxos>,
}

// A resposta do núcleo como resultado do MCP (erro vira resultado de erro, não queda)
fn resposta(r: Result<Value, String>) -> Result<CallToolResult, ErrorData> {
    Ok(match r {
        Ok(v) => CallToolResult::success(vec![ContentBlock::text(
            serde_json::to_string_pretty(&v).unwrap_or_default(),
        )]),
        Err(e) => CallToolResult::error(vec![ContentBlock::text(e)]),
    })
}

#[tool_router]
impl ServidorFluxos {
    // O servidor sobre o núcleo
    pub fn novo(nucleo: Nucleo) -> ServidorFluxos {
        ServidorFluxos {
            nucleo: std::sync::Arc::new(nucleo),
            tool_router: Self::tool_router(),
        }
    }

    #[tool(description = "Lista os projetos do Fluxos (id, nome, descrição).")]
    async fn listar_projetos(&self) -> Result<CallToolResult, ErrorData> {
        resposta(self.nucleo.chamar("listar_projetos", json!({})))
    }

    #[tool(
        description = "Lê um projeto: tabelas com campos (PK, FK, tipo, nulo, default, descrição) e índices, fluxos e ações."
    )]
    async fn ler_projeto(
        &self,
        Parameters(a): Parameters<ArgProjeto>,
    ) -> Result<CallToolResult, ErrorData> {
        resposta(
            self.nucleo
                .chamar("ler_projeto", json!({"projeto": a.projeto})),
        )
    }

    #[tool(
        description = "As visões de um projeto: misto, tabelas, fluxos e fluxo:<id> para cada fluxo."
    )]
    async fn listar_visoes(
        &self,
        Parameters(a): Parameters<ArgProjeto>,
    ) -> Result<CallToolResult, ErrorData> {
        resposta(
            self.nucleo
                .chamar("listar_visoes", json!({"projeto": a.projeto})),
        )
    }

    #[tool(description = "Os nós e as ligações de uma visão (o que a tela desenha).")]
    async fn ler_visao(
        &self,
        Parameters(a): Parameters<ArgVisao>,
    ) -> Result<CallToolResult, ErrorData> {
        resposta(self.nucleo.chamar(
            "ler_visao",
            json!({"projeto": a.projeto, "visao": a.visao, "area": a.area}),
        ))
    }

    #[tool(
        description = "As áreas de um projeto (grupos de tabelas no desenho): nome, cor, área-mãe, se está recolhida e as tabelas de cada uma."
    )]
    async fn listar_areas(
        &self,
        Parameters(a): Parameters<ArgProjeto>,
    ) -> Result<CallToolResult, ErrorData> {
        resposta(
            self.nucleo
                .chamar("listar_areas", json!({"projeto": a.projeto})),
        )
    }

    #[tool(
        description = "Propõe criar áreas (novas) e/ou levar tabelas para outra área (mover; area vazia tira de área). Vira proposta pendente: nada é aplicado direto."
    )]
    async fn propor_areas(
        &self,
        Parameters(a): Parameters<ArgAreas>,
    ) -> Result<CallToolResult, ErrorData> {
        let novas: Vec<Value> = a
            .novas
            .iter()
            .map(|n| json!({"area": n.area, "cor": n.cor, "pai": n.pai}))
            .collect();
        let mover: Vec<Value> = a
            .mover
            .iter()
            .map(|m| json!({"tabela": m.tabela, "area": m.area}))
            .collect();
        resposta(self.nucleo.chamar(
            "propor_areas",
            json!({"projeto": a.projeto, "titulo": a.titulo, "justificativa": a.justificativa, "novas": novas, "mover": mover}),
        ))
    }

    #[tool(description = "Os fluxos de um projeto, com os passos.")]
    async fn listar_fluxos(
        &self,
        Parameters(a): Parameters<ArgProjeto>,
    ) -> Result<CallToolResult, ErrorData> {
        resposta(
            self.nucleo
                .chamar("listar_fluxos", json!({"projeto": a.projeto})),
        )
    }

    #[tool(
        description = "Um fluxo: os passos na ordem e, em cada um, a ação e as operações por tabela e campo."
    )]
    async fn ler_fluxo(
        &self,
        Parameters(a): Parameters<ArgItem>,
    ) -> Result<CallToolResult, ErrorData> {
        resposta(
            self.nucleo
                .chamar("ler_fluxo", json!({"projeto": a.projeto, "item": a.item})),
        )
    }

    #[tool(
        description = "As ações de um projeto, com as operações (INSERT, UPDATE, SELECT, DELETE) por tabela e campo."
    )]
    async fn listar_acoes(
        &self,
        Parameters(a): Parameters<ArgProjeto>,
    ) -> Result<CallToolResult, ErrorData> {
        resposta(
            self.nucleo
                .chamar("listar_acoes", json!({"projeto": a.projeto})),
        )
    }

    #[tool(description = "Uma ação: as operações por tabela e campo, na ordem.")]
    async fn ler_acao(
        &self,
        Parameters(a): Parameters<ArgItem>,
    ) -> Result<CallToolResult, ErrorData> {
        resposta(
            self.nucleo
                .chamar("ler_acao", json!({"projeto": a.projeto, "item": a.item})),
        )
    }

    #[tool(
        description = "As propostas de um projeto e o estado (rascunho, pendente, aceita, recusada)."
    )]
    async fn listar_propostas(
        &self,
        Parameters(a): Parameters<ArgProjeto>,
    ) -> Result<CallToolResult, ErrorData> {
        resposta(
            self.nucleo
                .chamar("listar_propostas", json!({"projeto": a.projeto})),
        )
    }

    #[tool(
        description = "Cria um rascunho de proposta (nada muda no schema). Mudanças: nova_tabela, remover_tabela, novo_campo, remover_campo, alterar_campo, nova_area, mover_tabela."
    )]
    async fn criar_rascunho(
        &self,
        Parameters(a): Parameters<ArgRascunho>,
    ) -> Result<CallToolResult, ErrorData> {
        resposta(self.nucleo.chamar("criar_rascunho", json!({"projeto": a.projeto, "titulo": a.titulo, "justificativa": a.justificativa, "mudancas": a.mudancas})))
    }

    #[tool(
        description = "Troca título, justificativa ou mudanças de um rascunho (só rascunho é editável)."
    )]
    async fn editar_rascunho(
        &self,
        Parameters(a): Parameters<ArgEdicao>,
    ) -> Result<CallToolResult, ErrorData> {
        resposta(self.nucleo.chamar("editar_rascunho", json!({"proposta": a.proposta, "titulo": a.titulo, "justificativa": a.justificativa, "mudancas": a.mudancas})))
    }

    #[tool(
        description = "Envia uma proposta para o Eder aceitar ou recusar na tela: um rascunho (proposta) ou projeto + mudancas. Nada é aplicado direto."
    )]
    async fn propor_mudanca(
        &self,
        Parameters(a): Parameters<ArgProposta>,
    ) -> Result<CallToolResult, ErrorData> {
        resposta(self.nucleo.chamar("propor_mudanca", json!({"proposta": a.proposta, "projeto": a.projeto, "titulo": a.titulo, "justificativa": a.justificativa, "mudancas": a.mudancas})))
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for ServidorFluxos {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("aurafetch-fluxos", env!("CARGO_PKG_VERSION")))
            .with_instructions("Fluxos do AuraFetch: leia projetos, visões, fluxos e ações; proponha mudanças no schema com criar_rascunho/propor_mudanca. Nada é aplicado sem o Eder aceitar na tela; tudo vai para o log de auditoria.")
    }
}

// O stdio com um filtro: linha que não é JSON recebe o erro -32700 (Parse error) do JSON-RPC
// em vez de silêncio; o resto passa direto. As duas saídas escrevem linha a linha, sem misturar.
fn transporte_que_responde_json_invalido() -> (
    (tokio::io::DuplexStream, tokio::io::DuplexStream),
    tokio::task::JoinHandle<()>,
) {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    let (entrada_srv, mut entrada) = tokio::io::duplex(1 << 20);
    let (saida_srv, saida) = tokio::io::duplex(1 << 20);
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
    let tx_erro = tx.clone();
    tokio::spawn(async move {
        let mut linhas = BufReader::new(tokio::io::stdin()).lines();
        while let Ok(Some(l)) = linhas.next_line().await {
            if l.trim().is_empty() {
                continue;
            }
            if serde_json::from_str::<serde_json::Value>(&l).is_err() {
                let erro = json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": "Parse error: a linha não é JSON"}});
                let _ = tx_erro.send(erro.to_string());
                continue;
            }
            if entrada
                .write_all(format!("{l}\n").as_bytes())
                .await
                .is_err()
            {
                break;
            }
        }
    });
    tokio::spawn(async move {
        let mut linhas = BufReader::new(saida).lines();
        while let Ok(Some(l)) = linhas.next_line().await {
            if tx.send(l).is_err() {
                break;
            }
        }
    });
    let escritor = tokio::spawn(async move {
        let mut out = tokio::io::stdout();
        while let Some(l) = rx.recv().await {
            if out.write_all(format!("{l}\n").as_bytes()).await.is_err()
                || out.flush().await.is_err()
            {
                break;
            }
        }
    });
    ((entrada_srv, saida_srv), escritor)
}

// Serve o MCP pelo stdio até o cliente fechar (recusa se a tela não ligou o MCP)
pub fn servir_stdio(caminho: Option<std::path::PathBuf>) -> Result<(), String> {
    let caminho = match caminho {
        Some(c) => c,
        None => Banco::caminho_padrao()?,
    };
    let banco = Banco::abrir(&caminho)?;
    if !config::mcp_ligado(&banco.db()?)? {
        return Err(format!(
            "O MCP do Fluxos está desligado em {}. Ligue em Fluxos → MCP no AuraFetch (e use o comando que a aba mostra).",
            caminho.display()
        ));
    }
    let servidor = ServidorFluxos::novo(Nucleo::novo(banco));
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
        .map_err(|e| e.to_string())?;
    rt.block_on(async move {
        let (transporte, escritor) = transporte_que_responde_json_invalido();
        let servico = servidor
            .serve(transporte)
            .await
            .map_err(|e| e.to_string())?;
        servico.waiting().await.map_err(|e| e.to_string())?;
        // Tudo o que o servidor respondeu sai antes de fechar
        let _ = escritor.await;
        Ok(())
    })
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::fluxos::dados::teste::banco_temporario;
    use crate::modulos::fluxos::modelo::{Campo, EstadoProposta};
    use crate::modulos::fluxos::seed;

    // Um núcleo com o exemplo e o MCP ligado
    fn nucleo() -> (Nucleo, Banco) {
        let banco = banco_temporario("mcp");
        let db = banco.db().unwrap();
        seed::semear_se_vazio(&db).unwrap();
        (Nucleo::novo(banco.clone()), banco)
    }

    #[test]
    fn desligado_recusa_e_audita() {
        let (n, banco) = nucleo();
        let e = n.chamar("listar_projetos", json!({})).unwrap_err();
        assert!(e.contains("desligado"));
        let log = auditoria::ultimos(&banco.db().unwrap(), 5).unwrap();
        assert_eq!(log[0].ferramenta, "listar_projetos");
        assert!(log[0].resultado.starts_with("erro"));
    }

    #[test]
    fn propor_cria_pendente_sem_aplicar() {
        let (n, banco) = nucleo();
        let db = banco.db().unwrap();
        config::gravar(&db, config::MCP_LIGADO, "1").unwrap();
        let v = n
            .chamar(
                "ler_visao",
                json!({"projeto": seed::NOME, "visao": "tabelas"}),
            )
            .unwrap();
        assert!(v["nos"].as_array().unwrap().len() >= 9);
        let r = n
            .chamar("propor_mudanca", json!({"projeto": seed::NOME, "titulo": "Peso ao nascer", "mudancas": [{"tipo": "novo_campo", "tabela": "animal", "campo": {"nome": "peso_nascer", "tipo": "numeric(6,2)", "nulo": true}}]}))
            .unwrap();
        let id = r["proposta"].as_i64().unwrap();
        let p = propostas::ler(&db, id).unwrap();
        assert_eq!(p.estado, EstadoProposta::Pendente);
        let proj = projetos::carregar(&db, p.projeto_id).unwrap();
        assert!(
            proj.tabela("animal")
                .unwrap()
                .campo("peso_nascer")
                .is_none(),
            "o MCP aplicou direto"
        );
        // Só a tela aceita
        propostas::aceitar(&db, id).unwrap();
        let proj = projetos::carregar(&db, p.projeto_id).unwrap();
        assert!(
            proj.tabela("animal")
                .unwrap()
                .campo("peso_nascer")
                .is_some()
        );
        let _ = Campo::default();
    }

    #[test]
    fn propor_areas_fica_pendente_e_aceitar_cria_e_move() {
        let (n, banco) = nucleo();
        let db = banco.db().unwrap();
        config::gravar(&db, config::MCP_LIGADO, "1").unwrap();
        let l = n
            .chamar("listar_areas", json!({"projeto": seed::NOME}))
            .unwrap();
        assert_eq!(l["areas"].as_array().unwrap().len(), 3);
        // Área-mãe que não existe é recusada antes de virar proposta
        let e = n
            .chamar(
                "propor_areas",
                json!({"projeto": seed::NOME, "novas": [{"area": "Sanidade", "pai": "Nada"}]}),
            )
            .unwrap_err();
        assert!(e.contains("não existe"), "{e}");
        let r = n
            .chamar("propor_areas", json!({"projeto": seed::NOME, "novas": [{"area": "Sanidade", "cor": "#DC2626", "pai": "Movimentação"}], "mover": [{"tabela": "vacina", "area": "Sanidade"}, {"tabela": "usuario", "area": ""}]}))
            .unwrap();
        let id = r["proposta"].as_i64().unwrap();
        let antes = projetos::carregar(&db, 1).unwrap();
        assert!(
            antes.area("Sanidade").is_none(),
            "nada é aplicado sem aceitar"
        );
        // O diff mostra a área nova e as tabelas que mudam de área
        let pr = propostas::ler(&db, id).unwrap();
        let depois = propostas::aplicar(&antes, &pr.mudancas).unwrap();
        let cmp = crate::modulos::fluxos::comparar::comparar(&antes, &depois, &pr.mudancas);
        assert_eq!(
            crate::modulos::fluxos::comparar::areas_novas(&antes, &depois),
            vec!["Sanidade"]
        );
        let vacina = cmp.iter().find(|t| t.nome == "vacina").unwrap();
        assert!(vacina.mudou_de_area() && vacina.area_depois == "Sanidade");
        propostas::aceitar(&db, id).unwrap();
        let p = projetos::carregar(&db, 1).unwrap();
        assert_eq!(p.area("Sanidade").unwrap().pai, "Movimentação");
        assert_eq!(p.tabela("vacina").unwrap().area, "Sanidade");
        assert_eq!(p.tabela("usuario").unwrap().area, "");
    }

    #[test]
    fn rascunho_editado_e_mudanca_invalida_recusada() {
        let (n, banco) = nucleo();
        config::gravar(&banco.db().unwrap(), config::MCP_LIGADO, "1").unwrap();
        // Tabela em uso (FK e ação) não sai por proposta
        let e = n.chamar("criar_rascunho", json!({"projeto": seed::NOME, "titulo": "x", "mudancas": [{"tipo": "remover_tabela", "tabela": "vacina"}]})).unwrap_err();
        assert!(
            e.contains("ainda é usada") && e.contains("aplicacao_vacina.vacina_id"),
            "{e}"
        );
        let r = n.chamar("criar_rascunho", json!({"projeto": seed::NOME, "titulo": "x", "mudancas": [{"tipo": "novo_campo", "tabela": "vacina", "campo": {"nome": "lote_fabricante", "tipo": "varchar(40)", "nulo": true}}]})).unwrap();
        let id = r["proposta"].as_i64().unwrap();
        n.chamar(
            "editar_rascunho",
            json!({"proposta": id, "titulo": "Tirar vacina"}),
        )
        .unwrap();
        let e = n.chamar("editar_rascunho", json!({"proposta": id, "mudancas": [{"tipo": "remover_tabela", "tabela": "nao_existe"}]})).unwrap_err();
        assert!(e.contains("não existe"));
        n.chamar("propor_mudanca", json!({"proposta": id})).unwrap();
        let e = n
            .chamar("editar_rascunho", json!({"proposta": id, "titulo": "y"}))
            .unwrap_err();
        assert!(e.contains("só rascunho"));
    }
}
