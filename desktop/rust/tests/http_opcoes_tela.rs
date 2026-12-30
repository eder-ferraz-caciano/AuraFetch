//! A tela do HTTP com as abas novas, sem janela, contra um servidor local (127.0.0.1, dados
//! fictícios): Testes da requisição, cookies do workspace, Opções gravadas, OAuth 2 "Obter
//! token", Abrir habilitado para PDF e Baixar… direto para arquivo.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::{Duration, Instant};

use aura_fetch::generated::*;
use aylis::headless::Headless;
use aylis::prelude::handles::Handle;
use aylis::prelude::{EventArgs, Key, KeyEvent, Modifiers, PropValue};

// #region Servidor
// Lê um pedido inteiro (cabeçalhos e corpo pelo Content-Length)
fn ler_pedido(c: &mut TcpStream) -> String {
    c.set_read_timeout(Some(Duration::from_millis(500))).ok();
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
    String::from_utf8_lossy(&recebido).to_string()
}

// Responde com status, tipo, cabeçalhos extras e corpo
fn responder(c: &mut TcpStream, tipo: &str, extras: &str, corpo: &[u8]) {
    let _ = write!(
        c,
        "HTTP/1.1 200 OK\r\nContent-Type: {tipo}\r\n{extras}Content-Length: {}\r\nConnection: close\r\n\r\n",
        corpo.len()
    );
    let _ = c.write_all(corpo);
}

// Servidor de várias rotas, uma conexão por pedido, até o teste acabar
fn servidor() -> u16 {
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for conexao in ouvinte.incoming() {
            let Ok(mut c) = conexao else { break };
            let pedido = ler_pedido(&mut c);
            let linha = pedido.lines().next().unwrap_or("").to_string();
            let caminho = linha.split(' ').nth(1).unwrap_or("/").to_string();
            let cabecalhos = pedido
                .split_once("\r\n\r\n")
                .map(|(h, _)| h.to_ascii_lowercase())
                .unwrap_or_default();
            match caminho.as_str() {
                "/login" => responder(
                    &mut c,
                    "application/json",
                    "Set-Cookie: sessao=abc123; Path=/; Max-Age=3600\r\n",
                    br#"{"id":7,"ok":true}"#,
                ),
                "/token" => responder(
                    &mut c,
                    "application/json",
                    "",
                    br#"{"access_token":"tok-ficticio","token_type":"Bearer","expires_in":60}"#,
                ),
                "/pdf" => responder(&mut c, "application/pdf", "", b"%PDF-1.4\n%%EOF\n"),
                "/pdf2" => responder(
                    &mut c,
                    "application/pdf",
                    "",
                    b"%PDF-1.7\n<< /Type /Page >>\n<< /Title (Fatura ficticia) >>\n%%EOF\n",
                ),
                "/html" => responder(
                    &mut c,
                    "text/html; charset=utf-8",
                    "",
                    "<html><head><script>alert(1)</script></head><body><h1>Olá</h1><p>Texto <a href=\"/x\">aqui</a></p></body></html>".as_bytes(),
                ),
                "/grande" => responder(&mut c, "application/octet-stream", "", &vec![7u8; 300_000]),
                _ => {
                    let json = serde_json::json!({ "linha": linha, "cabecalhos": cabecalhos })
                        .to_string();
                    responder(&mut c, "application/json", "", json.as_bytes());
                }
            }
        }
    });
    porta
}
// #endregion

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

// Espera até a condição valer (10 s no máximo)
fn esperar(h: &mut Headless, mut pronto: impl FnMut(&Headless) -> bool) {
    let inicio = Instant::now();
    while !pronto(h) && inicio.elapsed() < Duration::from_secs(10) {
        h.advance(0.05);
        std::thread::sleep(Duration::from_millis(20));
    }
}

// Clica Enviar e espera a resposta
fn enviar(h: &mut Headless, f: &FrmHttpComponents) {
    assert!(h.ui.click(f.btnEnviar.id()));
    h.settle();
    esperar(h, |h| texto(h, f.lblStatus.id()).starts_with('✔'));
}

// Booleano de uma propriedade
fn booleano(h: &Headless, id: aylis::prelude::ComponentId, prop: &str) -> bool {
    matches!(h.ui.get_prop(id, prop), Ok(PropValue::Bool(true)))
}

