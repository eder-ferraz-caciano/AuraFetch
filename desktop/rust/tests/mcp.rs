//! Servidor MCP: desligado recusa, ligado lê sem segredos, a proposta vai para a fila (nunca em
//! produção), o registro de auditoria oculta segredos, e a tela só envia depois de confirmar.
//! Tudo com dados fictícios e servidor em 127.0.0.1.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use aura_fetch::generated::*;
use aura_fetch::modulos::mcp::{arquivos, ferramentas};
use aylis::prelude::handles::Handle;
use aylis::prelude::{Key, KeyEvent, Modifiers, PropValue};
use serde_json::{Value, json};

// Os testes daqui dividem a pasta de dados: um de cada vez
static VEZ: Mutex<()> = Mutex::new(());

// #region Auxiliares
// A coleção fictícia: um workspace de dev (com bearer e segredos) e um de produção
fn colecao(porta: u16) -> Value {
    json!({
        "collection": [
            {
                "id": "w-dev", "name": "Dev", "type": "workspace",
                "workspaceConfig": {
                    "environments": [{ "id": "a-dev", "name": "local", "variables": [
                        { "id": "v1", "key": "base", "value": format!("http://127.0.0.1:{porta}") },
                        { "id": "v2", "key": "chave", "value": "s3gr3d0-ficticio", "secret": true }
                    ]}],
                    "activeEnvironmentId": "a-dev",
                    "history": [{ "id": "h1", "requestId": "r-get", "requestName": "Listar", "method": "GET",
                                  "url": "http://127.0.0.1/x?token=abcdef123", "timestamp": "2026-12-30", "status": 200 }]
                },
                "children": [{
                    "id": "r-get", "name": "Listar", "type": "request",
                    "request": {
                        "id": "r-get", "name": "Listar", "method": "GET",
                        "url": "{{base}}/itens?api_key=AAA-ficticia",
                        "auth": { "type": "bearer", "token": "tok-ficticio-1234567890" },
                        "headers": [{ "id": "c1", "key": "X-Api-Key", "value": "hdr-ficticio-999", "enabled": true },
                                    { "id": "c2", "key": "Content-Type", "value": "application/json", "enabled": true },
                                    { "id": "c3", "key": "X-Livre", "value": "livre-ficticio", "enabled": true }],
                        "queryParams": [], "bodyType": "json", "body": "{\"usuario\":\"ana-ficticia\",\"accept\":\"json\"}"
                    }
                }]
            },
            {
                "id": "w-prod", "name": "Loja", "type": "workspace",
                "workspaceConfig": {
                    "environments": [{ "id": "a-prod", "name": "Produção", "production": true, "variables": [] }],
                    "activeEnvironmentId": "a-prod", "history": []
                },
                "children": [{
                    "id": "r-del", "name": "Apagar", "type": "request",
                    "request": { "id": "r-del", "name": "Apagar", "method": "DELETE",
                                 "url": "http://127.0.0.1:9/x", "auth": { "type": "none" },
                                 "headers": [], "queryParams": [], "bodyType": "none", "body": "" }
                }]
            }
        ],
        "globals": [{ "id": "g1", "key": "senha_global", "value": "glob-ficticia", "secret": true }]
    })
}

// Prepara a pasta (vazia, com a coleção) e o interruptor
fn preparar(porta: u16, ligado: bool) {
    let pasta = aura_fetch::modulos::http::armazenamento::pasta_dados().unwrap();
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta).unwrap();
    let arquivo = aura_fetch::modulos::http::armazenamento::arquivo_padrao().unwrap();
    std::fs::write(arquivo, colecao(porta).to_string()).unwrap();
    arquivos::definir_ligado(ligado).unwrap();
}

// A pasta de testes deste processo (o app de teste a fixa)
fn iniciar() -> aylis::Application {
    aura_fetch::app_de_teste().expect("app")
}

// O registro inteiro, em texto
fn registro() -> String {
    std::fs::read_to_string(arquivos::arquivo_auditoria().unwrap()).unwrap_or_default()
}

// Servidor de um pedido: devolve 200 e conta a linha recebida
fn servidor() -> (u16, std::sync::mpsc::Receiver<String>) {
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        while let Ok((mut c, _)) = ouvinte.accept() {
            c.set_read_timeout(Some(Duration::from_millis(300))).unwrap();
            let mut buf = [0u8; 4096];
            let n = c.read(&mut buf).unwrap_or(0);
            let linha = String::from_utf8_lossy(&buf[..n]).lines().next().unwrap_or("").to_string();
            let _ = tx.send(linha);
            let _ = write!(c, "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok");
        }
    });
    (porta, rx)
}

// O texto de uma propriedade
fn texto(h: &aylis::headless::Headless, id: aylis::prelude::ComponentId) -> String {
    match h.ui.get_prop(id, "text") {
        Ok(PropValue::String(t)) => t,
        outro => panic!("text: {outro:?}"),
    }
}
// #endregion

