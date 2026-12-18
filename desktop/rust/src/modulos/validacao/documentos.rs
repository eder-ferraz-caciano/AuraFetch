//! CPF e CNPJ: validar (um ou vários, um por linha), formatar e gerar para teste. O CNPJ
//! aceita o formato alfanumérico da Receita (letras nas 12 primeiras posições, valor do
//! caractere = código ASCII − 48), que o app antigo não conhecia.

use rand::Rng;

// #region Tipos
/// O que o texto parece ser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Cpf,
    Cnpj,
}

/// O resultado da validação de um documento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resultado {
    pub tipo: Option<Tipo>,
    pub valido: bool,
    pub formatado: String,
    pub motivo: String,
}
// #endregion

// #region Validação
// Valida um CPF ou CNPJ, descobrindo o tipo pelo tamanho
pub fn validar(texto: &str) -> Resultado {
    let limpo = limpar(texto);
    // Nada de dígito ou letra (só emoji, símbolos): mostra a linha como veio
    if limpo.is_empty() {
        return Resultado {
            tipo: None,
            valido: false,
            formatado: texto.trim().to_string(),
            motivo: "Não tem dígitos de CPF nem de CNPJ".into(),
        };
    }
    let (tipo, valido, motivo) = match limpo.len() {
        11 if limpo.chars().all(|c| c.is_ascii_digit()) => {
            let ok = cpf_valido(&limpo);
            (Some(Tipo::Cpf), ok, motivo(ok, &limpo, "CPF"))
        }
        14 => {
            let ok = cnpj_valido(&limpo);
            (Some(Tipo::Cnpj), ok, motivo(ok, &limpo, "CNPJ"))
        }
        _ => (
            None,
            false,
            "Não tem 11 (CPF) nem 14 (CNPJ) caracteres".to_string(),
        ),
    };
    let formatado = match tipo {
        Some(Tipo::Cpf) => format!(
            "{}.{}.{}-{}",
            &limpo[..3],
            &limpo[3..6],
            &limpo[6..9],
            &limpo[9..]
        ),
        Some(Tipo::Cnpj) => format!(
            "{}.{}.{}/{}-{}",
            &limpo[..2],
            &limpo[2..5],
            &limpo[5..8],
            &limpo[8..12],
            &limpo[12..]
        ),
        // Inválido sem tipo: a linha como o usuário digitou, para ele se achar
        None => texto.trim().to_string(),
    };
    Resultado {
        tipo,
        valido,
        formatado,
        motivo: motivo.to_string(),
    }
}

// Valida várias linhas e devolve uma linha de resultado para cada
pub fn validar_lote(texto: &str) -> String {
    texto
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| {
            let r = validar(l);
            format!(
                "{} {}  — {}\n",
                if r.valido { "✔" } else { "✖" },
                crate::compartilhado::texto::encurtar(&r.formatado, 80),
                r.motivo
            )
        })
        .collect()
}
// #endregion

// #region Geração
// Um CPF válido aleatório (para teste)
pub fn gerar_cpf() -> String {
    let mut rng = rand::rng();
    let mut base: Vec<u32> = (0..9).map(|_| rng.random_range(0..10)).collect();
    if base.iter().all(|d| *d == base[0]) {
        base[0] = (base[0] + 1) % 10;
    }
    let d1 = digito_cpf(&base);
    base.push(d1);
    let d2 = digito_cpf(&base);
    base.push(d2);
    validar(&base.iter().map(|d| d.to_string()).collect::<String>()).formatado
}

// Um CNPJ válido aleatório (numérico, matriz 0001)
pub fn gerar_cnpj() -> String {
    let mut rng = rand::rng();
    let mut base: Vec<u32> = (0..8)
        .map(|_| rng.random_range(0..10))
        .chain([0, 0, 0, 1])
        .collect();
    let d1 = digito_cnpj(&base);
    base.push(d1);
    let d2 = digito_cnpj(&base);
    base.push(d2);
    validar(&base.iter().map(|d| d.to_string()).collect::<String>()).formatado
}
// #endregion

