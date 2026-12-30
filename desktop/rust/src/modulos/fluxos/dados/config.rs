//! As preferências do Fluxos no próprio SQLite (o MCP lê daqui se está ligado).

use aylis::db::Db;

use super::erro;

/// A chave que liga o MCP (desligado sem ela).
pub const MCP_LIGADO: &str = "mcp_ligado";

// #region Config
// O valor de uma chave
pub fn ler(db: &Db, chave: &str) -> Result<Option<String>, String> {
    db.value(
        "select valor from config where chave = :c",
        &[("c", &chave)],
    )
    .map_err(erro)
}

// Grava uma chave
pub fn gravar(db: &Db, chave: &str, valor: &str) -> Result<(), String> {
    db.execute("insert into config (chave, valor) values (:c, :v) on conflict(chave) do update set valor = excluded.valor", &[("c", &chave), ("v", &valor)]).map_err(erro)?;
    Ok(())
}

// O MCP está ligado (padrão: não)
pub fn mcp_ligado(db: &Db) -> Result<bool, String> {
    Ok(ler(db, MCP_LIGADO)?.as_deref() == Some("1"))
}
// #endregion
