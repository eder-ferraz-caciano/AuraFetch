//! Importar Insomnia v4 e OpenAPI 3 / Swagger 2 (JSON e YAML), com dados fictícios.

use aura_fetch::modulos::http::intercambio;
use aura_fetch::modulos::http::modelo::No;

// #region Auxiliares
// As requisições de uma árvore, em ordem
fn requisicoes(nos: &[No]) -> Vec<&No> {
    let mut saida = Vec::new();
    for n in nos {
        if n.tipo == "request" {
            saida.push(n);
        }
        if let Some(f) = n.children.as_ref() {
            saida.extend(requisicoes(f));
        }
    }
    saida
}
// #endregion

// #region Testes
#[test]
fn insomnia_v4() {
    let texto = r#"{"_type":"export","__export_format":4,"resources":[
      {"_id":"wrk_1","_type":"workspace","name":"Loja"},
      {"_id":"env_1","_type":"environment","parentId":"wrk_1","name":"Base","data":{"base_url":"http://127.0.0.1:3000","conta":{"id":7}}},
      {"_id":"env_2","_type":"environment","parentId":"env_1","name":"Dev","data":{"token":"abc"}},
      {"_id":"fld_1","_type":"request_group","parentId":"wrk_1","name":"Produtos"},
      {"_id":"req_1","_type":"request","parentId":"fld_1","name":"Enviar foto","method":"post",
       "url":"{{ _.base_url }}/fotos","headers":[{"name":"X-Teste","value":"1","disabled":true}],
       "authentication":{"type":"bearer","token":"{{ _.token }}"},
       "body":{"mimeType":"multipart/form-data","params":[{"name":"legenda","value":"oi"},{"name":"foto","type":"file","fileName":"/tmp/foto.png"}]}},
      {"_id":"req_2","_type":"request","parentId":"wrk_1","name":"Listar","method":"GET","url":"{{_.base_url}}/produtos",
       "parameters":[{"name":"pagina","value":"2"}],"body":{}},
      {"_id":"ws_1","_type":"websocket_request","parentId":"wrk_1","name":"Chat"}
    ]}"#;
    let i = intercambio::importar(texto).unwrap();
    assert_eq!(i.origem, "Insomnia");
    let w = &i.workspaces[0];
    assert_eq!(w.name, "Loja");
    let amb = &w.workspace_config.as_ref().unwrap().environments;
    assert_eq!(amb.len(), 1);
    assert_eq!(amb[0].name, "Dev");
    let chave = |k: &str| {
        amb[0]
            .variables
            .iter()
            .find(|v| v.key == k)
            .map(|v| v.value.clone())
    };
    assert_eq!(chave("base_url").as_deref(), Some("http://127.0.0.1:3000"));
    assert_eq!(chave("conta.id").as_deref(), Some("7"));
    assert_eq!(chave("token").as_deref(), Some("abc"));
    let reqs = requisicoes(w.children.as_ref().unwrap());
    assert_eq!(reqs.len(), 2);
    let foto = reqs[0].request.as_ref().unwrap();
    assert_eq!(
        (foto.method.as_str(), foto.url.as_str()),
        ("POST", "{{base_url}}/fotos")
    );
    assert_eq!(foto.auth.tipo, "bearer");
    assert_eq!(foto.auth.token.as_deref(), Some("{{token}}"));
    assert_eq!(foto.body_type, "form-data");
    assert_eq!(foto.form_data[1].tipo, "file");
    assert_eq!(
        foto.form_data[1].file_info.as_ref().unwrap().name,
        "foto.png"
    );
    assert!(!foto.headers[0].enabled);
    let listar = reqs[1].request.as_ref().unwrap();
    assert_eq!(listar.query_params[0].key, "pagina");
    assert!(
        i.avisos.iter().any(|a| a.contains("WebSocket")),
        "{:?}",
        i.avisos
    );
}

#[test]
fn openapi_3_yaml() {
    let texto = r#"
openapi: 3.0.3
info: {title: Petshop, version: "1"}
servers:
  - url: http://127.0.0.1:{porta}/v1
    variables: {porta: {default: "8080"}}
paths:
  /pets/{petId}:
    parameters:
      - {name: petId, in: path, required: true, schema: {type: integer, example: 5}}
    get:
      tags: [pets]
      summary: Ver pet
      parameters:
        - {name: detalhes, in: query, schema: {type: boolean}}
  /pets:
    post:
      tags: [pets]
      operationId: criarPet
      requestBody:
        content:
          application/json:
            schema: {$ref: '#/components/schemas/Pet'}
  /pets/{petId}/foto:
    put:
      requestBody:
        content:
          multipart/form-data:
            schema:
              type: object
              properties:
                legenda: {type: string}
                arquivo: {type: string, format: binary}
components:
  schemas:
    Pet:
      type: object
      properties:
        nome: {type: string, example: Rex}
        idade: {type: integer}
"#;
    let i = intercambio::importar(texto).unwrap();
    assert_eq!(i.origem, "OpenAPI");
    let w = &i.workspaces[0];
    let amb = &w.workspace_config.as_ref().unwrap().environments[0];
    assert_eq!(amb.variables[0].value, "http://127.0.0.1:8080/v1");
    let filhos = w.children.as_ref().unwrap();
    assert_eq!(filhos[0].name, "pets");
    let reqs = requisicoes(filhos);
    assert_eq!(reqs.len(), 3);
    let ver = reqs[0].request.as_ref().unwrap();
    assert_eq!(ver.url, "{{base_url}}/pets/{petId}");
    assert_eq!(
        (ver.params[0].key.as_str(), ver.params[0].value.as_str()),
        ("petId", "5")
    );
    assert!(!ver.query_params[0].enabled);
    let criar = reqs[1].request.as_ref().unwrap();
    assert_eq!(criar.name, "criarPet");
    let corpo: serde_json::Value = serde_json::from_str(&criar.body).unwrap();
    assert_eq!(corpo["nome"], "Rex");
    let foto = reqs[2].request.as_ref().unwrap();
    assert_eq!(foto.body_type, "form-data");
    assert_eq!(
        foto.form_data
            .iter()
            .find(|f| f.key == "arquivo")
            .unwrap()
            .tipo,
        "file"
    );
}

#[test]
fn swagger_2_json() {
    let texto = r#"{"swagger":"2.0","info":{"title":"Velha"},"host":"127.0.0.1:9000","basePath":"/api","schemes":["http"],
      "paths":{"/upload":{"post":{"consumes":["multipart/form-data"],"parameters":[{"name":"arq","in":"formData","type":"file"}]}}}}"#;
    let i = intercambio::importar(texto).unwrap();
    assert_eq!(i.origem, "Swagger 2");
    let w = &i.workspaces[0];
    assert_eq!(
        w.workspace_config.as_ref().unwrap().environments[0].variables[0].value,
        "http://127.0.0.1:9000/api"
    );
    let r = requisicoes(w.children.as_ref().unwrap())[0]
        .request
        .as_ref()
        .unwrap();
    assert_eq!(
        (r.method.as_str(), r.body_type.as_str()),
        ("POST", "form-data")
    );
    assert_eq!(r.form_data[0].tipo, "file");
}
// #endregion