// Guarda a tela, com AURAFETCH_FOTOS
fn foto(h: &mut Headless, nome: &str) {
    if let Ok(etapa) = std::env::var("AURAFETCH_FOTOS") {
        let pasta = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../docs/design/desktop")
            .join(etapa);
        std::fs::create_dir_all(&pasta).unwrap();
        h.settle();
        let _ = h.render_rgba();
        h.save_png(pasta.join(nome)).unwrap();
    }
}
// #endregion

// #region Teste
// Testes, cookies, opções, OAuth 2, Abrir e Baixar pela tela
#[test]
fn abas_novas_da_requisicao() {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1280.0, 860.0);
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
    let porta = servidor();
    let base = format!("http://127.0.0.1:{porta}");

    // Testes da requisição: o placar aparece na aba e no console
    digitar(&mut h, f.edtUrl.id(), &format!("{base}/login"));
    f.tabRequisicao.set_tab_index(&mut h.ui, 4);
    h.settle();
    digitar(
        &mut h,
        f.memTestes.id(),
        "espera status = 200\nespera json id = 7\nespera json id = 8",
    );
    enviar(&mut h, &f);
    let placar = texto(&h, f.lblTestes.id());
    assert!(placar.starts_with("Testes: 2 de 3 passaram"), "{placar}");
    assert!(texto(&h, f.memConsole.id()).contains("Testes: 2 de 3"));
    foto(&mut h, "http-testes.png");

    // O cookie do /login vai no envio seguinte
    digitar(&mut h, f.memTestes.id(), "");
    digitar(&mut h, f.edtUrl.id(), &format!("{base}/eco"));
    enviar(&mut h, &f);
    let corpo: serde_json::Value =
        serde_json::from_str(&texto(&h, f.memResposta.id())).expect("json");
    assert!(
        corpo["cabecalhos"].as_str().unwrap_or("").contains("cookie: sessao=abc123"),
        "{corpo}"
    );

    // Opções: sem cookies, o mesmo envio sai sem o Cookie; o resto fica gravado
    f.tabRequisicao.set_tab_index(&mut h.ui, 5);
    h.settle();
    h.ui.set_prop(f.chkCookies.id(), "checked", false).unwrap();
    h.ui.set_prop(f.chkRedirecionar.id(), "checked", false).unwrap();
    h.ui.set_prop(f.nbxTimeout.id(), "value", 4000.0).unwrap();
    h.settle();
    digitar(&mut h, f.edtProxy.id(), "");
    assert!(!booleano(&h, f.nbxMaxRedir.id(), "enabled"));
    foto(&mut h, "http-opcoes.png");
    enviar(&mut h, &f);
    let corpo: serde_json::Value =
        serde_json::from_str(&texto(&h, f.memResposta.id())).expect("json");
    assert!(
        !corpo["cabecalhos"].as_str().unwrap_or("").contains("cookie:"),
        "{corpo}"
    );

    // OAuth 2: Obter token preenche o Access token
    f.tabRequisicao.set_tab_index(&mut h.ui, 2);
    f.cmbAuth.set_item_index(&mut h.ui, 5);
    h.settle();
    assert!(booleano(&h, f.pnlOAuth2.id(), "visible"));
    digitar(&mut h, f.edtOAuthUrl.id(), &format!("{base}/token"));
    digitar(&mut h, f.edtOAuthId.id(), "cliente-ficticio");
    digitar(&mut h, f.edtOAuthSegredo.id(), "segredo-ficticio");
    assert!(h.ui.click(f.btnObterToken.id()));
    h.settle();
    esperar(&mut h, |h| texto(h, f.edtAuth1.id()) == "tok-ficticio");
    assert_eq!(texto(&h, f.edtAuth1.id()), "tok-ficticio");
    foto(&mut h, "http-oauth2.png");

    // PDF: Abrir fica habilitado (o clique abriria o programa do sistema)
    digitar(&mut h, f.edtUrl.id(), &format!("{base}/pdf"));
    enviar(&mut h, &f);
    assert!(booleano(&h, f.btnAbrirResposta.id(), "enabled"));

    // Baixar… grava o corpo inteiro no arquivo escolhido
    let destino = std::env::temp_dir().join(format!("aurafetch-baixar-{}.bin", std::process::id()));
    digitar(&mut h, f.edtUrl.id(), &format!("{base}/grande"));
    h.ui.fire(
        f.dlgBaixar.id(),
        "on_select",
        &EventArgs::List(vec![destino.to_string_lossy().to_string()]),
    );
    h.settle();
    esperar(&mut h, |h| texto(h, f.lblStatus.id()).contains("gravados em"));
    assert!(texto(&h, f.lblStatus.id()).contains("gravados em"), "{}", texto(&h, f.lblStatus.id()));
    assert_eq!(std::fs::metadata(&destino).unwrap().len(), 300_000);
    assert_eq!(texto(&h, f.btnBaixar.id()), "Baixar…");
    std::fs::remove_file(&destino).ok();

    // As opções e o OAuth ficam gravados na requisição
    h.advance(1.0);
    h.settle();
    let arquivo =
        aura_fetch::modulos::http::armazenamento::arquivo_padrao().expect("pasta de dados");
    let banco = aura_fetch::modulos::http::armazenamento::carregar(&arquivo).unwrap();
    let r = banco.collection[0].children.as_ref().unwrap()[0]
        .request
        .as_ref()
        .unwrap();
    assert_eq!(r.options.cookies, Some(false));
    assert_eq!(r.options.follow_redirects, Some(false));
    assert_eq!(r.options.timeout_ms, Some(4000));
    let oauth = r.auth.oauth2_config.as_ref().unwrap();
    assert_eq!(oauth.client_id, "cliente-ficticio");
    // Segredo e token vão para o chaveiro, nunca para o workspace.json
    assert!(!oauth.access_token.contains("tok-ficticio"));
    assert!(!{ aura_fetch::modulos::http::armazenamento::esperar_gravacoes(); std::fs::read_to_string(&arquivo) }.unwrap().contains("segredo-ficticio"));

    // Cookies do workspace: a aba lista o da sessão e o Limpar apaga
    let arvore = h.ui.absolute_rect(f.trvColecao.id()).expect("árvore");
    h.click_at(arvore.x + 80.0, arvore.y + 16.0);
    h.settle();
    f.tabWorkspace.set_tab_index(&mut h.ui, 3);
    h.settle();
    assert!(texto(&h, f.memCookies.id()).contains("sessao"), "{}", texto(&h, f.memCookies.id()));
    foto(&mut h, "http-cookies.png");
    assert!(h.ui.click(f.btnLimparCookies.id()));
    h.settle();
    assert_eq!(texto(&h, f.memCookies.id()), "Nenhum cookie guardado.");
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}

