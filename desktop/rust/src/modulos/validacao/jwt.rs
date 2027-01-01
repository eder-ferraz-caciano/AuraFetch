//! JWT: decodificar (cabeçalho, payload e datas), conferir a assinatura HMAC com o segredo
//! e assinar um token novo. Junta as duas ferramentas de JWT do app antigo.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, Mac};
use serde_json::{Value, json};
use sha2::{Sha256, Sha384, Sha512};

// #region Tipos
/// Os algoritmos HMAC, na ordem do combo.
pub const ALGORITMOS: [&str; 3] = ["HS256", "HS384", "HS512"];

/// O token aberto.
#[derive(Debug, Clone, PartialEq)]
pub struct Decodificado {
    pub cabecalho: Value,
    pub payload: Value,
    pub assinatura: String,
}
// #endregion

// #region Decodificação
// Abre as três partes do token (sem conferir a assinatura)
pub fn decodificar(token: &str) -> Result<Decodificado, String> {
    let partes: Vec<&str> = limpar(token).split('.').collect();
    if partes.len() != 3 {
        return Err("O JWT precisa de 3 partes separadas por ponto.".into());
    }
    Ok(Decodificado {
        cabecalho: parte_json(partes[0], "cabeçalho")?,
        payload: parte_json(partes[1], "payload")?,
        assinatura: partes[2].to_string(),
    })
}

// As datas do payload (exp, iat, nbf) por extenso e a validade, comparando com `agora`.
// Data que não é um número inteiro de segundos vira aviso, e não some
pub fn datas(payload: &Value, agora: i64) -> String {
    let mut texto = String::new();
    for (campo, nome) in [
        ("iat", "Emitido em"),
        ("nbf", "Vale a partir de"),
        ("exp", "Expira em"),
    ] {
        match segundos(payload, campo) {
            // No horário local (como o Cron), com o UTC ao lado para conferir
            Some(Ok(s)) => texto.push_str(&format!(
                "{nome}: {} (horário local; {} UTC)\n",
                data_local(s),
                data_utc(s)
            )),
            Some(Err(Invalida::NaoInteiro)) => texto.push_str(&format!(
                "⚠ {campo} inválido: {} (precisa ser segundos inteiros)\n",
                payload[campo]
            )),
            Some(Err(Invalida::ForaDoIntervalo)) => texto.push_str(&format!(
                "⚠ {campo} inválido: {} passa do ano 9999 (está em milissegundos?)\n",
                payload[campo]
            )),
            None => {}
        }
    }
    let futuro = match segundos(payload, "nbf") {
        Some(Ok(nbf)) if nbf > agora => {
            texto.push_str(&format!(
                "✖ Ainda não vale: começa em {}\n",
                duracao(nbf - agora)
            ));
            true
        }
        _ => false,
    };
    match segundos(payload, "exp") {
        Some(Ok(exp)) if exp < agora => {
            texto.push_str(&format!("✖ Vencido há {}\n", duracao(agora - exp)))
        }
        // Ainda não começou: dizer "vale por mais" seria enganoso
        Some(Ok(exp)) if futuro => {
            texto.push_str(&format!("Vence daqui a {}\n", duracao(exp - agora)))
        }
        Some(Ok(exp)) => texto.push_str(&format!("✔ Vale por mais {}\n", duracao(exp - agora))),
        Some(Err(_)) => texto.push_str("✖ exp inválido: não dá para saber se venceu\n"),
        None => texto.push_str("Sem exp: não vence\n"),
    }
    texto
}

/// Por que um campo de data não serve.
enum Invalida {
    NaoInteiro,
    ForaDoIntervalo,
}

// Um campo de data: ausente (None), segundos inteiros (Ok) ou o motivo de não servir (Err)
fn segundos(payload: &Value, campo: &str) -> Option<Result<i64, Invalida>> {
    let valor = payload.get(campo)?;
    let Some(s) = valor.as_i64() else {
        return Some(Err(Invalida::NaoInteiro));
    };
    // Datas além do ano 9999 não são datas de verdade
    Some(if (-62_135_596_800..=253_402_300_799).contains(&s) {
        Ok(s)
    } else {
        Err(Invalida::ForaDoIntervalo)
    })
}

