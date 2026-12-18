//! Estados de uma área de resultado: vazio, carregando, erro ou o conteúdo pronto. Um
//! EmptyState fica no lugar do conteúdo enquanto não há o que mostrar.

use aylis::prelude::*;

// #region Estados
/// O que a área mostra agora.
pub enum Estado<'a> {
    /// Nada aberto: o título e o texto do form (o que está no EmptyState do JSON).
    Vazio {
        titulo: &'a str,
        texto: &'a str,
        icone: &'a str,
    },
    /// Trabalhando em segundo plano.
    Carregando(&'a str),
    /// Deu errado: a mensagem fica à vista, com o ícone de erro.
    Erro(&'a str),
    /// Aviso neutro com um botão de ação (o `on_action` do EmptyState).
    Info {
        titulo: &'a str,
        texto: &'a str,
        acao: &'a str,
    },
    /// Pronto: esconde o EmptyState e mostra o conteúdo.
    Pronto,
}

// Troca o EmptyState `vazio` e o `conteudo` conforme o estado
pub fn mostrar(ui: &mut Ui, vazio: ComponentId, conteudo: ComponentId, estado: Estado) {
    let mut acao = String::new();
    let (icone, titulo, texto) = match estado {
        Estado::Pronto => {
            let _ = ui.set_prop(vazio, "visible", false);
            let _ = ui.set_prop(conteudo, "visible", true);
            return;
        }
        Estado::Vazio {
            titulo,
            texto,
            icone,
        } => (icone.to_string(), titulo.to_string(), texto.to_string()),
        Estado::Carregando(texto) => (
            "material:hourglass_top".into(),
            "Carregando…".into(),
            texto.to_string(),
        ),
        Estado::Info {
            titulo,
            texto,
            acao: botao,
        } => {
            acao = botao.to_string();
            (
                "material:schedule".into(),
                titulo.to_string(),
                texto.to_string(),
            )
        }
        Estado::Erro(texto) => (
            "material:error".into(),
            "Não deu certo".into(),
            texto.to_string(),
        ),
    };
    let _ = ui.set_prop(conteudo, "visible", false);
    let _ = ui.set_prop(vazio, "visible", true);
    let _ = ui.set_prop(vazio, "icon", icone);
    let _ = ui.set_prop(vazio, "title", titulo);
    let _ = ui.set_prop(vazio, "text", texto);
    let _ = ui.set_prop(vazio, "action", acao);
}
// #endregion
