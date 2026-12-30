//! O modelo do diagrama: tabelas, campos, ligações e o que a tela guarda junto (posição,
//! campos ocultos). É o mesmo do arquivo `.aurabanco.json`, versionável.

use serde::{Deserialize, Serialize};

// #region Tipos
/// O diagrama inteiro: o que veio do banco (ou foi desenhado) e as opções da visão.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Diagrama {
    /// Versão do formato do arquivo.
    pub versao: u32,
    pub nome: String,
    /// De onde veio ("postgres", "mysql", "sqlserver", "sqlite" ou "" para projeto do zero).
    pub origem: String,
    pub tabelas: Vec<Tabela>,
    /// As FKs reais (do catálogo ou do DDL) e as desenhadas à mão.
    pub ligacoes: Vec<Ligacao>,
    /// Os tipos criados pelo usuário (enum e domínio), que o DDL cria antes das tabelas.
    pub tipos: Vec<TipoUsuario>,
    pub opcoes: Opcoes,
    /// O que a leitura (catálogo ou .sql) achou e o diagrama não guarda: vai para o topo do DDL.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub avisos: Vec<String>,
    /// Postgres: as extensões do banco (`btree_gist`), criadas antes de tudo no mesmo dialeto.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub extensoes: Vec<String>,
    /// Postgres: os schemas do banco (também os vazios), criados no mesmo dialeto.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub schemas: Vec<String>,
}

/// Um tipo do usuário: enum (com os valores) ou domínio (um tipo base com regra).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct TipoUsuario {
    pub schema: String,
    pub nome: String,
    /// "enum" ou "dominio".
    pub tipo: String,
    /// Os valores do enum, na ordem.
    pub valores: Vec<String>,
    /// O tipo base do domínio.
    pub base: String,
    /// As regras do domínio (`CHECK (...)`), já no formato do banco.
    pub regra: String,
    /// O domínio não aceita nulo.
    pub nao_nulo: bool,
    /// Tipo composto (`CREATE TYPE x AS (...)`): os campos, cada um com nome e tipo.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub campos: Vec<Coluna>,
}

/// Uma regra `CHECK` da tabela.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Regra {
    pub nome: String,
    /// A expressão, sem o `CHECK` em volta (`valor >= 0`).
    pub expressao: String,
    /// Criada com `NOT VALID` (os dados antigos não foram conferidos).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub nao_validada: bool,
    /// Postgres: o comentário da restrição (`COMMENT ON CONSTRAINT`).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub comentario: String,
    /// Postgres: veio da tabela-mãe (INHERITS) e não é declarada na filha.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub herdada: bool,
}

/// Um índice que não é PK nem UNIQUE de restrição.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Indice {
    pub nome: String,
    /// Os campos (vazio: índice de expressão, só em `definicao`).
    pub colunas: Vec<String>,
    pub unico: bool,
    /// O comando original do banco (`CREATE INDEX ... USING gin (...)`), para o mesmo dialeto.
    pub definicao: String,
    /// É uma restrição `UNIQUE` com nome (de vários campos, ou com nome que não é o padrão):
    /// sai como `CONSTRAINT nome UNIQUE (...)` no CREATE TABLE.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub restricao: bool,
    /// O comentário do índice (`COMMENT ON INDEX`) ou da restrição UNIQUE.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub comentario: String,
    /// MySQL: índice `INVISIBLE` (o otimizador não usa).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub invisivel: bool,
}

/// Uma política de segurança por linha (Postgres, `CREATE POLICY`).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Politica {
    pub nome: String,
    /// `PERMISSIVE` (o padrão) ou `RESTRICTIVE`.
    pub restritiva: bool,
    /// `ALL`, `SELECT`, `INSERT`, `UPDATE` ou `DELETE`.
    pub comando: String,
    /// Os papéis (`PUBLIC` quando vale para todos).
    pub papeis: Vec<String>,
    /// A expressão do `USING`, sem os parênteses de fora (vazio: sem USING).
    pub usando: String,
    /// A expressão do `WITH CHECK` (vazio: sem).
    pub verificacao: String,
}

