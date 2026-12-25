#[allow(unused_imports)]
use super::*;

// #region Leitura do texto
// Texto do usuário dentro de uma mensagem (entre aspas, invisíveis à mostra)
pub(super) fn v(texto: &str) -> String {
    format!("\"{}\"", crate::compartilhado::texto::valor(texto))
}

// Lê o texto do Runner; os erros dizem a linha e o que estava errado
pub fn analisar(texto: &str) -> Result<Plano, Vec<String>> {
    let mut plano = Plano::default();
    let mut erros = Vec::new();
    for (i, bruta) in texto.lines().enumerate() {
        let n = i + 1;
        let linha = bruta.trim();
        if linha.is_empty() || linha.starts_with('#') || linha.starts_with("//") {
            continue;
        }
        let (palavra, resto) = separar(linha);
        let resultado = match palavra.to_lowercase().as_str() {
            "passo" => {
                if resto.is_empty() {
                    Err("diga o nome da requisição: passo Login".to_string())
                } else if plano.passos.len() >= MAX_PASSOS {
                    Err(format!("no máximo {MAX_PASSOS} passos"))
                } else {
                    // Comentário no fim da linha do passo: "passo Login  # entra"
                    let nome = match resto.find(" #") {
                        Some(i) => resto[..i].trim_end(),
                        None => resto,
                    };
                    plano.passos.push(Passo {
                        requisicao: nome.to_string(),
                        linha: n,
                        ..Default::default()
                    });
                    Ok(())
                }
            }
            "repetir" => numero(resto)
                .filter(|v| (1..=u64::from(MAX_REPETIR)).contains(v))
                .map(|v| plano.repetir = v as u32)
                .ok_or_else(|| format!("repetir aceita de 1 a {MAX_REPETIR}: repetir 3")),
            "intervalo" => duracao(resto)
                .filter(|d| *d <= MAX_INTERVALO)
                .map(|d| plano.intervalo = d)
                .ok_or_else(|| "intervalo em ms ou s, até 600 s: intervalo 500ms".to_string()),
            "parar" => {
                plano.parar_na_falha = true;
                Ok(())
            }
            "continuar" => {
                plano.parar_na_falha = false;
                Ok(())
            }
            "definir" => definicao(resto).map(|d| match plano.passos.last_mut() {
                Some(p) => p.definicoes.push(d),
                None => plano.definicoes.push(d),
            }),
            "espera" | "esperar" => match plano.passos.last_mut() {
                None => Err("a asserção precisa vir dentro de um passo".to_string()),
                Some(p) => assercao(resto, linha).map(|a| p.assercoes.push(a)),
            },
            _ if linha.contains('=') => match plano.passos.last_mut() {
                None => Err("a extração precisa vir dentro de um passo".to_string()),
                Some(p) => extracao(linha).map(|e| p.extracoes.push(e)),
            },
            _ => Err("instrução desconhecida (use passo, espera, definir, repetir, intervalo, parar ou continuar)".to_string()),
        };
        if let Err(e) = resultado {
            erros.push(format!("Linha {n}: {e}."));
        }
    }
    if plano.passos.is_empty() && erros.is_empty() {
        erros.push("O Runner não tem passos: escreva \"passo <nome da requisição>\".".into());
    }
    if erros.is_empty() {
        Ok(plano)
    } else {
        Err(erros)
    }
}

// Primeira palavra e o resto da linha
pub(super) fn separar(linha: &str) -> (&str, &str) {
    match linha.split_once(char::is_whitespace) {
        Some((a, b)) => (a, b.trim()),
        None => (linha, ""),
    }
}

// Número inteiro positivo
pub(super) fn numero(texto: &str) -> Option<u64> {
    texto.trim().parse().ok()
}

// "500ms", "2s", "1,5s", "300" (ms)
pub(super) fn duracao(texto: &str) -> Option<Duration> {
    let t = texto
        .trim()
        .to_lowercase()
        .replace(',', ".")
        .replace(' ', "");
    let (num, fator) = if let Some(n) = t.strip_suffix("ms") {
        (n, 1.0)
    } else if let Some(n) = t.strip_suffix('s') {
        (n, 1000.0)
    } else {
        (t.as_str(), 1.0)
    };
    let v: f64 = num.parse().ok()?;
    (v.is_finite() && v >= 0.0).then(|| Duration::from_millis((v * fator).round() as u64))
}

// "-> ambiente" no fim da linha (padrão: ambiente)
pub(super) fn escopo_no_fim(texto: &str) -> Result<(&str, Escopo), String> {
    let Some((antes, depois)) = texto.rsplit_once("->") else {
        return Ok((texto.trim(), Escopo::Ambiente));
    };
    let escopo = match depois.trim().to_lowercase().as_str() {
        "ambiente" | "env" | "environment" => Escopo::Ambiente,
        "global" | "globais" | "globals" => Escopo::Global,
        "pasta" | "folder" => Escopo::Pasta,
        outro => {
            return Err(format!(
                "destino {} desconhecido: use -> ambiente, -> global ou -> pasta",
                v(outro)
            ));
        }
    };
    Ok((antes.trim(), escopo))
}

