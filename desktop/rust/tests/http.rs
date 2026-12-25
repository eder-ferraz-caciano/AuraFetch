//! HTTP de ponta a ponta, sem janela: abre pelo Ctrl+9, edita a requisição de exemplo (URL com
//! path param, query, método, corpo e auth), envia a um servidor local e confere a resposta,
//! o arquivo gravado (0600) e o estado dos botões.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::{Duration, Instant};

use aura_fetch::generated::*;
use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use aylis::prelude::{Key, KeyEvent, Modifiers, PropValue};

// #region Auxiliares
// Servidor de um pedido: responde JSON com o que recebeu (linha, auth, corpo)
fn servidor() -> (u16, std::thread::JoinHandle<()>) {
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    let t = std::thread::spawn(move || {
        let (mut c, _) = ouvinte.accept().unwrap();
        c.set_read_timeout(Some(Duration::from_millis(500)))
            .unwrap();
        let mut recebido = Vec::new();
        let mut buf = [0u8; 4096];
        while let Ok(n) = c.read(&mut buf) {
            if n == 0 {
                break;
            }
            recebido.extend_from_slice(&buf[..n]);
            let texto = String::from_utf8_lossy(&recebido).to_string();
            if let Some(fim) = texto.find("\r\n\r\n") {
                let tamanho = texto
                    .lines()
                    .find_map(|l| {
                        l.to_ascii_lowercase()
                            .strip_prefix("content-length:")
                            .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                    })
                    .unwrap_or(0);
                if recebido.len() >= fim + 4 + tamanho {
                    break;
                }
            }
        }
        let texto = String::from_utf8_lossy(&recebido).to_string();
        let linha = texto.lines().next().unwrap_or("").to_string();
        let auth = texto
            .lines()
            .find_map(|l| {
                l.strip_prefix("authorization: ")
                    .or_else(|| l.strip_prefix("Authorization: "))
            })
            .unwrap_or("")
            .to_string();
        let corpo = texto
            .split_once("\r\n\r\n")
            .map(|(_, c)| c.to_string())
            .unwrap_or_default();
        let cabecalhos = texto
            .split_once("\r\n\r\n")
            .map(|(c, _)| c.to_ascii_lowercase())
            .unwrap_or_default();
        let json = serde_json::json!({ "linha": linha, "auth": auth, "corpo": corpo, "cabecalhos": cabecalhos }).to_string();
        write!(c, "HTTP/1.1 201 Created\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{json}", json.len()).unwrap();
    });
    (porta, t)
}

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
// Edita, envia e vê a resposta; a coleção fica gravada só para o usuário
#[test]
fn editar_enviar_e_gravar() {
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
    assert_eq!(texto(&h, f.edtNome.id()), "Exemplo: buscar um todo");

    let (porta, servidor) = servidor();
    digitar(
        &mut h,
        f.edtUrl.id(),
        &format!("http://127.0.0.1:{porta}/users/:id"),
    );
    digitar(&mut h, f.memParams.id(), "q = a b\n:id = 7\n# off = 1");
    f.cmbMetodo.set_item_index(&mut h.ui, 1);
    h.settle();
    digitar(&mut h, f.memCorpo.id(), "{\"x\": 1}");
    f.cmbAuth.set_item_index(&mut h.ui, 2);
    h.settle();
    digitar(&mut h, f.edtAuth1.id(), "tok123");

    assert!(h.ui.click(f.btnEnviar.id()));
    let inicio = Instant::now();
    while !texto(&h, f.lblStatus.id()).starts_with('✔')
        && inicio.elapsed() < Duration::from_secs(10)
    {
        h.advance(0.05);
        std::thread::sleep(Duration::from_millis(20));
    }
    servidor.join().unwrap();
    let status = texto(&h, f.lblStatus.id());
    assert!(status.starts_with("✔ 201 Created ·"), "{status}");
    let corpo: serde_json::Value =
        serde_json::from_str(&texto(&h, f.memResposta.id())).expect("json formatado");
    assert_eq!(corpo["linha"], "POST /users/7?q=a%20b HTTP/1.1");
    assert_eq!(corpo["auth"], "Bearer tok123");
    assert_eq!(corpo["corpo"], "{\"x\": 1}");
    assert_eq!(
        h.ui.get_prop(f.btnCopiarResposta.id(), "enabled").unwrap(),
        PropValue::Bool(true)
    );

    // Com AURAFETCH_FOTOS, guarda a tela com a resposta (para conferir o visual)
    if let Ok(etapa) = std::env::var("AURAFETCH_FOTOS") {
        let pasta = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../docs/design/desktop")
            .join(etapa);
        std::fs::create_dir_all(&pasta).unwrap();
        h.save_png(pasta.join("http-resposta.png")).unwrap();
    }

    // A gravação vem depois de uma pausa; o arquivo tem a edição e o histórico
    h.advance(1.0);
    h.settle();
    let arquivo =
        aura_fetch::modulos::http::armazenamento::arquivo_padrao().expect("pasta de dados");
    let banco = aura_fetch::modulos::http::armazenamento::carregar(&arquivo).unwrap();
    let w = &banco.collection[0];
    let r = w.children.as_ref().unwrap()[0].request.as_ref().unwrap();
    assert_eq!(
        (r.method.as_str(), r.auth.tipo.as_str()),
        ("POST", "bearer")
    );
    assert_eq!(r.params[0].value, "7");
    assert!(!r.query_params[1].enabled);
    assert_eq!(w.workspace_config.as_ref().unwrap().history[0].status, 201);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&arquivo).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}
// #endregion
