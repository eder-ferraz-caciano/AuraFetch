//! Erros inesperados (panic) em handlers: o Aylis segura o panic e devolve o form ao estado
//! normal; aqui o erro também vai para o log e aparece na tela como aviso de erro, em vez de
//! sumir em silêncio.

use std::sync::Mutex;

use aylis::prelude::*;

// #region Fila de erros
/// Os panics ainda não mostrados (a mensagem e o lugar).
static PENDENTES: Mutex<Vec<String>> = Mutex::new(Vec::new());

// Instala o gancho de panic: mantém a saída padrão no stderr e guarda a mensagem para a tela
pub fn instalar() {
    let padrao = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        padrao(info);
        let texto = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "erro sem mensagem".into());
        let lugar = info
            .location()
            .map(|l| {
                format!(
                    " ({}:{})",
                    l.file().rsplit('/').next().unwrap_or(""),
                    l.line()
                )
            })
            .unwrap_or_default();
        eprintln!("aurafetch[erro] {texto}{lugar}");
        if let Ok(mut fila) = PENDENTES.lock() {
            if fila.len() < 20 {
                fila.push(format!("{texto}{lugar}"));
            }
        }
    }));
}

// Mostra os erros guardados como aviso (vários juntos viram um aviso só)
pub fn mostrar_pendentes(ui: &mut Ui) {
    let erros: Vec<String> = PENDENTES
        .lock()
        .map(|mut f| std::mem::take(&mut *f))
        .unwrap_or_default();
    match erros.len() {
        0 => {}
        1 => super::avisos::erro(ui, "Erro interno", &erros[0]),
        n => super::avisos::erro(ui, &format!("{n} erros internos"), &erros[n - 1]),
    }
}

// Só para testes: um panic dentro de um handler do frmPrincipal, como um bug faria
pub fn provocar_panic_de_teste(ui: &mut Ui) {
    let Some(principal) = crate::generated::FrmPrincipal::components(ui) else {
        return;
    };
    use aylis::prelude::handles::Handle;
    let id = principal.btnTema.id();
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        ui.with_form::<crate::generated::FrmPrincipal>(id, |_, _| panic!("panic de teste"));
    }));
}
// #endregion