/// Um privilégio dado a um papel (`GRANT SELECT ON t TO papel`), da tabela ou de um campo.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Privilegio {
    /// O papel (`PUBLIC` para todos).
    pub papel: String,
    /// `SELECT`, `INSERT`, `UPDATE`, `DELETE`, `TRUNCATE`, `REFERENCES`, `TRIGGER`...
    pub privilegio: String,
    /// O campo, no privilégio de campo (`GRANT SELECT (a)`); vazio: a tabela inteira.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub coluna: String,
    /// `WITH GRANT OPTION`.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub repassa: bool,
}

/// Uma tabela (ou view) e a posição do card dela.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Tabela {
    pub schema: String,
    pub nome: String,
    pub comentario: String,
    pub colunas: Vec<Coluna>,
    pub x: f32,
    pub y: f32,
    /// Fora do desenho (o filtro de tabelas).
    pub oculta: bool,
    /// Só PK e FKs no card (os outros campos ocultos).
    pub compacta: bool,
    pub view: bool,
    /// O nome da PK quando não é o padrão (`tabela_pkey` no Postgres).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub pk_nome: String,
    /// O comentário da restrição da PK (COMMENT ON CONSTRAINT).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub pk_comentario: String,
    /// A view é materializada (Postgres).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub materializada: bool,
    /// As regras `CHECK` da tabela.
    pub regras: Vec<Regra>,
    pub indices: Vec<Indice>,
    /// Postgres: `UNLOGGED` (sem WAL).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub unlogged: bool,
    /// Tabela particionada: a chave (`RANGE (dt)` no Postgres; no MySQL a cláusula inteira,
    /// `PARTITION BY RANGE (year(dt)) (PARTITION p25 VALUES LESS THAN (2026), ...)`).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub particao: String,
    /// Postgres: esta tabela é uma partição de outra (o id da mãe) e os limites
    /// (`FOR VALUES FROM (...) TO (...)`).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub particao_de: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub limites: String,
    /// Postgres: as restrições EXCLUDE (a definição inteira, `EXCLUDE USING gist (...)`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub exclusoes: Vec<Regra>,
    /// MySQL: o ENGINE quando não é InnoDB (MyISAM, MEMORY...).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub motor: String,
    /// MySQL: o charset e a collation da tabela quando não são os padrões (utf8mb4,
    /// utf8mb4_0900_ai_ci).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub charset: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub collation: String,
    /// Postgres: segurança por linha ligada (`ENABLE ROW LEVEL SECURITY`) e forçada também
    /// para o dono (`FORCE`).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub rls: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub rls_forcada: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub politicas: Vec<Politica>,
    /// Postgres: as tabelas-mãe (`INHERITS`), pelo id (`schema.nome`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub herda: Vec<String>,
    /// Os privilégios dados a outros papéis (o dono não entra).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub privilegios: Vec<Privilegio>,
}