// #region Ferramentas
// Desligado: tudo recusado e anotado
#[test]
fn desligado_recusa() {
    let _vez = VEZ.lock().unwrap_or_else(|e| e.into_inner());
    let _app = iniciar();
    preparar(9, false);
    let r = ferramentas::chamar("listar_workspaces", &json!({}));
    assert!(r.unwrap_err().contains("desligado"));
    assert!(registro().contains("recusada: MCP desligado"));
    assert!(arquivos::listar().is_empty());
    // Chave repetida, lista ou campo a mais: desligado
    let mcp = aura_fetch::modulos::http::armazenamento::pasta_dados().unwrap().join("mcp.json");
    for t in [r#"{"ligado":false,"ligado":true}"#, "[true]", r#"{"ligado":true,"x":1}"#, r#"{"ligado":"true"}"#] {
        std::fs::write(&mcp, t).unwrap();
        assert!(!arquivos::ligado(), "{t}");
    }
    std::fs::write(&mcp, "{ \"ligado\": true }\n").unwrap();
    assert!(arquivos::ligado());
}

// Ligado: lê sem nenhum segredo, e argumentos estranhos são recusados
#[test]
fn ligado_le_sem_segredos() {
    let _vez = VEZ.lock().unwrap_or_else(|e| e.into_inner());
    let _app = iniciar();
    preparar(9, true);
    let tudo = [
        ferramentas::chamar("listar_workspaces", &json!({})).unwrap(),
        ferramentas::chamar("arvore", &json!({"workspace_id": "w-dev"})).unwrap(),
        ferramentas::chamar("requisicao", &json!({"requisicao_id": "r-get"})).unwrap(),
        ferramentas::chamar("ambientes", &json!({"workspace_id": "w-dev"})).unwrap(),
        ferramentas::chamar("historico", &json!({"workspace_id": "w-dev", "limite": 5})).unwrap(),
    ]
    .iter()
    .map(Value::to_string)
    .collect::<String>();
    for segredo in ["s3gr3d0-ficticio", "tok-ficticio", "AAA-ficticia", "hdr-ficticio-999", "glob-ficticia", "abcdef123"] {
        assert!(!tudo.contains(segredo), "vazou {segredo}: {tudo}");
    }
    assert!(tudo.contains("texto_nao_confiavel") && tudo.contains("[oculto]") && tudo.contains("Listar"));
    // Negar por padrão: variável sem valor nenhum, mesmo a que não é secreta
    let amb = ferramentas::chamar("ambientes", &json!({"workspace_id": "w-dev"})).unwrap();
    assert!(amb["resultado"]["ambientes"][0]["variaveis"][0].get("valor").is_none());
    let req = ferramentas::chamar("requisicao", &json!({"requisicao_id": "r-get"})).unwrap().to_string();
    assert!(req.contains("application/json") && !req.contains("livre-ficticio") && !req.contains("ana-ficticia"), "{req}");
    assert!(!amb.to_string().contains("127.0.0.1:9"));
    let r = ferramentas::chamar("requisicao", &json!({"requisicao_id": "r-get"})).unwrap();
    assert_eq!(r["resultado"]["auth"], "bearer");
    assert!(ferramentas::chamar("arvore", &json!({"workspace_id": "w-dev", "extra": 1})).unwrap_err().contains("desconhecido"));
    assert!(ferramentas::chamar("arvore", &json!({})).unwrap_err().contains("Falta"));
    assert!(ferramentas::chamar("historico", &json!({"workspace_id": 3})).unwrap_err().contains("tipo"));
    assert!(ferramentas::chamar("apagar_tudo", &json!({})).is_err());
}

