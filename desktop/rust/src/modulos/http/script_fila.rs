//! A fila de scripts de um envio: os das pastas (da raiz para dentro) e o da requisição, em
//! ordem, cada um vendo as variáveis que o anterior gravou; no fim, as mudanças voltam à coleção.

use super::envio::{self, Resposta};
use super::modelo::{self, Ambiente, Banco, Par, Requisicao, Variavel};
use super::script::{self, Entrada, HeaderJs, Mudanca, PedidoJs, RespostaJs, Saida};

// #region Tipos
/// Antes do envio ou depois da resposta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fase {
    Antes,
    Depois,
}

/// Um script da fila: de onde vem, o código e a pasta do setVar.
#[derive(Debug, Clone)]
pub struct Item {
    /// "pasta X" ou "requisição".
    pub origem: String,
    pub codigo: String,
    pub pasta_id: Option<String>,
    /// A pasta de fora do caminho (pm.collectionVariables).
    pub colecao_id: Option<String>,
}

/// As variáveis que os scripts leem e mudam ao longo da fila.
#[derive(Debug, Clone, Default)]
pub struct Contexto {
    /// As pastas do caminho (da mais funda para a raiz): id e variáveis.
    pub pastas: Vec<(String, Vec<Variavel>)>,
    pub ambiente: Option<Ambiente>,
    pub globais: Vec<Variavel>,
}

/// Uma chamada do pm.sendRequest (para o console e o histórico).
#[derive(Debug, Clone, PartialEq)]
pub struct Chamada {
    pub metodo: String,
    /// A URL com os segredos mascarados.
    pub url: String,
    /// 0: não houve resposta.
    pub status: i64,
    pub erro: Option<String>,
}

/// O pm.sendRequest no app: as opções e os cookies da requisição, a produção e o que foi feito.
#[derive(Debug, Clone, Default)]
pub struct Ponte {
    pub opcoes: super::modelo::Opcoes,
    pub cookies: Option<super::cookies::Pote>,
    pub segredos: Vec<String>,
    /// O nome do ambiente, quando é produção.
    pub producao: Option<String>,
    /// O usuário já confirmou métodos que mudam dados em produção nesta execução.
    pub permitir_alterar: bool,
    pub chamadas: Vec<Chamada>,
    /// O envio recusado por falta de confirmação em produção.
    pub bloqueado: Option<String>,
    /// Os cookies mudaram com as respostas.
    pub cookies_mudaram: bool,
    /// Pergunta ao usuário no meio do script (a tela responde): o script espera e segue de onde parou.
    pub pergunta: Option<Pergunta>,
}

/// Pergunta "pode mudar dados em produção?" com a descrição do envio; true = permitiu.
#[derive(Clone)]
pub struct Pergunta(pub std::sync::Arc<dyn Fn(&str) -> bool + Send + Sync>);

impl std::fmt::Debug for Pergunta {
    // Só o nome: a função não se mostra
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Pergunta")
    }
}

impl Ponte {
    // Atende um pm.sendRequest pelo envio do app (mesmo prazo, proxy, TLS e cookies)
    pub fn atender(&mut self, p: script::EnvioJs, prazo: std::time::Duration) -> Result<RespostaJs, String> {
        let url_vista = super::montagem::mascarar(&p.url, &self.segredos);
        // Método inválido (com espaço, quebra de linha...) é recusado antes de qualquer pergunta
        if p.method.is_empty() || !p.method.chars().all(|c| c.is_ascii_alphanumeric() || "-_!#$%&'*+.^`|~".contains(c)) {
            return Err(format!("método inválido: {}", crate::compartilhado::texto::valor(&p.method.escape_debug().to_string())));
        }
        if let Some(amb) = &self.producao
            && super::montagem::metodo_altera(&p.method)
            && !self.permitir_alterar
        {
            let desc = format!("{} {url_vista}", p.method);
            // Com quem perguntar: espera a resposta e segue (sem refazer o que veio antes)
            let permitiu = self.pergunta.as_ref().is_some_and(|q| (q.0)(&desc));
            if permitiu {
                self.permitir_alterar = true;
                return self.atender(p, prazo);
            }
            if self.pergunta.is_some() {
                self.chamadas.push(Chamada { metodo: p.method, url: url_vista, status: 0, erro: Some("cancelado (produção)".into()) });
                return Err(format!("{desc} em PRODUÇÃO ({amb}) foi cancelado"));
            }
            self.bloqueado = Some(desc.clone());
            self.chamadas.push(Chamada { metodo: p.method, url: url_vista, status: 0, erro: Some("aguardando confirmação".into()) });
            return Err(format!("{desc} muda dados em PRODUÇÃO ({amb}) e precisa de confirmação"));
        }
        let pedido = super::montagem::Pedido {
            metodo: p.method.clone(),
            url: p.url,
            headers: p.headers,
            corpo: p.body.into_bytes(),
            sem_valor: Vec::new(),
            opcoes: self.opcoes.clone(),
            cookies: self.cookies.clone(),
        };
        match envio::enviar(&pedido, prazo) {
            Ok(r) => {
                if let Some(pote) = r.cookies.clone() {
                    self.cookies = Some(pote);
                    self.cookies_mudaram = true;
                }
                self.chamadas.push(Chamada { metodo: p.method, url: url_vista, status: i64::from(r.status), erro: None });
                Ok(resposta_de(&r))
            }
            Err(e) => {
                let e = super::montagem::mascarar(&e, &self.segredos);
                self.chamadas.push(Chamada { metodo: p.method, url: url_vista, status: 0, erro: Some(e.clone()) });
                Err(e)
            }
        }
    }
}

