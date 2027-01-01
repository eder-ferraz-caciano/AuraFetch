//! As variáveis de uma execução: as da suíte, as do ambiente escolhido (com os segredos do
//! chaveiro ou das variáveis de ambiente do sistema) e as extraídas dos casos anteriores.

use crate::modulos::http::segredos::chaveiro;
use std::collections::BTreeMap;

use super::suite::Suite;

// #region Tipos
/// O serviço do chaveiro dos segredos das suítes.
pub const SERVICO_CHAVEIRO: &str = "AuraFetch Testes";

/// As variáveis em uso, mais os valores que são segredos (para mascarar nos relatórios).
#[derive(Debug, Clone, Default)]
pub struct Variaveis {
    pub valores: BTreeMap<String, String>,
    pub segredos: Vec<String>,
}
// #endregion

// #region Montagem
// As variáveis da suíte no ambiente (None: só as da suíte); o segredo que falta é erro
pub fn do_ambiente(
    suite: &Suite,
    ambiente: Option<&str>,
    ler_segredo: &dyn Fn(&str) -> Result<Option<String>, String>,
) -> Result<Variaveis, String> {
    let mut v = Variaveis::default();
    let mut brutas = suite.variaveis.clone();
    // Suíte sem ambientes ignora o ambiente escolhido (igual na tela e na linha de comando)
    let ambiente = ambiente.filter(|_| !suite.ambientes.is_empty());
    if let Some(nome) = ambiente {
        let doambiente = suite.ambientes.get(nome).ok_or_else(|| {
            let lista: Vec<&str> = suite.ambientes.keys().map(String::as_str).collect();
            if lista.is_empty() {
                format!(
                    "A suíte \"{}\" não tem ambientes (pedido: {nome}).",
                    suite.nome
                )
            } else {
                format!(
                    "A suíte \"{}\" não tem o ambiente \"{nome}\" (tem: {}).",
                    suite.nome,
                    lista.join(", ")
                )
            }
        })?;
        brutas.extend(doambiente.clone());
    }
    for (chave, bruto) in brutas {
        let valor = resolver(&chave, &bruto, ler_segredo)?;
        if bruto.starts_with("chaveiro:") || bruto.starts_with("env:") || nome_secreto(&chave) {
            v.segredos.push(valor.clone());
        }
        v.valores.insert(chave, valor);
    }
    // Uma variável pode usar outra ou uma dinâmica, resolvida uma vez só para a suíte
    // ("brinco: QA-{{$aleatorio}}" vale o mesmo em todos os casos)
    let chaves: Vec<String> = v.valores.keys().cloned().collect();
    for chave in chaves {
        let (novo, _) = v.aplicar(&v.valores[&chave]);
        v.valores.insert(chave, novo);
    }
    Ok(v)
}

// "chaveiro:nome" lê do chaveiro; "env:NOME" da variável de ambiente; o resto é o valor
fn resolver(
    chave: &str,
    bruto: &str,
    ler_segredo: &dyn Fn(&str) -> Result<Option<String>, String>,
) -> Result<String, String> {
    if let Some(nome) = bruto.strip_prefix("chaveiro:") {
        return ler_segredo(nome.trim())?.ok_or_else(|| {
            format!(
                "A variável \"{chave}\" vem do chaveiro (\"{}\"), mas ele não tem esse segredo. Guarde-o na tela Testes de API (Segredos) ou use env:NOME no CI.",
                nome.trim()
            )
        });
    }
    if let Some(nome) = bruto.strip_prefix("env:") {
        return std::env::var(nome.trim()).map_err(|_| {
            format!(
                "A variável \"{chave}\" vem da variável de ambiente {}, que não está definida.",
                nome.trim()
            )
        });
    }
    Ok(bruto.to_string())
}

// Lê um segredo do chaveiro do sistema (serviço "AuraFetch Testes")
pub fn segredo_do_chaveiro(nome: &str) -> Result<Option<String>, String> {
    chaveiro(SERVICO_CHAVEIRO)
        .ler(&crate::compartilhado::texto::chave_do_chaveiro(nome))
        .map_err(|e| format!("Chaveiro do sistema: {e}"))
}

