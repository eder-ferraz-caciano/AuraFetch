//! Import do Postman v2.1 com os casos difíceis: auth herdada da coleção e da pasta, variáveis
//! de coleção, pastas aninhadas, form-data com `src` de vários arquivos (Unix e Windows) e
//! corpo binário; depois monta a requisição com as variáveis e confere o resultado.

use aura_fetch::modulos::http::intercambio;
use aura_fetch::modulos::http::modelo::{Banco, No};
use aura_fetch::modulos::http::montagem;

// #region Auxiliares
// Acha um nó pelo nome
fn achar<'a>(nos: &'a [No], nome: &str) -> Option<&'a No> {
    for n in nos {
        if n.name == nome {
            return Some(n);
        }
        if let Some(x) = n.children.as_deref().and_then(|f| achar(f, nome)) {
            return Some(x);
        }
    }
    None
}
// #endregion

// #region Teste
#[test]
fn postman_casos_dificeis() {
    let texto = r#"{
      "info": {"name": "Loja", "schema": "https://schema.getpostman.com/json/collection/v2.1.0/collection.json"},
      "auth": {"type": "bearer", "bearer": [{"key": "token", "value": "{{token}}", "type": "string"}]},
      "variable": [{"key": "base", "value": "http://127.0.0.1:3000"}, {"key": "token", "value": "abc"}],
      "item": [
        {"name": "Admin", "auth": {"type": "basic", "basic": [{"key": "username", "value": "admin"}, {"key": "password", "value": "x"}]},
         "item": [
           {"name": "Produtos", "item": [
             {"name": "Fotos", "request": {"method": "POST", "url": {"raw": "{{base}}/fotos"},
               "body": {"mode": "formdata", "formdata": [
                 {"key": "legenda", "value": "oi", "type": "text"},
                 {"key": "fotos", "type": "file", "src": ["/home/x/a.png", "C:\\Users\\x\\b.jpg"]},
                 {"key": "vazio", "type": "file", "src": []}
               ]}}},
             {"name": "Upload cru", "request": {"method": "PUT", "url": "{{base}}/cru",
               "body": {"mode": "file", "file": {"src": "/tmp/dados.bin"}}}}
           ]}
         ]},
        {"name": "Publico", "request": {"method": "GET", "auth": {"type": "noauth"}, "url": "{{base}}/ping"}},
        {"name": "Herdado", "request": {"method": "GET", "url": "{{base}}/eu"}}
      ]
    }"#;
    let i = intercambio::importar(texto).unwrap();
    assert_eq!(i.origem, "Postman");
    let w = &i.workspaces[0];
    let filhos = w.children.as_deref().unwrap();
    // Pastas aninhadas
    let fotos = achar(filhos, "Fotos").unwrap();
    let r = fotos.request.as_ref().unwrap();
    assert_eq!(r.body_type, "form-data");
    let arquivos: Vec<_> = r.form_data.iter().filter(|f| f.key == "fotos").collect();
    assert_eq!(arquivos.len(), 2);
    assert_eq!(arquivos[0].file_info.as_ref().unwrap().name, "a.png");
    assert_eq!(arquivos[1].file_info.as_ref().unwrap().name, "b.jpg");
    let vazio = r.form_data.iter().find(|f| f.key == "vazio").unwrap();
    assert_eq!(vazio.file_info.as_ref().unwrap().path, "");
    let cru = achar(filhos, "Upload cru")
        .unwrap()
        .request
        .as_ref()
        .unwrap();
    assert_eq!(cru.body_type, "binary");
    assert_eq!(cru.binary_file.as_ref().unwrap().name, "dados.bin");

    // Auth: a pasta Admin (Basic) vale para dentro; Herdado pega o Bearer da coleção
    let banco = Banco {
        collection: i.workspaces.clone(),
        ..Banco::default()
    };
    let herdado = achar(&banco.collection, "Herdado").unwrap();
    let p = montagem::montar(&banco, &herdado.id, herdado.request.as_ref().unwrap()).unwrap();
    assert_eq!(p.url, "http://127.0.0.1:3000/eu");
    assert!(
        p.headers
            .iter()
            .any(|(k, v)| k == "Authorization" && v == "Bearer abc"),
        "{:?}",
        p.headers
    );
    let publico = achar(&banco.collection, "Publico").unwrap();
    let p = montagem::montar(&banco, &publico.id, publico.request.as_ref().unwrap()).unwrap();
    assert!(!p.headers.iter().any(|(k, _)| k == "Authorization"));
    let lista = achar(&banco.collection, "Upload cru").unwrap();
    let auth = montagem::auth_efetiva(&banco, &lista.id);
    assert_eq!(auth.tipo, "basic");
}
// #endregion