/// O que um script da fila fez.
#[derive(Debug, Clone)]
pub struct Feito {
    pub origem: String,
    pub pasta_id: Option<String>,
    pub colecao_id: Option<String>,
    pub saida: Saida,
}
// #endregion

// #region Montar a fila
// Os scripts estão ligados no workspace do nó?
pub fn ligados(banco: &Banco, id: &str) -> bool {
    modelo::caminho(&banco.collection, id)
        .first()
        .and_then(|w| w.workspace_config.as_ref())
        .and_then(|c| c.scripts_enabled)
        .unwrap_or(false)
}

// Os scripts de uma fase, na ordem: pastas da raiz para dentro, depois a requisição
pub fn fila(banco: &Banco, id: &str, fase: Fase) -> Vec<Item> {
    let trilha = modelo::caminho(&banco.collection, id);
    let escolher = |pre: &Option<String>, pos: &Option<String>| {
        let c = match fase {
            Fase::Antes => pre,
            Fase::Depois => pos,
        };
        c.as_deref().filter(|t| !t.trim().is_empty()).map(str::to_string)
    };
    let mut itens = Vec::new();
    let mut pasta_perto = None;
    let colecao = trilha.iter().find(|n| n.tipo == "folder").map(|n| n.id.clone());
    for no in trilha.iter().filter(|n| n.tipo == "folder") {
        pasta_perto = Some(no.id.clone());
        if let Some(c) = no.folder_config.as_ref()
            && let Some(codigo) = escolher(&c.pre_request_script, &c.post_response_script)
        {
            itens.push(Item {
                origem: format!("pasta \"{}\"", no.name),
                codigo,
                pasta_id: Some(no.id.clone()),
                colecao_id: colecao.clone(),
            });
        }
    }
    if let Some(r) = trilha.last().and_then(|n| n.request.as_ref())
        && let Some(codigo) = escolher(&r.pre_request_script, &r.post_response_script)
    {
        itens.push(Item {
            origem: "requisição".into(),
            codigo,
            pasta_id: pasta_perto,
            colecao_id: colecao,
        });
    }
    itens
}

// As variáveis do caminho do nó (o ambiente é o efetivo: requisição, pasta ou workspace)
pub fn contexto(banco: &Banco, id: &str) -> Contexto {
    let trilha = modelo::caminho(&banco.collection, id);
    let pastas = trilha
        .iter()
        .rev()
        .filter(|n| n.tipo == "folder")
        .map(|n| {
            let v = n.folder_config.as_ref().and_then(|c| c.variables.clone()).unwrap_or_default();
            (n.id.clone(), v)
        })
        .collect();
    Contexto {
        pastas,
        ambiente: super::montagem::ambiente_efetivo(banco, id).map(|(a, _)| a),
        globais: banco.globals.clone(),
    }
}
// #endregion