/// Um campo da tabela.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Coluna {
    pub nome: String,
    pub tipo: String,
    pub nulo: bool,
    pub pk: bool,
    pub unico: bool,
    pub padrao: String,
    pub comentario: String,
    /// Coluna calculada (`GENERATED ALWAYS AS (expr) STORED`): a expressão, sem parênteses.
    pub gerada: String,
    /// Identidade do SQL padrão: "ALWAYS" ou "BY DEFAULT" (`GENERATED … AS IDENTITY`).
    pub identidade: String,
    /// A calculada é VIRTUAL (MySQL); sem isso, STORED.
    pub gerada_virtual: bool,
    /// A sequência da identidade: START WITH, INCREMENT BY e o último valor usado (para o
    /// DDL continuar dali e não colidir com os ids que já existem).
    pub seq_inicio: Option<i64>,
    pub seq_passo: Option<i64>,
    pub seq_atual: Option<i64>,
    /// A sequência recomeça do início ao passar do fim (`CYCLE`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub seq_ciclo: bool,
    /// MINVALUE, MAXVALUE e CACHE da sequência, quando não são os padrões.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seq_min: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seq_max: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seq_cache: Option<i64>,
    /// MySQL: `ON UPDATE CURRENT_TIMESTAMP` (o valor do ON UPDATE; vazio quando não tem).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub ao_atualizar: String,
    /// MySQL: o campo é `INVISIBLE` (fora do `SELECT *`).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub invisivel: bool,
    /// MySQL: o `SRID` do campo espacial.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub srid: String,
    /// Postgres: o `STORAGE` quando não é o do tipo (`external`, `main`, `plain`, `extended`).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub armazenamento: String,
    /// Postgres: o `COMPRESSION` do campo (`pglz`, `lz4`; vazio: o padrão do servidor).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub compressao: String,
    /// Postgres: veio da tabela-mãe (INHERITS) e não é declarado na filha.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub herdada: bool,
}

/// Uma ligação de `de` (a tabela com a FK) para `para` (a referenciada).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Ligacao {
    pub nome: String,
    pub de: String,
    pub de_colunas: Vec<String>,
    pub para: String,
    pub para_colunas: Vec<String>,
    /// Deduzida pela convenção de nomes (`cliente_id` → `cliente`), e não do catálogo.
    pub inferida: bool,
    /// A ação ao apagar/alterar a referenciada: "CASCADE", "SET NULL", "SET DEFAULT",
    /// "RESTRICT" ou "" (NO ACTION, o padrão).
    pub ao_excluir: String,
    pub ao_atualizar: String,
    /// Postgres: "DEFERRABLE" ou "DEFERRABLE INITIALLY DEFERRED" (vazio: imediata).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub adiavel: String,
    /// `MATCH FULL`.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub completa: bool,
    /// Postgres: a FK é `NOT VALID` (as linhas que já existem não foram conferidas).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub nao_validada: bool,
    /// Postgres 15+: `ON DELETE SET NULL (b)` / `SET DEFAULT (b)`: só esses campos.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub so_campos: Vec<String>,
    /// Postgres: o comentário da FK (`COMMENT ON CONSTRAINT`).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub comentario: String,
}

/// As opções da visão, salvas com o diagrama.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Opcoes {
    /// Mostra as FKs inferidas pela convenção de nomes.
    pub mostrar_inferidas: bool,
    /// A tabela referenciada pode estar no plural (`cliente_id` → `clientes`).
    pub plural: bool,
    /// Sufixo da convenção (`_id`).
    pub sufixo: String,
    /// Mostra o schema no título do card.
    pub mostrar_schema: bool,
}

impl Default for Opcoes {
    fn default() -> Self {
        Opcoes {
            mostrar_inferidas: true,
            plural: true,
            sufixo: "_id".into(),
            mostrar_schema: false,
        }
    }
}

/// Quantos de cada lado: 1 ou muitos, e se o lado de muitos pode ficar sem (nulo).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cardinalidade {
    /// A FK é única (ou é a PK inteira): um para um.
    pub um_para_um: bool,
    /// A FK aceita nulo: a ligação é opcional (zero ou um do lado referenciado).
    pub opcional: bool,
}
// #endregion

// #region Consultas
impl Diagrama {
    /// Versão atual do formato do arquivo.
    pub const VERSAO: u32 = 1;

    // A tabela pelo identificador (`schema.nome`, ou só `nome` sem schema)
    pub fn tabela(&self, id: &str) -> Option<&Tabela> {
        self.tabelas.iter().find(|t| t.tem_id(id))
    }

    // A tabela pelo identificador, para mudar
    pub fn tabela_mut(&mut self, id: &str) -> Option<&mut Tabela> {
        self.tabelas.iter_mut().find(|t| t.tem_id(id))
    }