// Nome de variável: letras, números, _ - .
pub(super) fn nome_valido(nome: &str) -> bool {
    !nome.is_empty()
        && nome.len() <= 128
        && nome
            .chars()
            .all(|c| c.is_alphanumeric() || "_-.".contains(c))
}

// definir x = valor -> escopo
pub(super) fn definicao(resto: &str) -> Result<Definicao, String> {
    let (corpo, escopo) = escopo_no_fim(resto)?;
    let (nome, valor) = corpo
        .split_once('=')
        .ok_or("use: definir nome = valor -> ambiente")?;
    let nome = nome.trim();
    if !nome_valido(nome) {
        return Err(format!("nome de variável inválido: {}", v(nome)));
    }
    Ok(Definicao {
        variavel: nome.into(),
        valor: sem_aspas(valor.trim()).into(),
        escopo,
    })
}

// x = json $.token -> ambiente | x = header Nome | x = status
pub(super) fn extracao(linha: &str) -> Result<Extracao, String> {
    let (corpo, escopo) = escopo_no_fim(linha)?;
    let (nome, fonte) = corpo
        .split_once('=')
        .ok_or("use: nome = json $.campo -> ambiente")?;
    let nome = nome.trim();
    if !nome_valido(nome) {
        return Err(format!("nome de variável inválido: {}", v(nome)));
    }
    let (tipo, arg) = separar(fonte.trim());
    let origem = match tipo.to_lowercase().as_str() {
        "json" => Origem::Json(caminho_valido(arg)?),
        "header" if !arg.is_empty() => Origem::Header(arg.into()),
        "status" => Origem::Status,
        _ => return Err("a extração lê json <caminho>, header <nome> ou status".into()),
    };
    Ok(Extracao {
        variavel: nome.into(),
        origem,
        escopo,
    })
}

// espera status = 200 | espera json <caminho> (=|!=|contém|existe) <valor> | espera header <nome> … | espera tempo < 800ms
pub(super) fn assercao(resto: &str, linha: &str) -> Result<Assercao, String> {
    let (tipo, depois) = separar(resto);
    let (alvo, comparacao) = match tipo.to_lowercase().as_str() {
        "status" => (Alvo::Status, depois),
        "tempo" => (Alvo::Tempo, depois),
        "corpo" | "texto" => (Alvo::Corpo, depois),
        "json" => {
            let (caminho, c) = separar(depois);
            (Alvo::Json(caminho_valido(caminho)?), c)
        }
        "header" => {
            let (nome, c) = separar(depois);
            if nome.is_empty() {
                return Err("diga o header: espera header Content-Type contém json".into());
            }
            (Alvo::Header(nome.into()), c)
        }
        _ => {
            return Err(
                "a asserção confere status, json <caminho>, header <nome>, corpo ou tempo".into(),
            );
        }
    };
    let (op, valor) = separar(comparacao);
    let operador = match op.to_lowercase().as_str() {
        "=" | "==" | "é" | "igual" => Operador::Igual,
        "!=" | "<>" => Operador::Diferente,
        "contém" | "contem" | "inclui" => Operador::Contem,
        "<" => Operador::Menor,
        "existe" => Operador::Existe,
        // Sem operador ("espera status 200"): mostra a linha já corrigida
        _ if !op.is_empty() && valor.is_empty() => {
            return Err(format!(
                "falta o operador (=, !=, contém, < ou existe): escreva {} = {op}",
                linha.trim().trim_end_matches(op).trim_end()
            ));
        }
        _ => return Err("use =, !=, contém, < ou existe".into()),
    };
    match (&alvo, operador) {
        (Alvo::Tempo, Operador::Menor) => {
            duracao(valor).ok_or("o tempo vai em ms ou s: espera tempo < 800ms")?;
        }
        (Alvo::Tempo, _) => return Err("o tempo só compara com <: espera tempo < 800ms".into()),
        (Alvo::Status, Operador::Igual | Operador::Diferente | Operador::Menor) => {
            numero(valor).ok_or("o status é um número: espera status = 200")?;
        }
        (Alvo::Status, _) => return Err("o status compara com =, != ou <".into()),
        (_, Operador::Existe) => {}
        (_, Operador::Menor) => {
            valor
                .trim()
                .parse::<f64>()
                .map_err(|_| "o < compara com um número")?;
        }
        _ if valor.is_empty() => return Err("falta o valor esperado".into()),
        _ => {}
    }
    Ok(Assercao {
        alvo,
        operador,
        valor: valor.trim().into(),
        texto: linha.trim().into(),
    })
}

// Tira aspas de um valor "assim" ou 'assim'
pub(super) fn sem_aspas(t: &str) -> &str {
    for q in ['"', '\''] {
        if t.len() >= 2 && t.starts_with(q) && t.ends_with(q) {
            return &t[1..t.len() - 1];
        }
    }
    t
}

// Confere o caminho JSON ($.a.b[0], a.b, $[1]) já na leitura
pub(super) fn caminho_valido(caminho: &str) -> Result<String, String> {
    if caminho.is_empty() {
        return Err("falta o caminho JSON: $.token ou data.items[0].id".into());
    }
    partes(caminho).map(|_| caminho.to_string())
}
// #endregion