// A proposta vai para a fila (0600, uma só se repetida); em produção, recusada
#[test]
fn proposta_e_producao() {
    let _vez = VEZ.lock().unwrap_or_else(|e| e.into_inner());
    let _app = iniciar();
    preparar(9, true);
    let erro = ferramentas::chamar("propor_envio", &json!({"requisicao_id": "r-del", "motivo": "limpar"})).unwrap_err();
    assert!(erro.contains("produção"), "{erro}");
    for _ in 0..3 {
        ferramentas::chamar("propor_envio", &json!({"requisicao_id": "r-get", "motivo": "ver token=xyz987 da lista"})).unwrap();
    }
    let fila = arquivos::listar();
    assert_eq!(fila.len(), 1);
    let p = fila[0].proposta.clone().unwrap();
    assert_eq!(p.requisicao_id, "r-get");
    assert!(!p.motivo.contains("xyz987"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let f = arquivos::pasta_propostas().unwrap().join(format!("{}.json", fila[0].id));
        assert_eq!(std::fs::metadata(f).unwrap().permissions().mode() & 0o777, 0o600);
        let reg = arquivos::arquivo_auditoria().unwrap();
        assert_eq!(std::fs::metadata(reg).unwrap().permissions().mode() & 0o777, 0o600);
    }
    // O registro não guarda o segredo do motivo
    assert!(!registro().contains("xyz987"));
    // Em paralelo, a mesma proposta: todas ok, um arquivo só
    let fios: Vec<_> = (0..8)
        .map(|_| std::thread::spawn(|| ferramentas::chamar("propor_envio", &json!({"requisicao_id": "r-get", "motivo": "em paralelo"}))))
        .collect();
    for f in fios {
        assert!(f.join().unwrap().is_ok());
    }
    assert_eq!(arquivos::listar().len(), 1);
    // Homóglifo no nome do ambiente: ainda é produção
    let mut c = colecao(9);
    c["collection"][1]["workspaceConfig"]["environments"][0]["name"] = json!("prоd");
    c["collection"][1]["workspaceConfig"]["environments"][0].as_object_mut().unwrap().remove("production");
    std::fs::write(aura_fetch::modulos::http::armazenamento::arquivo_padrao().unwrap(), c.to_string()).unwrap();
    assert!(ferramentas::chamar("propor_envio", &json!({"requisicao_id": "r-del", "motivo": "x"})).unwrap_err().contains("produção"));
    // Um arquivo trocado por fora aparece como inválido
    let f = arquivos::pasta_propostas().unwrap().join(format!("{}.json", fila[0].id));
    std::fs::write(&f, r#"{"requisicao_id":"r-del","motivo":"x"}"#).unwrap();
    assert!(arquivos::listar()[0].defeito.is_some());
}
// #endregion

// #region Tela
// Abre o HTTP e espera o timer do MCP mostrar a proposta
fn abrir_http(h: &mut aylis::headless::Headless) {
    h.resize(1280.0, 800.0);
    h.settle();
    h.press_with(KeyEvent { key: Key::Char('9'), modifiers: Modifiers { ctrl: true, ..Default::default() }, ..Default::default() });
    h.settle();
    h.advance(0.3);
}

// Espera uma condição, avançando o relógio dos timers
fn esperar(h: &mut aylis::headless::Headless, mut ok: impl FnMut(&mut aylis::headless::Headless) -> bool) -> bool {
    let fim = Instant::now() + Duration::from_secs(20);
    while Instant::now() < fim {
        h.advance(0.5);
        h.settle();
        if ok(h) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

// Recusar não envia nada; aceitar envia pela tela e anota
#[test]
fn tela_confirma_a_proposta() {
    let _vez = VEZ.lock().unwrap_or_else(|e| e.into_inner());
    let (porta, recebidos) = servidor();
    let app = iniciar();
    preparar(porta, true);
    let mut h = app.headless();
    abrir_http(&mut h);
    let f = FrmHttp::components(&h.ui).expect("http");
    // 1) Recusar
    ferramentas::chamar("propor_envio", &json!({"requisicao_id": "r-get", "motivo": "conferir a lista"})).unwrap();
    assert!(esperar(&mut h, |h| texto(h, f.lblConfirma.id()).contains("O assistente propõe")), "a proposta não apareceu");
    let pergunta = texto(&h, f.lblConfirma.id());
    assert!(pergunta.contains("conferir a lista") && !pergunta.contains("AAA-ficticia"), "{pergunta}");
    assert!(h.ui.click(f.btnConfirmaNao.id()));
    h.settle();
    assert!(arquivos::listar().is_empty());
    assert!(recebidos.recv_timeout(Duration::from_millis(800)).is_err(), "enviou sem confirmar");
    assert!(registro().contains("recusada"));
    // 2) Aceitar
    ferramentas::chamar("propor_envio", &json!({"requisicao_id": "r-get", "motivo": "agora sim"})).unwrap();
    assert!(esperar(&mut h, |h| texto(h, f.lblConfirma.id()).contains("agora sim")));
    assert!(h.ui.click(f.btnConfirmaSim.id()));
    h.settle();
    let linha = recebidos.recv_timeout(Duration::from_secs(15)).expect("não enviou");
    assert!(linha.starts_with("GET /itens?api_key="), "{linha}");
    assert!(registro().contains("aceita: enviada pela tela"));
    // 3) Proposta em produção escrita à mão na fila: a tela descarta sem enviar
    let pasta = arquivos::pasta_propostas().unwrap();
    std::fs::write(pasta.join(format!("{}.json", arquivos::id_de("r-del"))), r#"{"requisicao_id":"r-del","motivo":"x"}"#).unwrap();
    assert!(esperar(&mut h, |_| arquivos::listar().is_empty()));
    assert!(registro().contains("descartada: a requisição está em produção"));
    // 4) Desligar pela tela: o arquivo segue
    h.ui.set_prop(f.chkMcp.id(), "checked", false).unwrap();
    h.settle();
    assert!(!arquivos::ligado());
    let _ = std::fs::remove_dir_all(aura_fetch::modulos::http::armazenamento::pasta_dados().unwrap());
}
// #endregion
