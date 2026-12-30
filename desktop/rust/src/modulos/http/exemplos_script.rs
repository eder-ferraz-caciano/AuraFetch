//! Exemplos prontos de script, inseridos com um clique na aba Scripts.

use super::script_fila::Fase;

/// Um exemplo: o nome no combo, em que fase roda e o código.
pub struct Exemplo {
    pub nome: &'static str,
    pub fase: Fase,
    pub codigo: &'static str,
}

/// Os exemplos, na ordem do combo.
pub const EXEMPLOS: &[Exemplo] = &[
    Exemplo {
        nome: "Login antes do envio, com cache do token (antes)",
        fase: Fase::Antes,
        codigo: r#"// Na pasta das requisições autenticadas: faz login só quando o token falta ou venceu.
// Ajuste a URL do login e os campos do corpo à sua API.
// Usa {{base_url}}, {{usuario}} e {{senha}} do ambiente; guarda {{token}} e {{token_expira}}.
// O login passa pelo envio do app (prazo, proxy, TLS, cookies) e aparece no console e no histórico.
const expira = Number(pm.environment.get('token_expira') || 0);
if (!pm.environment.get('token') || Date.now() > expira) {
  const r = await pm.sendRequest({
    url: '{{base_url}}/login',
    method: 'POST',
    header: { 'Content-Type': 'application/json' },
    body: { mode: 'raw', raw: JSON.stringify({ usuario: pm.environment.get('usuario'), senha: pm.environment.get('senha') }) },
  });
  if (r.code >= 300) throw new Error('o login respondeu ' + r.code);
  const d = r.json();
  const token = d.access_token || d.token;
  if (!token) throw new Error('o login não devolveu access_token nem token: ajuste a URL e o corpo');
  pm.environment.set('token', token);
  const segundos = Number(d.expires_in || 3600);
  pm.environment.set('token_expira', String(Date.now() + (segundos - 30) * 1000));
  console.log('login feito; token vale por ' + segundos + ' s');
}
"#,
    },
    Exemplo {
        nome: "Login: guardar o token (depois)",
        fase: Fase::Depois,
        codigo: r#"// Na requisição de login: guarda o token da resposta no ambiente.
// Nas outras, use Auth "Bearer" com {{token}} (ou Herdar da pasta).
pm.test('login ok', () => pm.response.to.have.status(200));
const dados = pm.response.json();
const token = dados.access_token || dados.token;
if (!token) throw new Error('a resposta não trouxe access_token nem token');
pm.environment.set('token', token);
"#,
    },
    Exemplo {
        nome: "Renovar token: guardar a validade (depois)",
        fase: Fase::Depois,
        codigo: r#"// Na requisição de refresh (ou de login): guarda o token novo e até quando vale.
const d = pm.response.json();
pm.environment.set('token', d.access_token);
if (d.refresh_token) pm.environment.set('refresh_token', d.refresh_token);
const segundos = Number(d.expires_in || 3600);
pm.environment.set('token_expira', String(Date.now() + (segundos - 30) * 1000));
"#,
    },
    Exemplo {
        nome: "Renovar token: avisar se venceu (antes)",
        fase: Fase::Antes,
        codigo: r#"// Na pasta das requisições autenticadas: não envia com o token vencido.
// (Os scripts não acessam a rede: rode a requisição de refresh quando aparecer o erro.)
const expira = Number(pm.environment.get('token_expira') || 0);
if (expira && Date.now() > expira) {
  throw new Error('o token venceu: envie a requisição "Renovar token" e tente de novo');
}
"#,
    },
    Exemplo {
        nome: "Assinatura HMAC-SHA256 (antes)",
        fase: Fase::Antes,
        codigo: r#"// Assina método + caminho + hora + corpo com o {{segredo_api}} do ambiente.
// O cálculo usa a variável dinâmica {{$hmacSha256 chave|texto}} do AuraFetch.
const hora = String(Math.floor(Date.now() / 1000));
const caminho = pm.request.url.replace(/^[a-z]+:\/\/[^/]+/i, '').replace(/^\{\{[^}]+\}\}/, '');
pm.variables.set('assinar', [pm.request.method, caminho, hora, pm.request.body.raw].join('\n'));
pm.request.headers.upsert({ key: 'X-Timestamp', value: hora });
pm.request.headers.upsert({ key: 'X-Signature', value: '{{$hmacSha256 {{segredo_api}}|{{assinar}}}}' });
"#,
    },
    Exemplo {
        nome: "Paginação: próxima página (depois)",
        fase: Fase::Depois,
        codigo: r#"// Use ?page={{pagina}} na URL e crie a variável pagina = 1 na pasta.
// Guarda a próxima página (ou volta à 1 no fim).
const d = pm.response.json();
const itens = d.items || d.data || d.results || [];
pm.test('veio uma lista', () => pm.expect(itens).to.be.an('array'));
const atual = Number(pm.variables.get('pagina') || 1);
// next_page: null (ou has_more: false) diz que acabou; sem os dois, segue enquanto vier item
const proxima = 'next_page' in d ? d.next_page
  : 'has_more' in d ? (d.has_more ? atual + 1 : null)
  : (itens.length > 0 ? atual + 1 : null);
pm.variables.set('pagina', String(proxima || 1));
console.log(proxima ? 'próxima página: ' + proxima : 'última página: voltou para a 1');
"#,
    },
    Exemplo {
        nome: "Extrair o id para a próxima requisição (depois)",
        fase: Fase::Depois,
        codigo: r#"// Depois de criar (POST): guarda o id para usar em /recurso/{{id}}.
pm.test('criado', () => pm.expect(pm.response.code).to.be.below(300));
const d = pm.response.json();
const id = d.id || (d.data && d.data.id);
if (id === undefined) throw new Error('a resposta não trouxe id');
pm.environment.set('id', String(id));
"#,
    },
    Exemplo {
        nome: "Header com a hora do envio (antes)",
        fase: Fase::Antes,
        codigo: r#"// Um header calculado antes de cada envio.
pm.request.headers.upsert({ key: 'X-Request-Time', value: new Date().toISOString() });
"#,
    },
];