// Guarda um segredo no chaveiro do sistema
pub fn guardar_segredo(nome: &str, valor: &str) -> Result<(), String> {
    chaveiro(SERVICO_CHAVEIRO)
        .guardar(&crate::compartilhado::texto::chave_do_chaveiro(nome), valor)
        .map_err(|e| format!("Chaveiro do sistema: {e}"))
}

// Apaga um segredo do chaveiro; Ok(false) se ele não existia
pub fn apagar_segredo(nome: &str) -> Result<bool, String> {
    let existia = segredo_do_chaveiro(nome).map_or(true, |v| v.is_some());
    chaveiro(SERVICO_CHAVEIRO)
        .esquecer(&crate::compartilhado::texto::chave_do_chaveiro(nome))
        .map(|()| existia)
        .map_err(|e| format!("Chaveiro do sistema: {e}"))
}
// #endregion

// #region Substituição
impl Variaveis {
    // Troca {{nome}} pelo valor; devolve o texto e os nomes que ficaram sem valor
    pub fn aplicar(&self, texto: &str) -> (String, Vec<String>) {
        self.aplicar_codificando(texto, &|v: &str| v.to_string())
    }

    // Como `aplicar`, com cada valor passado por `codificar` (o form codifica o valor trocado)
    pub fn aplicar_codificando(
        &self,
        texto: &str,
        codificar: &dyn Fn(&str) -> String,
    ) -> (String, Vec<String>) {
        let mut saida = String::with_capacity(texto.len());
        let mut faltando = Vec::new();
        let mut resto = texto;
        while let Some(i) = resto.find("{{") {
            saida.push_str(&resto[..i]);
            let depois = &resto[i + 2..];
            match depois.find("}}") {
                Some(f) => {
                    let nome = depois[..f].trim();
                    match self.valores.get(nome).cloned().or_else(|| dinamica(nome)) {
                        Some(v) => saida.push_str(&codificar(&v)),
                        None => {
                            faltando.push(nome.to_string());
                            saida.push_str(&resto[i..i + 2 + f + 2]);
                        }
                    }
                    resto = &depois[f + 2..];
                }
                None => {
                    saida.push_str(&resto[i..]);
                    resto = "";
                }
            }
        }
        saida.push_str(resto);
        (saida, faltando)
    }

    // Aplica as variáveis em todo texto de um JSON (chaves e valores)
    pub fn aplicar_json(
        &self,
        valor: &serde_json::Value,
        faltando: &mut Vec<String>,
    ) -> serde_json::Value {
        use serde_json::Value;
        match valor {
            Value::String(s) => {
                let (t, f) = self.aplicar(s);
                faltando.extend(f);
                // "{{n}}" sozinho com valor numérico/JSON vira o valor (não texto)
                if s.trim().starts_with("{{")
                    && s.trim().ends_with("}}")
                    && s.matches("{{").count() == 1
                {
                    if let Ok(v @ (Value::Number(_) | Value::Bool(_) | Value::Null)) =
                        serde_json::from_str::<Value>(&t)
                    {
                        return v;
                    }
                }
                Value::String(t)
            }
            Value::Array(l) => {
                Value::Array(l.iter().map(|x| self.aplicar_json(x, faltando)).collect())
            }
            Value::Object(m) => Value::Object(
                m.iter()
                    .map(|(k, x)| (self.aplicar(k).0, self.aplicar_json(x, faltando)))
                    .collect(),
            ),
            outro => outro.clone(),
        }
    }

    // O texto com os segredos trocados por ••• (relatórios, histórico, tela)
    // Um JSON sem segredos (o snapshot vai para o git)
    pub fn mascarar_json(&self, v: &serde_json::Value) -> serde_json::Value {
        super::mascara::mascarar_json(v, &self.segredos)
    }

    pub fn mascarar(&self, texto: &str) -> String {
        super::mascara::mascarar_texto(texto, &self.segredos)
    }

    // As variáveis com segredo curto demais para procurar no texto livre (nome, tamanho)
    pub fn curtos(&self) -> Vec<(String, usize)> {
        self.valores
            .iter()
            .filter(|(_, v)| {
                !v.is_empty() && v.len() < super::mascara::MINIMO && self.segredos.contains(v)
            })
            .map(|(k, v)| (k.clone(), v.chars().count()))
            .collect()
    }
}

