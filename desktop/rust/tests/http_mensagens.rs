//! Mensagens da coleção (QA r13): o export diz qual workspace e quantas requisições, a pasta
//! inexistente aparece como pasta, cancelar a substituição apaga o aviso antigo, e o "&" da
//! URL aparece na linha de erro (sem virar mnemônico).

use aura_fetch::generated::*;
use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use aylis::prelude::{Key, KeyEvent, Modifiers, PropValue};

// #region Auxiliares
// O texto de uma propriedade
fn texto(h: &Headless, id: aylis::prelude::ComponentId) -> String {
    match h.ui.get_prop(id, "text") {
        Ok(PropValue::String(t)) => t,
        outro => panic!("text: {outro:?}"),
    }
}

// Põe o texto e deixa os eventos de mudança rodarem
fn digitar(h: &mut Headless, id: aylis::prelude::ComponentId, valor: &str) {
    h.ui.set_prop(id, "text", valor).unwrap();
    h.settle();
}
// #endregion

// #region Teste
#[test]
fn mensagens_de_export_e_aviso() {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1280.0, 800.0);
    h.settle();
    h.press_with(KeyEvent {
        key: Key::Char('9'),
        modifiers: Modifiers {
            ctrl: true,
            ..Default::default()
        },
        ..Default::default()
    });
    h.settle();
    h.advance(0.3);
    let _ = h.render_rgba();
    let f = FrmHttp::components(&h.ui).expect("http");
    let exportar = |h: &mut Headless, caminho: String| {
        h.ui.with_form::<FrmHttp>(f.form.id(), move |form, ui| {
            form.dlgExportar_select(ui, form.dlgExportar, vec![caminho]);
        });
        h.settle();
    };
    let destino = std::env::temp_dir().join(format!("af-exp-{}.json", std::process::id()));
    let caminho = destino.to_string_lossy().to_string();

    // Diz o workspace e quantas requisições
    exportar(&mut h, caminho.clone());
    let aviso = texto(&h, f.lblColecaoAviso.id());
    assert_eq!(
        aviso,
        format!("✔ Exportado workspace \"Meu workspace\" (1 requisição) em {caminho}")
    );
    // Já existe: cancelar não deixa o "Exportado" anterior à vista
    exportar(&mut h, caminho.clone());
    assert_eq!(
        h.ui.get_prop(f.pnlConfirma.id(), "visible").unwrap(),
        PropValue::Bool(true)
    );
    assert_eq!(
        h.ui.get_prop(f.lblColecaoAviso.id(), "visible").unwrap(),
        PropValue::Bool(false)
    );
    assert!(h.ui.click(f.btnConfirmaNao.id()));
    h.settle();
    assert_eq!(
        h.ui.get_prop(f.lblColecaoAviso.id(), "visible").unwrap(),
        PropValue::Bool(false)
    );
    std::fs::remove_file(&destino).ok();
    // Pasta que não existe
    let sem_pasta = std::env::temp_dir().join("af-naoexiste-xyz/x.json");
    exportar(&mut h, sem_pasta.to_string_lossy().to_string());
    let aviso = texto(&h, f.lblColecaoAviso.id());
    assert!(
        aviso.starts_with("✖ Não exportou: a pasta \"")
            && aviso.ends_with("af-naoexiste-xyz\" não existe"),
        "{aviso}"
    );

    // "&" na linha de erro: o texto chega inteiro e o rótulo não usa mnemônico
    digitar(&mut h, f.edtUrl.id(), "sem-esquema/x");
    digitar(&mut h, f.memParams.id(), "a=1\nb=dois");
    assert!(h.ui.click(f.btnEnviar.id()));
    h.settle();
    assert!(
        texto(&h, f.lblAviso.id()).contains("?a=1&b=dois"),
        "{}",
        texto(&h, f.lblAviso.id())
    );
    for rotulo in [
        f.lblAviso.id(),
        f.lblColecaoAviso.id(),
        f.lblStatus.id(),
        f.lblConfirma.id(),
    ] {
        assert_eq!(
            h.ui.get_prop(rotulo, "show_mnemonic").unwrap(),
            PropValue::Bool(false)
        );
    }
    let arquivo =
        aura_fetch::modulos::http::armazenamento::arquivo_padrao().expect("pasta de dados");
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}
// #endregion
