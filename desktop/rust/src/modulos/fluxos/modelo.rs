//! O modelo do Fluxos: o projeto inteiro carregado do SQLite (tabelas, campos, índices,
//! fluxos, passos, ações e operações), as propostas de mudança e as visões.

use serde::{Deserialize, Serialize};

// #region Operações
/// O que uma ação faz numa tabela ou num campo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "UPPERCASE")]
pub enum Operacao {
    Insert,
    Update,
    Select,
    Delete,
}

impl Operacao {
    pub const TODAS: [Operacao; 4] = [
        Operacao::Insert,
        Operacao::Update,
        Operacao::Select,
        Operacao::Delete,
    ];

    // O nome gravado no banco (INSERT, UPDATE...)
    pub fn sigla(self) -> &'static str {
        match self {
            Operacao::Insert => "INSERT",
            Operacao::Update => "UPDATE",
            Operacao::Select => "SELECT",
            Operacao::Delete => "DELETE",
        }
    }

    // A letra do selo (quem não distingue as cores lê a letra)
    pub fn letra(self) -> &'static str {
        match self {
            Operacao::Insert => "I",
            Operacao::Update => "U",
            Operacao::Select => "S",
            Operacao::Delete => "D",
        }
    }

    // O nome em português para a legenda
    pub fn rotulo(self) -> &'static str {
        match self {
            Operacao::Insert => "insere",
            Operacao::Update => "altera",
            Operacao::Select => "consulta",
            Operacao::Delete => "apaga",
        }
    }

    // Lê a sigla (sem diferença de caixa)
    pub fn de_texto(texto: &str) -> Option<Operacao> {
        Operacao::TODAS.into_iter().find(|o| {
            o.sigla().eq_ignore_ascii_case(texto.trim())
                || o.letra().eq_ignore_ascii_case(texto.trim())
        })
    }
}
// #endregion

// #region Projeto
/// Um projeto (ex.: "Manejo Animal").
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Projeto {
    pub id: i64,
    pub nome: String,
    pub descricao: String,
}

/// Um campo de tabela; a FK aponta para outra tabela do projeto pelo nome.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Campo {
    /// O id gravado (ignorado nas propostas).
    #[schemars(skip)]
    pub id: i64,
    pub nome: String,
    pub tipo: String,
    pub pk: bool,
    pub nulo: bool,
    pub padrao: String,
    pub descricao: String,
    /// A tabela referenciada (vazio: não é FK).
    pub fk_tabela: String,
    /// O campo referenciado (vazio: a PK da referenciada).
    pub fk_campo: String,
}

impl Campo {
    // É chave estrangeira
    pub fn e_fk(&self) -> bool {
        !self.fk_tabela.is_empty()
    }
}

/// Um índice.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct Indice {
    pub nome: String,
    pub unico: bool,
    pub campos: Vec<String>,
}

/// Uma tabela do projeto.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tabela {
    pub id: i64,
    pub schema: String,
    pub nome: String,
    pub descricao: String,
    pub campos: Vec<Campo>,
    pub indices: Vec<Indice>,
    /// A área (pelo nome; vazio: fora de área).
    #[serde(default)]
    pub area: String,
}

/// Uma área: agrupa tabelas no desenho (como as layers do Workbench). É do projeto (o nome, a
/// cor, a área-mãe, se está recolhida e quem pertence); o retângulo é de cada visão (layout).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Area {
    pub id: i64,
    pub nome: String,
    /// A cor (#RRGGBB; vazio: a da paleta).
    pub cor: String,
    /// A área-mãe (pelo nome; vazio: nenhuma).
    pub pai: String,
    pub recolhida: bool,
}

impl Tabela {
    // O campo pelo nome
    pub fn campo(&self, nome: &str) -> Option<&Campo> {
        self.campos.iter().find(|c| c.nome == nome)
    }
}

/// O que uma ação faz: a tabela e, se houver, o campo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OperacaoAcao {
    pub id: i64,
    pub tabela: String,
    /// Vazio: a operação vale para a linha inteira.
    pub campo: String,
    pub operacao: Operacao,
}