// #region Rodar
// Roda a fila em ordem (bloqueia: chame noutra thread); para no primeiro erro
pub fn rodar(
    mut ctx: Contexto,
    itens: &[Item],
    fase: Fase,
    requisicao: &str,
    mut pedido: Option<PedidoJs>,
    resposta: Option<RespostaJs>,
    ponte: &mut Ponte,
) -> (Vec<Feito>, Option<PedidoJs>) {
    let inicio = std::time::Instant::now();
    let mut feitos = Vec::new();
    let mut mudou_pedido = false;
    for item in itens {
        let nivel = item
            .pasta_id
            .as_ref()
            .and_then(|p| ctx.pastas.iter().position(|(id, _)| id == p));
        let nivel_c = item
            .colecao_id
            .as_ref()
            .and_then(|p| ctx.pastas.iter().position(|(id, _)| id == p))
            .filter(|c| Some(*c) != nivel);
        let entrada = Entrada {
            colecao: nivel_c.map(|i| ctx.pastas[i].1.clone()).unwrap_or_default(),
            tem_colecao: nivel_c.is_some(),
            codigo: item.codigo.clone(),
            pasta: nivel.map(|i| ctx.pastas[i].1.clone()).unwrap_or_default(),
            pastas_acima: nivel
                .map(|i| ctx.pastas[i + 1..].iter().map(|(_, v)| v.clone()).collect())
                .unwrap_or_default(),
            ambiente: ctx.ambiente.clone(),
            globais: ctx.globais.clone(),
            tem_pasta: nivel.is_some(),
            evento: match fase {
                Fase::Antes => "prerequest".into(),
                Fase::Depois => "test".into(),
            },
            requisicao: requisicao.into(),
            pedido: pedido.clone(),
            resposta: resposta.clone(),
        };
        // Cada envio usa o prazo da requisição, sem passar do que resta ao script
        let saida = script::rodar_com(&entrada, &mut |p| {
            let resta = script::PRAZO_SCRIPT.saturating_sub(inicio.elapsed());
            let prazo = ponte
                .opcoes
                .timeout_ms
                .filter(|t| *t > 0)
                .map_or(envio::PRAZO_PADRAO, |t| std::time::Duration::from_millis(t as u64))
                .min(resta);
            if prazo.is_zero() {
                return Err("o script já passou do prazo".into());
            }
            ponte.atender(p, prazo)
        });
        // O próximo script vê o que este gravou
        if let Some(i) = nivel {
            aplicar_lista(&mut ctx.pastas[i].1, &saida.pasta);
        }
        if let Some(i) = nivel_c {
            aplicar_lista(&mut ctx.pastas[i].1, &saida.colecao);
        }
        match ctx.ambiente.as_mut() {
            Some(a) => aplicar_lista(&mut a.variables, &saida.ambiente),
            None => aplicar_lista(&mut ctx.globais, &saida.ambiente),
        }
        aplicar_lista(&mut ctx.globais, &saida.globais);
        if let Some(p) = &saida.pedido {
            pedido = Some(p.clone());
            mudou_pedido = true;
        }
        let parou = saida.erro.is_some();
        feitos.push(Feito {
            origem: item.origem.clone(),
            pasta_id: item.pasta_id.clone(),
            colecao_id: item.colecao_id.clone(),
            saida,
        });
        if parou {
            break;
        }
    }
    (feitos, pedido.filter(|_| mudou_pedido))
}

// Aplica mudanças numa lista de variáveis (None apaga)
pub fn aplicar_lista(lista: &mut Vec<Variavel>, mudancas: &[Mudanca]) {
    for (chave, valor) in mudancas {
        match valor {
            Some(v) => match lista.iter_mut().find(|x| &x.key == chave) {
                Some(x) => x.value = v.clone(),
                None => lista.push(Variavel {
                    id: modelo::novo_id(),
                    key: chave.clone(),
                    value: v.clone(),
                    ..Default::default()
                }),
            },
            None => lista.retain(|x| &x.key != chave),
        }
    }
}

// Grava na coleção o que os scripts mudaram (ambiente, globais e pastas)
pub fn gravar(banco: &mut Banco, id: &str, ambiente_id: Option<&str>, feitos: &[Feito]) {
    let workspace = modelo::caminho(&banco.collection, id).first().map(|w| w.id.clone());
    for f in feitos {
        if !f.saida.ambiente.is_empty() {
            let alvo = workspace
                .as_deref()
                .zip(ambiente_id)
                .and_then(|(w, a)| {
                    modelo::achar_mut(&mut banco.collection, w)
                        .and_then(|w| w.workspace_config.as_mut())
                        .and_then(|c| c.environments.iter_mut().find(|e| e.id == a))
                })
                .map(|e| &mut e.variables);
            match alvo {
                Some(lista) => aplicar_lista(lista, &f.saida.ambiente),
                None => aplicar_lista(&mut banco.globals, &f.saida.ambiente),
            }
        }
        aplicar_lista(&mut banco.globals, &f.saida.globais);
        for (alvo, mudancas) in [(&f.pasta_id, &f.saida.pasta), (&f.colecao_id, &f.saida.colecao)] {
            if !mudancas.is_empty()
                && let Some(c) = alvo
                    .as_deref()
                    .and_then(|p| modelo::achar_mut(&mut banco.collection, p))
                    .and_then(|n| n.folder_config.as_mut())
            {
                aplicar_lista(c.variables.get_or_insert_with(Vec::new), mudancas);
            }
        }
    }
}
// #endregion

