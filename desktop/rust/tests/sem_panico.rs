//! Fuzz das funções puras: milhares de textos aleatórios (acentos, emoji, controles, os
//! caracteres especiais de cada formato) passam por toda função que recebe o que o usuário
//! digita, e nenhuma pode dar panic. Nasceu do Hex com "ação" (fatiava por bytes).

use std::panic::{AssertUnwindSafe, catch_unwind};

use aura_fetch::compartilhado::{rede, texto};
use aura_fetch::modulos::etiquetas::{conversao, dpl, elementos, elementos::Linguagem, zpl};
use aura_fetch::modulos::geradores::{codigos, uuid};
use aura_fetch::modulos::rede::ping;
use aura_fetch::modulos::rtsp::{endereco, salvas};
use aura_fetch::modulos::texto::{codificar, diff, hash, json_yaml, regex};
use aura_fetch::modulos::validacao::{cron, documentos, jwt};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// Quantos textos por rodada (cada um passa por todas as funções).
const RODADAS: usize = 10_000;

/// Os pedaços de que os textos são feitos: o que quebra fatiamento por byte e o que cada
/// formato trata de um jeito especial.
const PECAS: &[&str] = &[
    "a",
    "Z",
    "0",
    "9",
    "f",
    "F",
    "x",
    "0x",
    "ç",
    "ã",
    "É",
    "ß",
    "🙂",
    "👍🏽",
    "漢",
    "\u{301}",
    "\u{200d}",
    "\0",
    "\t",
    "\n",
    "\r\n",
    "\u{2}",
    "\u{3}",
    " ",
    "  ",
    "%",
    "%2",
    "%zz",
    "+",
    "/",
    "=",
    "-",
    "_",
    ".",
    ",",
    ":",
    ": ",
    ";",
    "{",
    "}",
    "[",
    "]",
    "(",
    ")",
    "\"",
    "'",
    "\\",
    "*",
    "?",
    "#",
    "@",
    "&",
    "<",
    ">",
    "|",
    "^",
    "~",
    "$",
    "^XA",
    "^FO1,2",
    "^FD",
    "^FS",
    "^FH",
    "_5E",
    "1A1",
    "1B1",
    "LO",
    "D11",
    "H",
    "c",
    "E",
    "*/",
    "1-5",
    "MON",
    "JAN",
    "@daily",
    "eyJ",
    "Bearer ",
    "rtsp://",
    "u:s@",
    "[::1]",
    ":554",
    "12345678901234567890123",
    "1e999",
    "-",
    "- ",
    "a: ",
    "{a: 1, a: 2}",
    "(?<x>",
    "{2,1}",
    "\\d",
    "\u{feff}",
    "\u{fffd}",
    "\u{10ffff}",
];

// Monta um texto aleatório com até `tamanho` peças
fn texto_aleatorio(rng: &mut StdRng, tamanho: usize) -> String {
    let n = rng.random_range(0..=tamanho);
    (0..n)
        .map(|_| PECAS[rng.random_range(0..PECAS.len())])
        .collect()
}

// Roda a função e anota o panic com a entrada que o causou
fn sem_panico(erros: &mut Vec<String>, nome: &str, entrada: &str, f: impl FnOnce()) {
    let mesmo_nome = erros
        .iter()
        .filter(|e| e.starts_with(&format!("{nome}(")))
        .count();
    if catch_unwind(AssertUnwindSafe(f)).is_err() && mesmo_nome < 3 {
        erros.push(format!("{nome}({entrada:?})"));
    }
}

// Mensagem de erro com controle ou marca de direção crua (o RLO inverte a frase na tela)
fn erro_sujo(
    erros: &mut Vec<String>,
    nome: &str,
    entrada: &str,
    resultado: Result<impl Sized, String>,
) {
    let Err(msg) = resultado else { return };
    let sujo = msg.chars().any(|c| {
        (c.is_control() && c != '\n')
            || matches!(c as u32, 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x2069 | 0xFEFF)
    });
    let mesmo = erros
        .iter()
        .filter(|e| e.starts_with(&format!("sujo {nome}(")))
        .count();
    if sujo && mesmo < 3 {
        erros.push(format!("sujo {nome}({entrada:?}) → {msg:?}"));
    }
}

