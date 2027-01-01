//! Modo QA: com AURAFETCH_QA_TOKEN, o campo de caminho aparece e Importar/Exportar usam o
//! caminho dele em vez do diálogo nativo (que o MCP não alcança). Sem token, o campo some.

use aura_fetch::generated::FrmHttp;
use aylis::prelude::handles::Handle;
use aylis::prelude::{Key, KeyEvent, Modifiers, PropValue};

// #region Teste
// Exporta e importa pelo caminho digitado, sem diálogo
#[test]
fn importa_e_exporta_por_caminho_no_modo_qa() {
    // SAFETY: este binário de teste tem um só teste; nada lê o ambiente em paralelo aqui
    unsafe {
        std::env::set_var("AURAFETCH_QA_TOKEN", "qa-teste-0123456789abcdef");
        let porta = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        std::env::set_var("AURAFETCH_QA_PORTA", porta.to_string());
    }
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
    assert_eq!(
        h.ui.get_prop(f.edtQaCaminho.id(), "visible").unwrap(),
        PropValue::Bool(true)
    );
    // O campo de QA não esconde o seletor de ambiente (QA r12)
    for (nome, id) in [
        ("cmbAmbiente", f.cmbAmbiente.id()),
        ("edtQaCaminho", f.edtQaCaminho.id()),
    ] {
        let altura = h.ui.absolute_rect(id).map_or(0.0, |r| r.height);
        assert!(altura >= 30.0, "{nome} com {altura} px");
    }

    let pasta = std::env::temp_dir().join(format!("aurafetch-qa-caminho-{}", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();
    let destino = pasta.join("export.json");
    h.ui.set_prop(
        f.edtQaCaminho.id(),
        "text",
        destino.to_string_lossy().to_string(),
    )
    .unwrap();
    assert!(h.ui.click(f.btnExportar.id()));
    h.settle();
    let texto = std::fs::read_to_string(&destino).expect("exportou sem diálogo");
    assert!(texto.contains("\"workspace\""));
    let aviso = |h: &aylis::headless::Headless| match h.ui.get_prop(f.lblColecaoAviso.id(), "text")
    {
        Ok(PropValue::String(t)) => t,
        outro => panic!("{outro:?}"),
    };
    assert!(
        aviso(&h).starts_with("✔ Exportado workspace \"Meu workspace\" (1 requisição) em "),
        "{}",
        aviso(&h)
    );
    // Gravado só para o dono (tem tokens e senhas)
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&destino).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
    // Exportar de novo no mesmo caminho pergunta antes; Cancelar não mexe no arquivo
    std::fs::write(&destino, "anterior").unwrap();
    assert!(h.ui.click(f.btnExportar.id()));
    h.settle();
    assert_eq!(
        h.ui.get_prop(f.pnlConfirma.id(), "visible").unwrap(),
        PropValue::Bool(true)
    );
    assert!(h.ui.click(f.btnConfirmaNao.id()));
    h.settle();
    assert_eq!(std::fs::read_to_string(&destino).unwrap(), "anterior");
    assert!(h.ui.click(f.btnExportar.id()));
    h.settle();
    assert!(h.ui.click(f.btnConfirmaSim.id()));
    h.settle();
    assert!(
        std::fs::read_to_string(&destino)
            .unwrap()
            .contains("\"workspace\"")
    );
    // Uma pasta no lugar do arquivo: mensagem em português
    h.ui.set_prop(
        f.edtQaCaminho.id(),
        "text",
        pasta.to_string_lossy().to_string(),
    )
    .unwrap();
    assert!(h.ui.click(f.btnExportar.id()));
    h.settle();
    assert_eq!(aviso(&h), "✖ Não exportou: é uma pasta, não um arquivo");
    h.ui.set_prop(
        f.edtQaCaminho.id(),
        "text",
        destino.to_string_lossy().to_string(),
    )
    .unwrap();

    // Importa o mesmo arquivo: entra um workspace a mais
    let antes = aura_fetch::modulos::http::armazenamento::arquivo_padrao().expect("pasta de dados");
    let contar = || {
        std::fs::read_to_string(&antes)
            .unwrap_or_default()
            .matches("\"type\": \"workspace\"")
            .count()
            + std::fs::read_to_string(&antes)
                .unwrap_or_default()
                .matches("\"type\":\"workspace\"")
                .count()
    };
    let n = contar();
    assert!(h.ui.click(f.btnImportar.id()));
    h.settle();
    h.advance(0.5);
    h.settle();
    // A gravação corre noutra thread
    aura_fetch::modulos::http::armazenamento::esperar_gravacoes();
    assert!(contar() > n, "importou sem diálogo");
    assert!(
        aviso(&h).starts_with("✔ 1 workspace importado"),
        "{}",
        aviso(&h)
    );
    // Erro de importação também fica à vista, em português
    h.ui.set_prop(
        f.edtQaCaminho.id(),
        "text",
        pasta.join("nao-existe.json").to_string_lossy().to_string(),
    )
    .unwrap();
    assert!(h.ui.click(f.btnImportar.id()));
    h.settle();
    assert!(
        aviso(&h).ends_with("o arquivo não existe."),
        "{}",
        aviso(&h)
    );

    // Caminho relativo: recusado (gravaria na pasta de trabalho do app), nada é criado
    h.ui.set_prop(f.edtQaCaminho.id(), "text", "rel-qa-teste.json")
        .unwrap();
    assert!(h.ui.click(f.btnExportar.id()));
    h.settle();
    assert!(
        aviso(&h).starts_with("✖ O caminho de QA precisa ser absoluto"),
        "{}",
        aviso(&h)
    );
    assert!(!std::path::Path::new("rel-qa-teste.json").exists());
    // Vazio: o aviso antigo não fica parecendo o resultado novo
    h.ui.set_prop(f.edtQaCaminho.id(), "text", "").unwrap();
    assert!(h.ui.click(f.btnExportar.id()));
    h.settle();
    assert!(aviso(&h).starts_with("Campo de QA vazio"), "{}", aviso(&h));

    std::fs::remove_dir_all(&pasta).ok();
    std::fs::remove_dir_all(antes.parent().unwrap()).ok();
}
// #endregion
