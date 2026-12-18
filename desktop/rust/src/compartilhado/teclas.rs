//! O Enter num campo com uma ação principal (Analisar, Testar, Ping) clica o botão dela.

use aylis::prelude::*;

// #region Enter
// Enter sem modificador: agenda o clique no botão (fora do evento de tecla) e engole a tecla
pub fn enter_clica(ui: &mut Ui, tecla: &KeyEvent, botao: ComponentId) {
    let m = tecla.modifiers;
    if tecla.key == Key::Enter && !(m.ctrl || m.alt || m.shift || m.meta) {
        // O clique roda depois: mexer nos componentes do mesmo form dentro do evento-pergunta
        // da tecla faz o Aylis adiar eventos (lição dos atalhos globais)
        ui.poster().post(move |ui| {
            ui.click(botao);
        });
        ui.suppress_key();
    }
}
// #endregion