// Tira espaços e o prefixo "Bearer " que vem junto ao copiar de um cabeçalho HTTP
pub fn limpar(token: &str) -> &str {
    let t = token.trim();
    match t.get(..7) {
        Some(p) if p.eq_ignore_ascii_case("bearer ") => t[7..].trim(),
        _ => t,
    }
}
// #endregion

// #region Assinatura
// Confere a assinatura HMAC com o segredo (o algoritmo vem do cabeçalho)
pub fn conferir(token: &str, segredo: &str) -> Result<bool, String> {
    let aberto = decodificar(token)?;
    let algoritmo = aberto.cabecalho["alg"].as_str().unwrap_or_default();
    if !ALGORITMOS.contains(&algoritmo) {
        return Err(format!(
            "Só sei conferir HS256, HS384 e HS512 (o token usa {algoritmo})."
        ));
    }
    let (conteudo, _) = limpar(token)
        .rsplit_once('.')
        .ok_or("Token sem assinatura.")?;
    Ok(hmac_base64(algoritmo, segredo, conteudo)? == aberto.assinatura)
}

// Assina o payload (JSON) com o algoritmo e o segredo e devolve o token
pub fn assinar(payload_json: &str, algoritmo: &str, segredo: &str) -> Result<String, String> {
    if payload_json.trim().is_empty() {
        return Err("o payload está vazio: escreva um objeto JSON ({ \"sub\": \"123\" }).".into());
    }
    let payload: Value = serde_json::from_str(payload_json).map_err(|e| {
        format!(
            "o payload não é JSON válido (linha {}, coluna {}).",
            e.line(),
            e.column().max(1)
        )
    })?;
    if !payload.is_object() {
        return Err("o payload precisa ser um objeto JSON ({ ... }).".into());
    }
    let cabecalho = json!({ "alg": algoritmo, "typ": "JWT" });
    let conteudo = format!(
        "{}.{}",
        URL_SAFE_NO_PAD.encode(cabecalho.to_string()),
        URL_SAFE_NO_PAD.encode(payload.to_string())
    );
    Ok(format!(
        "{conteudo}.{}",
        hmac_base64(algoritmo, segredo, &conteudo)?
    ))
}
// #endregion

// #region Auxiliares
// Uma parte do token em JSON
fn parte_json(parte: &str, nome: &str) -> Result<Value, String> {
    let bytes = URL_SAFE_NO_PAD
        .decode(parte.trim_end_matches('='))
        .map_err(|_| format!("O {nome} não é Base64 URL válido."))?;
    serde_json::from_slice(&bytes).map_err(|_| format!("O {nome} não é JSON."))
}

