//! As posições (e o estilo) dos nós de cada visão.

use std::collections::BTreeMap;

use aylis::db::Db;

use super::erro;

/// Onde fica cada nó: a chave do nó (`t:animal`, `a:12`, `p:4`) → (x, y, estilo).
pub type Posicoes = BTreeMap<String, (f32, f32, String)>;

// #region Layout
// As posições gravadas de uma visão
pub fn ler(db: &Db, projeto: i64, visao: &str) -> Result<Posicoes, String> {
    let linhas = db
        .query(
            "select no, x, y, estilo from layout where projeto_id = :p and visao = :v",
            &[("p", &projeto), ("v", &visao)],
        )
        .map_err(erro)?;
    let mut mapa = Posicoes::new();
    for l in &linhas {
        let x: f64 = l.get("x").map_err(erro)?;
        let y: f64 = l.get("y").map_err(erro)?;
        mapa.insert(
            l.get("no").map_err(erro)?,
            (x as f32, y as f32, l.get("estilo").map_err(erro)?),
        );
    }
    Ok(mapa)
}

// Grava as posições da visão inteira (troca as antigas)
pub fn gravar(db: &Db, projeto: i64, visao: &str, posicoes: &Posicoes) -> Result<(), String> {
    db.transaction(|db| -> Result<(), String> {
        db.execute("delete from layout where projeto_id = :p and visao = :v", &[("p", &projeto), ("v", &visao)]).map_err(erro)?;
        for (no, (x, y, estilo)) in posicoes {
            if !x.is_finite() || !y.is_finite() {
                continue;
            }
            db.execute(
                "insert into layout (projeto_id, visao, no, x, y, estilo) values (:p, :v, :n, :x, :y, :e)",
                &[("p", &projeto), ("v", &visao), ("n", no), ("x", &(*x as f64)), ("y", &(*y as f64)), ("e", estilo)],
            )
            .map_err(erro)?;
        }
        Ok(())
    })
}

// Esquece o layout da visão (volta ao automático)
pub fn limpar(db: &Db, projeto: i64, visao: &str) -> Result<(), String> {
    db.execute(
        "delete from layout where projeto_id = :p and visao = :v",
        &[("p", &projeto), ("v", &visao)],
    )
    .map_err(erro)?;
    Ok(())
}
// #endregion