// Os itens do combo: o rótulo e os nomes
pub fn itens_combo() -> Vec<String> {
    let mut itens = vec!["Inserir exemplo…".to_string()];
    itens.extend(EXEMPLOS.iter().map(|e| e.nome.to_string()));
    itens
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::http::script::{self, Entrada, PedidoJs, RespostaJs};

    // Todo exemplo roda sem erro de sintaxe com uma requisição e uma resposta típicas
    #[test]
    fn exemplos_rodam() {
        for e in EXEMPLOS {
            let transporte: script::Transporte = Box::new(|_| {
                Ok(RespostaJs { code: 200, status: "OK".into(), body: r#"{"access_token":"a","expires_in":60}"#.into(), ..Default::default() })
            });
            let s = script::executar_com(&Entrada {
                codigo: e.codigo.into(),
                tem_pasta: true,
                ambiente: Some(crate::modulos::http::modelo::Ambiente {
                    name: "DEV".into(),
                    variables: vec![crate::modulos::http::modelo::Variavel { key: "base_url".into(), value: "http://127.0.0.1:1".into(), ..Default::default() }],
                    ..Default::default()
                }),
                pedido: Some(PedidoJs { method: "POST".into(), url: "{{base}}/x".into(), ..Default::default() }),
                resposta: (e.fase == Fase::Depois).then(|| RespostaJs {
                    code: 200,
                    status: "OK".into(),
                    body: r#"{"access_token":"a","token":"a","expires_in":60,"id":7,"items":[1]}"#.into(),
                    ..Default::default()
                }),
                ..Default::default()
            }, transporte);
            assert_eq!(s.erro, None, "{}: {:?}", e.nome, s.logs);
            assert!(s.testes.iter().all(|t| t.ok), "{}: {:?}", e.nome, s.testes);
        }
    }
}