// #region Auxiliares
// Por que o documento é ou não válido (todos iguais é recusado mesmo com a conta certa)
fn motivo(ok: bool, limpo: &str, nome: &str) -> String {
    let iguais = limpo.chars().all(|c| Some(c) == limpo.chars().next());
    match (ok, iguais) {
        (true, _) => format!("{nome} válido"),
        (false, true) => format!("{nome} inválido: todos os dígitos são iguais"),
        (false, false) => format!("{nome} com dígitos verificadores errados"),
    }
}

// Tira pontuação e passa letras para maiúsculas
fn limpar(texto: &str) -> String {
    crate::compartilhado::texto::largura_normal(texto)
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

// CPF: 11 dígitos, não todos iguais, os dois verificadores certos
fn cpf_valido(cpf: &str) -> bool {
    let d: Vec<u32> = cpf.chars().filter_map(|c| c.to_digit(10)).collect();
    if d.len() != 11 || d.iter().all(|x| *x == d[0]) {
        return false;
    }
    digito_cpf(&d[..9]) == d[9] && digito_cpf(&d[..10]) == d[10]
}

// Dígito verificador do CPF sobre os dígitos dados (9 ou 10)
fn digito_cpf(digitos: &[u32]) -> u32 {
    let peso_inicial = digitos.len() as u32 + 1;
    let soma: u32 = digitos
        .iter()
        .enumerate()
        .map(|(i, d)| d * (peso_inicial - i as u32))
        .sum();
    let resto = (soma * 10) % 11;
    if resto == 10 { 0 } else { resto }
}

// CNPJ: 12 posições alfanuméricas + 2 dígitos, não todos iguais
fn cnpj_valido(cnpj: &str) -> bool {
    let valores: Vec<u32> = cnpj.chars().map(|c| c as u32 - 48).collect();
    let verificadores_numericos = cnpj[12..].chars().all(|c| c.is_ascii_digit());
    if valores.len() != 14 || !verificadores_numericos || valores.iter().all(|v| *v == valores[0]) {
        return false;
    }
    digito_cnpj(&valores[..12]) == valores[12] && digito_cnpj(&valores[..13]) == valores[13]
}

// Dígito verificador do CNPJ (pesos 2 a 9 da direita para a esquerda)
fn digito_cnpj(valores: &[u32]) -> u32 {
    let soma: u32 = valores
        .iter()
        .rev()
        .enumerate()
        .map(|(i, v)| v * (2 + (i as u32 % 8)))
        .sum();
    let resto = soma % 11;
    if resto < 2 { 0 } else { 11 - resto }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn valida_conhecidos() {
        assert!(validar("529.982.247-25").valido);
        assert!(!validar("529.982.247-24").valido);
        assert!(!validar("111.111.111-11").valido);
        assert!(validar("11.222.333/0001-81").valido);
        assert_eq!(validar("11222333000181").formatado, "11.222.333/0001-81");
        // O exemplo de CNPJ alfanumérico da Receita
        assert!(validar("12.ABC.345/01DE-35").valido);
        assert!(!validar("12345").valido);
    }

    #[test]
    fn gerados_sao_validos() {
        for _ in 0..100 {
            assert!(validar(&gerar_cpf()).valido);
            assert!(validar(&gerar_cnpj()).valido);
        }
        assert!(validar_lote("529.982.247-25\n\nabc").starts_with("✔ 529.982.247-25"));
    }

    #[test]
    fn digitos_iguais_tem_mensagem_propria() {
        assert_eq!(
            validar("111.111.111-11").motivo,
            "CPF inválido: todos os dígitos são iguais"
        );
        assert_eq!(
            validar("00.000.000/0000-00").motivo,
            "CNPJ inválido: todos os dígitos são iguais"
        );
        assert_eq!(
            validar("529.982.247-24").motivo,
            "CPF com dígitos verificadores errados"
        );
    }

    #[test]
    fn emoji_e_digitos_largos() {
        assert!(validar("５２９．９８２．２４７－２５").valido);
        let r = validar("🙂🙂");
        assert_eq!((r.valido, r.formatado.as_str()), (false, "🙂🙂"));
    }
}
// #endregion
