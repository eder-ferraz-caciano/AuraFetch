//! O log de auditoria: cada chamada do MCP (e cada decisão sobre propostas) fica gravada.

use aylis::db::Db;

use super::erro;

/// Uma linha do log.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Registro {
    pub id: i64,
    pub quando: String,
    pub origem: String,
    pub ferramenta: String,
    pub argumentos: String,
    pub resultado: String,
}

/// O tamanho máximo gravado de argumentos e resultado (o log não cresce sem limite).
const LIMITE: usize = 4000;

// #region Auditoria
// Grava uma linha
pub fn registrar(
    db: &Db,
    origem: &str,
    ferramenta: &str,
    argumentos: &str,
    resultado: &str,
) -> Result<(), String> {
    db.execute(
        "insert into auditoria (origem, ferramenta, argumentos, resultado) values (:o, :f, :a, :r)",
        &[
            ("o", &origem),
            ("f", &ferramenta),
            ("a", &cortar(argumentos)),
            ("r", &cortar(resultado)),
        ],
    )
    .map_err(erro)?;
    Ok(())
}

// As últimas linhas, da mais nova para a mais velha
pub fn ultimos(db: &Db, quantos: i64) -> Result<Vec<Registro>, String> {
    let linhas = db
        .query("select id, coalesce(datetime(quando, 'localtime'), quando) as quando, origem, ferramenta, argumentos, resultado from auditoria order by id desc limit :n", &[("n", &quantos.clamp(1, 1000))])
        .map_err(erro)?;
    linhas
        .iter()
        .map(|l| {
            Ok(Registro {
                id: l.get("id").map_err(erro)?,
                quando: l.get("quando").map_err(erro)?,
                origem: l.get("origem").map_err(erro)?,
                ferramenta: l.get("ferramenta").map_err(erro)?,
                argumentos: l.get("argumentos").map_err(erro)?,
                resultado: l.get("resultado").map_err(erro)?,
            })
        })
        .collect()
}

// Corta o texto no limite, sem partir um caractere
fn cortar(texto: &str) -> String {
    if texto.len() <= LIMITE {
        return texto.to_string();
    }
    let mut fim = LIMITE;
    while !texto.is_char_boundary(fim) {
        fim -= 1;
    }
    format!("{}…", &texto[..fim])
}
// #endregion