/// Uma ação (ex.: "Cadastrar animal"): as operações, na ordem.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Acao {
    pub id: i64,
    pub nome: String,
    pub descricao: String,
    pub operacoes: Vec<OperacaoAcao>,
}

impl Acao {
    // As tabelas tocadas, na ordem da primeira operação
    pub fn tabelas(&self) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for o in &self.operacoes {
            if !v.contains(&o.tabela) {
                v.push(o.tabela.clone());
            }
        }
        v
    }

    // As operações agrupadas por tabela (os passos do modo passo a passo)
    pub fn grupos(&self) -> Vec<(String, Vec<&OperacaoAcao>)> {
        self.tabelas()
            .into_iter()
            .map(|t| {
                let ops = self.operacoes.iter().filter(|o| o.tabela == t).collect();
                (t, ops)
            })
            .collect()
    }
}

/// Um passo do fluxo: a ordem, o nome e a ação que ele executa.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Passo {
    pub id: i64,
    pub ordem: i64,
    pub nome: String,
    pub acao_id: Option<i64>,
}

/// Um fluxo (ex.: "ATF").
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fluxo {
    pub id: i64,
    pub nome: String,
    pub descricao: String,
    pub passos: Vec<Passo>,
}

/// O projeto inteiro, como a tela e o MCP usam.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ProjetoCompleto {
    pub projeto: Projeto,
    pub tabelas: Vec<Tabela>,
    pub fluxos: Vec<Fluxo>,
    pub acoes: Vec<Acao>,
    #[serde(default)]
    pub areas: Vec<Area>,
}

impl ProjetoCompleto {
    // A tabela pelo nome
    pub fn tabela(&self, nome: &str) -> Option<&Tabela> {
        self.tabelas.iter().find(|t| t.nome == nome)
    }

    // A área pelo nome
    pub fn area(&self, nome: &str) -> Option<&Area> {
        self.areas.iter().find(|a| a.nome == nome)
    }

    // A área e as que estão dentro dela (a própria primeiro)
    pub fn area_e_filhas(&self, nome: &str) -> Vec<String> {
        let mut v = vec![nome.to_string()];
        let mut i = 0;
        while i < v.len() && v.len() <= self.areas.len() + 1 {
            let atual = v[i].clone();
            for a in self.areas.iter().filter(|a| a.pai == atual) {
                if !v.contains(&a.nome) {
                    v.push(a.nome.clone());
                }
            }
            i += 1;
        }
        v
    }

    // A ação pelo id
    pub fn acao(&self, id: i64) -> Option<&Acao> {
        self.acoes.iter().find(|a| a.id == id)
    }

    // O fluxo pelo id
    pub fn fluxo(&self, id: i64) -> Option<&Fluxo> {
        self.fluxos.iter().find(|f| f.id == id)
    }

    // As tabelas tocadas pelas ações de um fluxo
    pub fn tabelas_do_fluxo(&self, fluxo: &Fluxo) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for p in &fluxo.passos {
            if let Some(a) = p.acao_id.and_then(|id| self.acao(id)) {
                for t in a.tabelas() {
                    if !v.contains(&t) {
                        v.push(t);
                    }
                }
            }
        }
        v
    }
}
// #endregion

// #region Propostas
/// Uma mudança proposta no schema.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "tipo", rename_all = "snake_case", deny_unknown_fields)]
pub enum Mudanca {
    /// Uma tabela nova, com os campos (e, se quiser, já numa área).
    NovaTabela {
        tabela: String,
        descricao: Option<String>,
        campos: Vec<Campo>,
        #[serde(default)]
        area: Option<String>,
    },
    /// Tira a tabela.
    RemoverTabela { tabela: String },
    /// Um campo novo numa tabela.
    NovoCampo { tabela: String, campo: Campo },
    /// Tira um campo.
    RemoverCampo { tabela: String, campo: String },
    /// Troca a definição de um campo (o nome pode mudar em `novo.nome`).
    AlterarCampo {
        tabela: String,
        campo: String,
        novo: Campo,
    },
    /// Uma área nova (a cor #RRGGBB e a área-mãe são opcionais).
    NovaArea {
        area: String,
        #[serde(default)]
        cor: Option<String>,
        #[serde(default)]
        pai: Option<String>,
    },
    /// Leva a tabela para a área (vazio: tira de área).
    MoverTabela { tabela: String, area: String },
}