// #region Conversões
// A requisição como o script a vê (com os {{}} por trocar)
pub fn pedido_de(r: &Requisicao) -> PedidoJs {
    PedidoJs {
        method: r.method.to_uppercase(),
        url: r.url.clone(),
        headers: r
            .headers
            .iter()
            .filter(|h| !h.key.is_empty())
            .map(|h| HeaderJs {
                key: h.key.clone(),
                value: h.value.clone(),
                disabled: !h.enabled,
            })
            .collect(),
        body: r.body.clone(),
    }
}

// Põe na requisição (cópia do envio) o que o script mudou
pub fn aplicar_pedido(r: &mut Requisicao, p: &PedidoJs) {
    r.method = p.method.to_uppercase();
    r.url = p.url.clone();
    r.headers = p
        .headers
        .iter()
        .map(|h| Par {
            id: modelo::novo_id(),
            key: h.key.clone(),
            value: h.value.clone(),
            enabled: !h.disabled,
        })
        .collect();
    if r.body != p.body {
        r.body = p.body.clone();
        if matches!(r.body_type.as_str(), "none" | "") && !r.body.is_empty() {
            r.body_type = "json".into();
        }
    }
}

// A resposta para o script de depois (corpo em texto, até 8 MB)
pub fn resposta_de(r: &Resposta) -> RespostaJs {
    let limite = r.corpo.len().min(8 * 1024 * 1024);
    RespostaJs {
        code: r.status,
        status: r.status_texto.clone(),
        headers: r.headers.clone(),
        body: String::from_utf8_lossy(&r.corpo[..limite]).into_owned(),
        tempo_ms: r.tempo_ms as u64,
    }
}
// #endregion

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ordem_e_pasta_do_setvar() {
        let mut w = modelo::novo_workspace("W");
        w.workspace_config.as_mut().unwrap().scripts_enabled = Some(true);
        let mut p = modelo::nova_pasta("P");
        p.folder_config.as_mut().unwrap().pre_request_script = Some("// pasta".into());
        let mut r = modelo::nova_requisicao("R");
        r.request.as_mut().unwrap().pre_request_script = Some("// req".into());
        r.request.as_mut().unwrap().post_response_script = Some("  ".into());
        let (ir, ip) = (r.id.clone(), p.id.clone());
        p.children = Some(vec![r]);
        w.children = Some(vec![p]);
        let banco = Banco { collection: vec![w], globals: vec![] };
        assert!(ligados(&banco, &ir));
        let f = fila(&banco, &ir, Fase::Antes);
        assert_eq!(f.len(), 2);
        assert_eq!(f[0].origem, "pasta \"P\"");
        assert_eq!(f[1].origem, "requisição");
        assert_eq!(f[1].pasta_id.as_deref(), Some(ip.as_str()));
        assert!(fila(&banco, &ir, Fase::Depois).is_empty());
        assert_eq!(f[1].colecao_id.as_deref(), Some(ip.as_str()));
    }

    #[test]
    fn grava_na_pasta_no_ambiente_e_nas_globais() {
        let mut w = modelo::novo_workspace("W");
        let amb = w.workspace_config.as_ref().unwrap().environments.first().map(|a| a.id.clone());
        let p = modelo::nova_pasta("P");
        let ip = p.id.clone();
        w.children = Some(vec![p]);
        let wid = w.id.clone();
        let mut banco = Banco { collection: vec![w], globals: vec![] };
        let saida = Saida {
            pasta: vec![("x".into(), Some("1".into()))],
            ambiente: vec![("token".into(), Some("t".into()))],
            globais: vec![("g".into(), Some("2".into()))],
            ..Default::default()
        };
        gravar(&mut banco, &ip, amb.as_deref(), &[Feito { origem: "p".into(), pasta_id: Some(ip.clone()), colecao_id: None, saida }]);
        let p = modelo::achar(&banco.collection, &ip).unwrap();
        assert_eq!(p.folder_config.as_ref().unwrap().variables.as_ref().unwrap()[0].value, "1");
        assert_eq!(banco.globals[0].key, "g");
        let w = modelo::achar(&banco.collection, &wid).unwrap();
        let cfg = w.workspace_config.as_ref().unwrap();
        match amb {
            Some(a) => assert!(cfg.environments.iter().find(|e| e.id == a).unwrap().variables.iter().any(|v| v.key == "token")),
            None => assert!(banco.globals.iter().any(|v| v.key == "token")),
        }
    }
}