    // As ligações reais mais as inferidas (se ligadas), sem repetir uma real
    pub fn todas_ligacoes(&self) -> Vec<Ligacao> {
        let mut todas = self.ligacoes.clone();
        if self.opcoes.mostrar_inferidas {
            for inferida in crate::modulos::banco::inferencia::inferir(self) {
                todas.push(inferida);
            }
        }
        todas
    }

    // A cardinalidade de uma ligação, pelos campos da FK
    pub fn cardinalidade(&self, ligacao: &Ligacao) -> Cardinalidade {
        let Some(tabela) = self.tabela(&ligacao.de) else {
            return Cardinalidade {
                um_para_um: false,
                opcional: false,
            };
        };
        let colunas: Vec<&Coluna> = ligacao
            .de_colunas
            .iter()
            .filter_map(|n| tabela.coluna(n))
            .collect();
        let pks: Vec<&str> = tabela
            .colunas
            .iter()
            .filter(|c| c.pk)
            .map(|c| c.nome.as_str())
            .collect();
        let fk_e_pk = !pks.is_empty()
            && pks.len() == ligacao.de_colunas.len()
            && pks
                .iter()
                .all(|p| ligacao.de_colunas.iter().any(|c| c == p));
        let unica = colunas.len() == 1 && colunas[0].unico;
        Cardinalidade {
            um_para_um: fk_e_pk || unica,
            opcional: colunas.iter().any(|c| c.nulo),
        }
    }

    // Os schemas presentes, em ordem
    pub fn schemas(&self) -> Vec<String> {
        let mut lista: Vec<String> = self.tabelas.iter().map(|t| t.schema.clone()).collect();
        lista.sort();
        lista.dedup();
        lista
    }

    // Um nome de tabela novo que ainda não existe ("tabela_1", "tabela_2"...)
    pub fn nome_livre(&self, base: &str) -> String {
        (1..)
            .map(|n| format!("{base}_{n}"))
            .find(|nome| !self.tabelas.iter().any(|t| t.nome == *nome))
            .unwrap_or_else(|| base.to_string())
    }
}

impl Tabela {
    // O identificador da tabela no diagrama: `schema.nome` (ou só o nome sem schema)
    /// O identificador é este (o mesmo que `id() == id`, sem montar o texto: com milhares de
    /// tabelas, a busca pesava)
    pub fn tem_id(&self, id: &str) -> bool {
        if self.schema.is_empty() {
            return self.nome == id;
        }
        id.len() == self.schema.len() + 1 + self.nome.len()
            && id.starts_with(self.schema.as_str())
            && id.as_bytes()[self.schema.len()] == b'.'
            && id.ends_with(self.nome.as_str())
    }

    pub fn id(&self) -> String {
        if self.schema.is_empty() {
            self.nome.clone()
        } else {
            format!("{}.{}", self.schema, self.nome)
        }
    }

    // O campo pelo nome (sem diferenciar maiúsculas)
    pub fn coluna(&self, nome: &str) -> Option<&Coluna> {
        self.colunas
            .iter()
            .find(|c| c.nome.eq_ignore_ascii_case(nome))
    }
}
// #endregion

// #region Arquivo
// O diagrama em JSON legível (o arquivo versionável)
pub fn para_json(diagrama: &Diagrama) -> Result<String, String> {
    let mut copia = diagrama.clone();
    copia.versao = Diagrama::VERSAO;
    serde_json::to_string_pretty(&copia)
        .map_err(|e| format!("não foi possível gravar o diagrama: {e}"))
}

// O erro do leitor de JSON dito em português (o texto dele é em inglês)
fn erro_json(e: &serde_json::Error) -> String {
    use serde_json::error::Category;
    let onde = format!("linha {}, coluna {}", e.line(), e.column());
    match e.classify() {
        Category::Eof => format!("o arquivo acaba no meio ({onde}): está incompleto ou cortado"),
        Category::Syntax => format!("não é um JSON válido ({onde})"),
        Category::Data => format!("o conteúdo não tem o formato de um diagrama ({onde})"),
        Category::Io => "não foi possível ler o arquivo".to_string(),
    }
}