// O nome diz que o valor é segredo (token, senha, chave, cookie…)?
pub fn nome_secreto(nome: &str) -> bool {
    let n = nome.to_ascii_lowercase();
    [
        "token",
        "senha",
        "password",
        "passwd",
        "secret",
        "segredo",
        "key",
        "chave",
        "authorization",
        "auth",
        "cookie",
        "session",
        "sessao",
        "credencial",
        "credential",
    ]
    .iter()
    .any(|p| n.contains(p))
}
// #endregion

// #region Variáveis dinâmicas
// {{$uuid}}, {{$aleatorio}} (6 dígitos), {{$timestamp}} (s), {{$hoje}} (AAAA-MM-DD) e {{$agora}} (RFC 3339)
fn dinamica(nome: &str) -> Option<String> {
    Some(match nome {
        "$uuid" => uuid::Uuid::new_v4().to_string(),
        "$aleatorio" => format!("{:06}", rand::random_range(0..1_000_000u32)),
        "$timestamp" => chrono::Utc::now().timestamp().to_string(),
        "$hoje" => chrono::Local::now().format("%Y-%m-%d").to_string(),
        "$agora" => chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false),
        _ => return None,
    })
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // QA r2: suíte sem ambientes roda com qualquer ambiente escolhido (tela = CLI)
    #[test]
    fn sem_ambientes_ignora_a_escolha() {
        let s = super::super::suite::ler_texto(
            "variaveis: { base: http://a }\ncasos: [ { nome: A, pedido: { url: \"{{base}}\" } } ]",
            "s",
        )
        .unwrap();
        let v = do_ambiente(&s, Some("dev"), &|_| Ok(None)).unwrap();
        assert_eq!(v.valores["base"], "http://a");
    }

    // Ambiente vence a suíte; chaveiro e env resolvem; faltando é erro claro
    #[test]
    fn ambiente_e_segredos() {
        let s = super::super::suite::ler_texto(
            "variaveis: { base: http://a, x: '1' }\nambientes:\n  dev: { base: http://dev, senha: 'chaveiro:manejo' , tok: 'env:AF_TESTE_TOKEN_X' }\ncasos: [ { nome: A, pedido: { url: http://a } } ]",
            "s",
        )
        .unwrap();
        // SAFETY: só este teste usa essa variável
        unsafe { std::env::set_var("AF_TESTE_TOKEN_X", "tok-123") };
        let cofre = |n: &str| Ok((n == "manejo").then(|| "segredo-1".to_string()));
        let v = do_ambiente(&s, Some("dev"), &cofre).unwrap();
        assert_eq!(v.valores["base"], "http://dev");
        assert_eq!(v.valores["senha"], "segredo-1");
        assert_eq!(v.valores["tok"], "tok-123");
        assert_eq!(v.mascarar("Bearer tok-123 / segredo-1"), "Bearer ••• / •••");
        assert!(
            do_ambiente(&s, Some("prod"), &cofre)
                .unwrap_err()
                .contains("tem: dev")
        );
        let vazio = |_: &str| Ok(None);
        assert!(
            do_ambiente(&s, Some("dev"), &vazio)
                .unwrap_err()
                .contains("chaveiro")
        );
    }

    // {{x}} troca; o que falta fica e é listado; número sozinho vira número no JSON
    #[test]
    fn substitui() {
        let mut v = Variaveis::default();
        v.valores.insert("id".into(), "7".into());
        v.valores.insert("b".into(), "http://h".into());
        assert_eq!(
            v.aplicar("{{b}}/a/{{ id }}/{{x}}"),
            ("http://h/a/7/{{x}}".into(), vec!["x".into()])
        );
        let mut f = Vec::new();
        let j = v.aplicar_json(&serde_json::json!({"id": "{{id}}", "u": "{{b}}/x"}), &mut f);
        assert_eq!(j, serde_json::json!({"id": 7, "u": "http://h/x"}));
        let (t, f) = v.aplicar("{{$uuid}}|{{$aleatorio}}|{{$hoje}}");
        assert!(f.is_empty() && t.len() == 36 + 1 + 6 + 1 + 10, "{t}");
    }
}
// #endregion