// URL ↔ query, sugestões de header, renomear, menu do item, Resumo e prévia de HTML/PDF
#[test]
fn paridade_da_tela() {
    let mut h = aura_fetch::app_de_teste().expect("app").headless();
    h.resize(1280.0, 860.0);
    h.settle();
    h.press_with(KeyEvent {
        key: Key::Char('9'),
        modifiers: Modifiers { ctrl: true, ..Default::default() },
        ..Default::default()
    });
    h.settle();
    h.advance(0.3);
    let _ = h.render_rgba();
    let f = FrmHttp::components(&h.ui).expect("http");
    let porta = servidor();
    let base = format!("http://127.0.0.1:{porta}");

    // URL -> Params: a query aparece decodificada; Params -> URL: ordem e encoding mantidos
    digitar(&mut h, f.edtUrl.id(), &format!("{base}/eco?b=2&a=caf%C3%A9+x"));
    let params = texto(&h, f.memParams.id());
    assert!(params.contains("b = 2") && params.contains("a = café x"), "{params}");
    digitar(&mut h, f.memParams.id(), &format!("{params}\nnovo = a b&c"));
    assert_eq!(
        texto(&h, f.edtUrl.id()),
        format!("{base}/eco?b=2&a=caf%C3%A9+x&novo=a%20b%26c")
    );
    // Sai uma vez só (não duplica pela linha de Params)
    enviar(&mut h, &f);
    let corpo: serde_json::Value = serde_json::from_str(&texto(&h, f.memResposta.id())).unwrap();
    assert!(
        corpo["linha"].as_str().unwrap().contains("/eco?b=2&a=caf%C3%A9+x&novo=a%20b%26c HTTP"),
        "{corpo}"
    );

    // Sugestões de header: o pedido de sugestão no fim de "cont" não falha
    digitar(&mut h, f.memHeaders.id(), "cont");
    h.ui.fire(f.memHeaders.id(), "on_complete_request", &EventArgs::Value(4i64.into()));
    h.settle();

    // Resumo do workspace e menu do item: abre o workspace, conta, renomeia pelo duplo clique
    let arvore = h.ui.absolute_rect(f.trvColecao.id()).expect("árvore");
    h.click_at(arvore.x + 80.0, arvore.y + 16.0);
    h.settle();
    f.tabWorkspace.set_tab_index(&mut h.ui, 5);
    h.settle();
    assert_eq!(texto(&h, f.lblResumoRequisicoes.id()), "1");
    assert_eq!(texto(&h, f.lblResumoHistorico.id()), "1");
    foto(&mut h, "http-resumo.png");
    h.ui.fire(f.trvColecao.id(), "on_dbl_click", &EventArgs::Text(String::new()));
    h.settle();
    assert!(booleano(&h, f.pnlRenomear.id(), "visible"));
    h.ui.set_prop(f.edtRenomear.id(), "text", "Meu workspace").unwrap();
    h.ui.set_focus(f.edtRenomear.id());
    h.press(Key::Enter);
    h.settle();
    assert!(!booleano(&h, f.pnlRenomear.id(), "visible"));
    let arquivo = aura_fetch::modulos::http::armazenamento::arquivo_padrao().unwrap();
    let banco = aura_fetch::modulos::http::armazenamento::carregar(&arquivo).unwrap();
    assert_eq!(banco.collection[0].name, "Meu workspace");
    // Esc cancela
    h.ui.fire(f.trvColecao.id(), "on_dbl_click", &EventArgs::Text(String::new()));
    h.settle();
    h.ui.set_prop(f.edtRenomear.id(), "text", "Não vale").unwrap();
    h.ui.set_focus(f.edtRenomear.id());
    h.press(Key::Escape);
    h.settle();
    assert!(texto(&h, f.edtNome.id()) != "Não vale");

    // Menu: duplicar uma requisição, subir a cópia, copiar como cURL
    h.click_at(arvore.x + 120.0, arvore.y + 46.0);
    h.settle();
    assert!(h.ui.click(f.btnMenuItem.id()));
    h.settle();
    h.ui.fire(f.mniDuplicar.id(), "on_click", &EventArgs::None);
    h.settle();
    h.ui.fire(f.mniMoverCima.id(), "on_click", &EventArgs::None);
    h.settle();
    let banco = aura_fetch::modulos::http::armazenamento::carregar(&arquivo).unwrap();
    let filhos = banco.collection[0].children.as_ref().unwrap();
    assert_eq!(filhos.len(), 2);
    assert!(filhos[0].name.ends_with("(cópia)") || filhos[0].name.ends_with("(Cópia)"), "{:?}", filhos[0].name);
    h.ui.fire(f.mniMoverCima.id(), "on_click", &EventArgs::None);
    h.settle();
    assert!(texto(&h, f.lblColecaoAviso.id()).contains("primeiro"));
    h.ui.fire(f.mniCopiarCurl.id(), "on_click", &EventArgs::None);
    h.settle();

    // HTML: código, texto renderizado sem script e "Navegador" ligado
    digitar(&mut h, f.edtUrl.id(), &format!("{base}/html"));
    enviar(&mut h, &f);
    assert!(booleano(&h, f.cmbVisao.id(), "visible"));
    assert!(texto(&h, f.memResposta.id()).contains("<h1>"));
    f.cmbVisao.set_item_index(&mut h.ui, 1);
    h.settle();
    let render = texto(&h, f.memResposta.id());
    assert_eq!(render, "# Olá\n\nTexto aqui (/x)");
    assert!(booleano(&h, f.btnAbrirResposta.id(), "enabled"));
    assert_eq!(texto(&h, f.btnAbrirResposta.id()), "Navegador");
    foto(&mut h, "http-html.png");

    // PDF: resumo com páginas e título, e o Visualizador
    digitar(&mut h, f.edtUrl.id(), &format!("{base}/pdf2"));
    enviar(&mut h, &f);
    assert!(!booleano(&h, f.cmbVisao.id(), "visible"));
    let corpo = texto(&h, f.memResposta.id());
    assert!(corpo.starts_with("(PDF 1.7 · 1 página · título \"Fatura ficticia\""), "{corpo}");
    assert_eq!(texto(&h, f.btnAbrirResposta.id()), "Visualizador");
    std::fs::remove_dir_all(arquivo.parent().unwrap()).ok();
}
// #endregion

