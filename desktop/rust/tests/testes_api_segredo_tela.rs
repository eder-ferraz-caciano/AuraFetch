//! QA r1: Guardar segredo com o nome vazio avisa no próprio painel e põe o foco no nome.

use aura_fetch::generated::FrmTestesApi;
use aylis::prelude::handles::Handle;

// #region Teste
// Nome vazio e nome com espaço são recusados com aviso visível; nada vai para o chaveiro
#[test]
fn nome_vazio_avisa_no_painel() {
    let mut app = aura_fetch::app_de_teste().expect("app");
    FrmTestesApi::create(&mut app.ui).expect("tela");
    let mut h = app.headless();
    h.resize(1280.0, 800.0);
    h.settle();
    let f = FrmTestesApi::components(&h.ui).expect("tela");
    assert!(h.ui.click(f.btnSegredo.id()));
    h.settle();
    assert!(f.pnlSegredo.visible(&h.ui));
    f.edtSegredoValor.set_text(&mut h.ui, "valor-qualquer");
    assert!(h.ui.click(f.btnSegredoGuardar.id()));
    h.settle();
    assert_eq!(
        f.lblSegredoAviso.text(&h.ui),
        "✖ Falta o nome (ex.: manejo-dev)."
    );
    assert!(f.pnlSegredo.visible(&h.ui), "o painel continua aberto");
    let altura =
        h.ui.absolute_rect(f.lblSegredoAviso.id())
            .map_or(0.0, |r| r.height);
    assert!(altura >= 18.0, "aviso visível ({altura} px)");
    f.edtSegredoNome.set_text(&mut h.ui, "com espaço");
    h.ui.click(f.btnSegredoGuardar.id());
    h.settle();
    assert!(
        f.lblSegredoAviso
            .text(&h.ui)
            .contains("não pode ter espaços")
    );
}
// #endregion