#[test]
fn nenhuma_funcao_pura_da_panic() {
    // Panics esperados viram falha do teste: o hook padrão só polui a saída
    std::panic::set_hook(Box::new(|_| {}));
    let mut rng = StdRng::seed_from_u64(20261217);
    let mut erros = Vec::new();
    for _ in 0..RODADAS {
        let longo = if rng.random_bool(0.2) { 40 } else { 12 };
        let t = texto_aleatorio(&mut rng, longo);
        let u = texto_aleatorio(&mut rng, 6);
        let e = &mut erros;
        for (_, f) in codificar::FORMATOS {
            sem_panico(e, "codificar", &t, || drop(codificar::codificar(&t, f)));
            sem_panico(e, "decodificar", &t, || drop(codificar::decodificar(&t, f)));
        }
        for (_, op) in json_yaml::OPERACOES {
            sem_panico(e, "json_yaml", &t, || drop(json_yaml::converter(&t, op)));
        }
        sem_panico(e, "chaves_json", &t, || {
            drop(json_yaml::chaves_repetidas_json(&t))
        });
        sem_panico(e, "chaves_yaml", &t, || {
            drop(json_yaml::chaves_repetidas_yaml(&t))
        });
        let opcoes = regex::Opcoes {
            global: true,
            ignorar_caixa: true,
            multilinha: true,
            ponto_pega_quebra: false,
        };
        sem_panico(e, "regex", &t, || drop(regex::testar(&u, &t, opcoes)));
        sem_panico(e, "diff", &t, || drop(diff::comparar(&t, &u, true)));
        sem_panico(e, "hash", &t, || drop(hash::de_texto(&t, &u)));
        for (_, f, _) in codigos::FORMATOS {
            sem_panico(e, "codigos::validar_lote", &t, || {
                drop(codigos::validar_lote(&t, f))
            });
        }
        sem_panico(e, "codigos::nome_arquivo", &t, || {
            drop(codigos::nome_arquivo(&t, 3))
        });
        let formato = uuid::Formato {
            maiusculas: true,
            sem_hifens: true,
        };
        sem_panico(e, "uuid::reformatar", &t, || {
            drop(uuid::reformatar(&t, formato))
        });
        sem_panico(e, "documentos", &t, || drop(documentos::validar_lote(&t)));
        sem_panico(e, "cron", &t, || {
            if let Ok(c) = cron::ler(&t) {
                drop(c.descrever());
                drop(cron::proximas_locais(&c, 3));
            }
        });
        sem_panico(e, "jwt", &t, || {
            drop(jwt::decodificar(&t));
            drop(jwt::conferir(&t, &u));
            drop(jwt::assinar(&t, "HS256", &u));
        });
        sem_panico(e, "etiquetas", &t, || {
            let mut z = zpl::ler(&t);
            let mut d = dpl::ler(&t);
            for x in z.iter_mut().chain(d.iter_mut()) {
                drop(elementos::rotulo(x));
                elementos::mover(x, -5, 7);
                x.dado = u.clone();
            }
            drop(zpl::montar(&z));
            drop(dpl::montar(&d));
            let _ = conversao::parece(&t);
            drop(conversao::converter(&z, Linguagem::Dpl, 10.0, 5.0));
            drop(conversao::converter(&d, Linguagem::Zpl, 10.0, 5.0));
        });
        sem_panico(e, "rtsp", &t, || {
            drop(endereco::ler(&t));
            drop(salvas::sem_senha(&t));
            drop(salvas::incluir(&salvas::ler_lista(&u), &t));
        });
        sem_panico(e, "rede", &t, || {
            drop(rede::ler_host(&t));
            let _ = rede::host_valido(&t);
            drop(rede::erro_pt(&t));
            drop(ping::ler_porta(&t));
        });
        // Erros que citam o valor digitado: nada de controle ou bidi cru
        for (_, f) in codificar::FORMATOS {
            erro_sujo(e, "decodificar", &t, codificar::decodificar(&t, f));
        }
        for (_, f, _) in codigos::FORMATOS {
            for l in codigos::validar_lote(&t, f) {
                erro_sujo(e, "codigos", &t, l.erro.map_or(Ok(()), Err));
            }
        }
        erro_sujo(e, "cron", &t, cron::ler(&t).map(|_| ()));
        erro_sujo(e, "regex", &u, regex::testar(&u, &t, opcoes).map(|_| ()));
        erro_sujo(e, "rede::ler_host", &t, rede::ler_host(&t));
        erro_sujo(e, "ping::ler_porta", &t, ping::ler_porta(&t));
        erro_sujo(e, "rtsp::endereco", &t, endereco::ler(&t).map(|_| ()));
        erro_sujo(e, "jwt", &t, jwt::decodificar(&t).map(|_| ()));
        for (_, op) in json_yaml::OPERACOES {
            erro_sujo(e, "json_yaml", &t, json_yaml::converter(&t, op));
        }
        erro_sujo(
            e,
            "arquivos::ler_pasta",
            &t,
            aura_fetch::compartilhado::arquivos::ler_pasta(&t).map(|_| ()),
        );
        sem_panico(e, "texto", &t, || {
            drop(texto::encurtar(&t, 5));
            drop(texto::largura_normal(&t));
        });
        // HTTP: cURL, coleções, pares em linhas, montagem com variáveis
        use aura_fetch::modulos::http::{intercambio, modelo, montagem, pares};
        let curl = format!("curl {t} -H '{u}' --data '{t}'");
        sem_panico(e, "http::de_curl", &t, || drop(intercambio::de_curl(&curl)));
        sem_panico(e, "http::de_curl_cru", &t, || {
            drop(intercambio::de_curl(&t))
        });
        sem_panico(e, "http::importar", &t, || drop(intercambio::importar(&t)));
        let runner_texto = format!(
            "passo {t}\n  x = json {u}\n  espera json {t} contém {u}\n  espera tempo < {u}"
        );
        sem_panico(e, "http::runner::analisar", &t, || {
            drop(aura_fetch::modulos::http::runner::analisar(&runner_texto))
        });
        sem_panico(e, "http::runner::analisar_cru", &t, || {
            drop(aura_fetch::modulos::http::runner::analisar(&t))
        });
        sem_panico(e, "http::runner::converter", &t, || {
            drop(aura_fetch::modulos::http::runner::converter_script(
                &format!(
                    "pm.environment.set({t}, pm.response.json(){u});\npm.expect({u}).to.equal({t})"
                ),
            ))
        });
        sem_panico(e, "http::runner::caminho", &t, || {
            let _ = aura_fetch::modulos::http::runner::no_caminho(
                &serde_json::json!({"a": [1]}),
                &t,
            );
        });
        sem_panico(e, "http::pares", &t, || {
            drop(pares::ler(&t, ':', &[]));
            let (q, c) = pares::ler_params(&t, &[], &[]);
            drop(pares::escrever_params(&q, &c));
            drop(pares::escrever_form(&pares::ler_form(&t, &[])));
            drop(pares::escrever_variaveis(&pares::ler_variaveis(&t, &[])));
        });
        sem_panico(e, "http::montar", &t, || {
            let mut banco = modelo::Banco::default();
            let mut w = modelo::novo_workspace("w");
            let mut no = modelo::nova_requisicao(&u);
            let id = no.id.clone();
            if let Some(r) = no.request.as_mut() {
                r.url = format!("http://h/{t}/:id?{u}");
                r.body = t.clone();
                r.body_type = "json".into();
            }
            w.children = Some(vec![no]);
            banco.collection.push(w);
            let r = modelo::achar(&banco.collection, &id)
                .and_then(|n| n.request.clone())
                .unwrap();
            drop(montagem::montar(&banco, &id, &r));
        });
        erro_sujo(
            e,
            "http::de_curl",
            &t,
            intercambio::de_curl(&curl).map(|_| ()),
        );
        erro_sujo(
            e,
            "http::runner::analisar",
            &t,
            aura_fetch::modulos::http::runner::analisar(&t)
                .map(|_| ())
                .map_err(|l| l.join(" ")),
        );
        erro_sujo(
            e,
            "http::importar",
            &t,
            intercambio::importar(&t).map(|_| ()),
        );
    }
    let _ = std::panic::take_hook();
    assert!(
        erros.is_empty(),
        "panics ou mensagens sujas:\n{}",
        erros.join("\n")
    );
}
