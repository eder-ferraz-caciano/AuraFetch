//! O Enter num campo com uma ação principal (Analisar, Testar, Ping) clica o botão dela.

use aylis::prelude::*;

// #region Ajuda
/// O texto do painel de atalhos (F1 ou Ctrl+/).
pub const AJUDA: &str = "\
EM TODO O APP
Ctrl+K — buscar ferramenta ou comando
Ctrl+1 … Ctrl+9 — abrir a ferramenta do trilho · Ctrl+0 — Banco · Ctrl+T — Testes de API
Ctrl+Enter — ação principal da tela (Enviar, Gerar, Ping, Testar)
Esc — fechar o painel aberto ou cancelar o que está rodando
Ctrl+Shift+L — tema claro ou escuro
F1 ou Ctrl+/ — esta lista

CAMPOS COM UMA AÇÃO (Enter)
Rede — Ping ou Testar porta · RTSP — Testar · Ingest — Gerar
HTTP — Enviar (na URL) · Etiquetas — Imprimir (no IP da impressora)

HTTP
Delete — excluir o item escolhido na coleção (pede confirmação)
Esc — cancelar o envio em andamento

EDITORES DE TEXTO
Ctrl+F — buscar · Ctrl+Z / Ctrl+Y — desfazer / refazer";
// #endregion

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

// #region Foco
// Desliga o botão durante o trabalho. O foco dele iria para o próximo botão, e um segundo
// Espaço acionaria outra coisa: fica em `abrigo` até `liberar`. Devolve se o foco era dele
pub fn ocupar(ui: &mut Ui, form: ComponentId, botao: ComponentId, abrigo: ComponentId) -> bool {
    let tinha = ui.focused(form) == Some(botao);
    if tinha {
        ui.set_focus(abrigo);
    }
    let _ = ui.set_prop(botao, "enabled", false);
    tinha
}

// Religa o botão e devolve o foco, se ninguém o levou para outro lugar
pub fn liberar(
    ui: &mut Ui,
    form: ComponentId,
    botao: ComponentId,
    abrigo: ComponentId,
    tinha: bool,
) {
    let _ = ui.set_prop(botao, "enabled", true);
    if tinha && ui.focused(form).is_none_or(|f| f == abrigo) {
        ui.set_focus(botao);
    }
}
// #endregion
