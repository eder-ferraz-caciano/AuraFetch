//! Os temas do app (escuro e claro) e a troca entre eles em tempo de execução.

use aylis::prelude::*;

// #region Temas
/// O tema escuro, o padrão do projeto.
const ESCURO: &str = include_str!("../../../themes/aurafetch-dark.json");
/// O tema claro.
const CLARO: &str = include_str!("../../../themes/aurafetch-light.json");

// O tema em uso é o escuro?
pub fn escuro(ui: &Ui) -> bool {
    ui.theme().dark
}

// Aplica o tema escuro ou o claro em todo o app
pub fn aplicar(ui: &mut Ui, escuro: bool) -> Result<(), String> {
    let json = if escuro { ESCURO } else { CLARO };
    let tema = aylis::json::load_theme(json).map_err(|e| format!("tema: {e}"))?;
    ui.set_theme(tema);
    ui.invalidate();
    Ok(())
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn os_dois_temas_carregam() {
        assert!(aylis::json::load_theme(ESCURO).unwrap().dark);
        assert!(!aylis::json::load_theme(CLARO).unwrap().dark);
    }
}
// #endregion