// O HMAC do conteúdo em Base64 URL sem preenchimento
fn hmac_base64(algoritmo: &str, segredo: &str, conteudo: &str) -> Result<String, String> {
    let chave = segredo.as_bytes();
    let bytes = match algoritmo {
        "HS256" => calcular::<Hmac<Sha256>>(chave, conteudo)?,
        "HS384" => calcular::<Hmac<Sha384>>(chave, conteudo)?,
        "HS512" => calcular::<Hmac<Sha512>>(chave, conteudo)?,
        outro => return Err(format!("Algoritmo não suportado: {outro}")),
    };
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

// O HMAC genérico
fn calcular<M: Mac + hmac::digest::KeyInit>(
    chave: &[u8],
    conteudo: &str,
) -> Result<Vec<u8>, String> {
    let mut mac = <M as hmac::digest::KeyInit>::new_from_slice(chave).map_err(|e| e.to_string())?;
    mac.update(conteudo.as_bytes());
    Ok(mac.finalize().into_bytes().to_vec())
}

// Segundos desde 1970 no horário local, "AAAA-MM-DD HH:MM:SS"
fn data_local(segundos: i64) -> String {
    use chrono::TimeZone;
    match chrono::Local.timestamp_opt(segundos, 0) {
        chrono::LocalResult::Single(d) | chrono::LocalResult::Ambiguous(d, _) => {
            d.format("%Y-%m-%d %H:%M:%S").to_string()
        }
        chrono::LocalResult::None => data_utc(segundos),
    }
}

// Segundos desde 1970 em UTC, "AAAA-MM-DD HH:MM:SS"
fn data_utc(segundos: i64) -> String {
    let (dias, resto) = (segundos.div_euclid(86_400), segundos.rem_euclid(86_400));
    let (ano, mes, dia) = crate::compartilhado::datas::data_civil(dias);
    format!(
        "{ano:04}-{mes:02}-{dia:02} {:02}:{:02}:{:02}",
        resto / 3600,
        resto % 3600 / 60,
        resto % 60
    )
}

// Duração curta: 3 d 4 h, 5 h 2 min, 40 s
fn duracao(segundos: i64) -> String {
    match segundos {
        s if s >= 86_400 => format!("{} d {} h", s / 86_400, s % 86_400 / 3600),
        s if s >= 3600 => format!("{} h {} min", s / 3600, s % 3600 / 60),
        s if s >= 60 => format!("{} min", s / 60),
        s => format!("{s} s"),
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // O exemplo do jwt.io (HS256, segredo "your-256-bit-secret")
    const TOKEN: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIiwibmFtZSI6IkpvaG4gRG9lIiwiaWF0IjoxNTE2MjM5MDIyfQ.SflKxwRJSMeKKF2QT4fwpMeJf36POk6yJV_adQssw5c";

    #[test]
    fn decodifica_e_confere() {
        let d = decodificar(TOKEN).unwrap();
        assert_eq!(d.payload["name"], "John Doe");
        assert!(conferir(TOKEN, "your-256-bit-secret").unwrap());
        assert!(!conferir(TOKEN, "errado").unwrap());
        let texto = datas(&d.payload, 0);
        // Horário local primeiro, UTC ao lado
        assert!(texto.contains("Emitido em: "), "{texto}");
        assert!(
            texto.contains("(horário local; 2018-01-18 01:30:22 UTC)"),
            "{texto}"
        );
    }

    #[test]
    fn assina_nos_tres_algoritmos() {
        for alg in ALGORITMOS {
            let token = assinar(r#"{"sub":"1","exp":100}"#, alg, "s").unwrap();
            assert!(conferir(&token, "s").unwrap(), "{alg}");
            assert!(datas(&decodificar(&token).unwrap().payload, 200).starts_with("Expira em"));
        }
        assert!(assinar("[1]", "HS256", "s").is_err());
        assert!(decodificar("a.b").is_err());
    }

    #[test]
    fn casos_do_qa() {
        assert_eq!(
            decodificar(&format!("Bearer {TOKEN}")).unwrap().payload["name"],
            "John Doe"
        );
        assert!(conferir(&format!("bearer  {TOKEN}"), "your-256-bit-secret").unwrap());
        let futuro = datas(&serde_json::json!({ "nbf": 1000 }), 10);
        assert!(futuro.contains("Ainda não vale"), "{futuro}");
        let ruim = datas(&serde_json::json!({ "exp": 1e300, "iat": "x" }), 10);
        assert!(
            ruim.contains("exp inválido") && ruim.contains("iat inválido"),
            "{ruim}"
        );
        assert!(!ruim.contains("Sem exp"));
    }

    #[test]
    fn nbf_futuro_e_exp_em_milissegundos() {
        let agora = 1_000_000;
        let texto = datas(
            &serde_json::json!({"nbf": agora + 100, "exp": agora + 200}),
            agora,
        );
        assert!(
            texto.contains("Ainda não vale") && !texto.contains("Vale por mais"),
            "{texto}"
        );
        let texto = datas(&serde_json::json!({"exp": 99_999_999_999_999_i64}), agora);
        assert!(texto.contains("milissegundos"), "{texto}");
    }
}
// #endregion