impl Mudanca {
    // A tabela que a mudança toca
    pub fn tabela(&self) -> &str {
        match self {
            Mudanca::NovaTabela { tabela, .. }
            | Mudanca::RemoverTabela { tabela }
            | Mudanca::NovoCampo { tabela, .. }
            | Mudanca::RemoverCampo { tabela, .. }
            | Mudanca::AlterarCampo { tabela, .. }
            | Mudanca::MoverTabela { tabela, .. } => tabela,
            Mudanca::NovaArea { .. } => "",
        }
    }

    // Uma linha que descreve a mudança
    pub fn resumo(&self) -> String {
        match self {
            Mudanca::NovaTabela { tabela, campos, .. } => {
                format!("nova tabela {tabela} ({} campo(s))", campos.len())
            }
            Mudanca::RemoverTabela { tabela } => format!("remove a tabela {tabela}"),
            Mudanca::NovoCampo { tabela, campo } => {
                format!("novo campo {tabela}.{} {}", campo.nome, campo.tipo)
            }
            Mudanca::RemoverCampo { tabela, campo } => format!("remove {tabela}.{campo}"),
            Mudanca::AlterarCampo {
                tabela,
                campo,
                novo,
            } => format!("altera {tabela}.{campo} → {} {}", novo.nome, novo.tipo),
            Mudanca::NovaArea { area, pai, .. } => match pai.as_deref().filter(|p| !p.is_empty()) {
                Some(p) => format!("nova área {area} (dentro de {p})"),
                None => format!("nova área {area}"),
            },
            Mudanca::MoverTabela { tabela, area } if area.is_empty() => {
                format!("tira {tabela} de área")
            }
            Mudanca::MoverTabela { tabela, area } => format!("leva {tabela} para a área {area}"),
        }
    }
}

/// Em que pé a proposta está.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EstadoProposta {
    /// Ainda sendo escrita (o MCP edita).
    Rascunho,
    /// Enviada para o Eder decidir.
    Pendente,
    Aceita,
    Recusada,
}

impl EstadoProposta {
    // O texto gravado
    pub fn texto(self) -> &'static str {
        match self {
            EstadoProposta::Rascunho => "rascunho",
            EstadoProposta::Pendente => "pendente",
            EstadoProposta::Aceita => "aceita",
            EstadoProposta::Recusada => "recusada",
        }
    }

    // Lê o texto gravado
    pub fn de_texto(t: &str) -> EstadoProposta {
        match t {
            "pendente" => EstadoProposta::Pendente,
            "aceita" => EstadoProposta::Aceita,
            "recusada" => EstadoProposta::Recusada,
            _ => EstadoProposta::Rascunho,
        }
    }
}

/// Uma proposta de mudança (o MCP cria; só a tela aceita).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Proposta {
    pub id: i64,
    pub projeto_id: i64,
    pub titulo: String,
    pub justificativa: String,
    pub origem: String,
    pub estado: EstadoProposta,
    pub mudancas: Vec<Mudanca>,
    pub criada_em: String,
}
// #endregion

// #region Visões
/// As visões de um projeto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visao {
    /// Fluxo + tabelas.
    Misto,
    Tabelas,
    /// Todos os fluxos, só os passos.
    Fluxos,
    /// Um fluxo e só as tabelas que ele toca.
    Fluxo(i64),
}

impl Visao {
    // A chave gravada no layout
    pub fn chave(self) -> String {
        match self {
            Visao::Misto => "misto".into(),
            Visao::Tabelas => "tabelas".into(),
            Visao::Fluxos => "fluxos".into(),
            Visao::Fluxo(id) => format!("fluxo:{id}"),
        }
    }

    // Lê a chave (a do MCP também)
    pub fn de_chave(texto: &str) -> Option<Visao> {
        match texto.trim() {
            "misto" => Some(Visao::Misto),
            "tabelas" => Some(Visao::Tabelas),
            "fluxos" => Some(Visao::Fluxos),
            outro => outro
                .strip_prefix("fluxo:")
                .and_then(|n| n.parse().ok())
                .map(Visao::Fluxo),
        }
    }
}
// #endregion