// Lê um diagrama salvo (recusa versão mais nova que a deste programa)
pub fn de_json(texto: &str) -> Result<Diagrama, String> {
    let diagrama: Diagrama = serde_json::from_str(texto).map_err(|e| {
        format!(
            "o arquivo não é um diagrama do AuraFetch: {}",
            erro_json(&e)
        )
    })?;
    if diagrama.versao > Diagrama::VERSAO {
        return Err(format!(
            "o diagrama é da versão {} do formato; este programa lê até a {}.",
            diagrama.versao,
            Diagrama::VERSAO
        ));
    }
    // A mesma tabela duas vezes (sem schema é o public; o nome sem aspas não diferencia
    // maiúsculas): o DDL sairia com dois CREATE TABLE
    let mut vistas = std::collections::BTreeSet::new();
    for t in &diagrama.tabelas {
        let schema = if t.schema.is_empty() {
            "public"
        } else {
            t.schema.as_str()
        };
        if !vistas.insert(format!(
            "{}.{}",
            schema.to_lowercase(),
            t.nome.to_lowercase()
        )) {
            return Err(format!(
                "o diagrama tem a tabela {}.{} duas vezes.",
                schema, t.nome
            ));
        }
    }
    Ok(diagrama)
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // QA r18: o diagrama cortado ou inválido é dito em português, sem o texto do serde
    #[test]
    fn json_invalido_em_portugues() {
        let e = de_json("{\"nome\": \"x\", \"tabelas\": [").unwrap_err();
        assert!(e.contains("acaba no meio") && !e.contains("EOF"), "{e}");
        let e = de_json("-x").unwrap_err();
        assert!(
            e.contains("não é um JSON válido") && !e.contains("invalid"),
            "{e}"
        );
    }

    // Tabela com campos (nome, nulo, pk)
    pub fn tabela(nome: &str, campos: &[(&str, bool, bool)]) -> Tabela {
        Tabela {
            schema: "public".into(),
            nome: nome.into(),
            colunas: campos
                .iter()
                .map(|(n, nulo, pk)| Coluna {
                    nome: (*n).into(),
                    tipo: "integer".into(),
                    nulo: *nulo,
                    pk: *pk,
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn json_ida_e_volta() {
        let d = Diagrama {
            nome: "x".into(),
            tabelas: vec![tabela("a", &[("id", false, true)])],
            ..Default::default()
        };
        let volta = de_json(&para_json(&d).unwrap()).unwrap();
        assert_eq!(volta.tabelas, d.tabelas);
        assert_eq!(volta.versao, Diagrama::VERSAO);
    }

    #[test]
    fn recusa_versao_nova() {
        assert!(de_json(r#"{"versao": 99}"#).is_err());
        assert!(de_json("isso não é json").is_err());
    }

    #[test]
    fn cardinalidade_pela_fk() {
        let mut d = Diagrama::default();
        d.tabelas.push(tabela(
            "pedido",
            &[("id", false, true), ("cliente_id", true, false)],
        ));
        d.tabelas
            .push(tabela("perfil", &[("usuario_id", false, true)]));
        let opcional = Ligacao {
            de: "public.pedido".into(),
            de_colunas: vec!["cliente_id".into()],
            ..Default::default()
        };
        assert_eq!(
            d.cardinalidade(&opcional),
            Cardinalidade {
                um_para_um: false,
                opcional: true
            }
        );
        let um = Ligacao {
            de: "public.perfil".into(),
            de_colunas: vec!["usuario_id".into()],
            ..Default::default()
        };
        assert_eq!(
            d.cardinalidade(&um),
            Cardinalidade {
                um_para_um: true,
                opcional: false
            }
        );
    }
}
// #endregion
