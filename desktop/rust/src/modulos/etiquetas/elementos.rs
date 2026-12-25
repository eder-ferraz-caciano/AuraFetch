//! O elemento de etiqueta comum às duas linguagens e o que se faz com ele sem saber a
//! linguagem: rótulo da lista e mover.

// #region Tipos
/// A linguagem da impressora.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Linguagem {
    Zpl,
    Dpl,
}

/// O que o elemento é.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Texto,
    Barras,
    Qr,
    Linha,
    Config,
    Desconhecido,
}

/// Um elemento da etiqueta (campos que não se aplicam ficam em 0 ou vazios).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Elemento {
    pub tipo: Tipo,
    pub bruto: String,
    pub x: i32,
    pub y: i32,
    pub dado: String,
    pub altura: i32,
    pub largura: i32,
    pub fonte: i32,
    pub rotacao: i32,
    pub modulo: i32,
    pub tipo_barras: String,
    pub chave: String,
    pub valor: String,
}

impl Elemento {
    // Um elemento vazio a partir do texto original
    pub fn novo(tipo: Tipo, bruto: &str) -> Self {
        Self {
            tipo,
            bruto: bruto.to_string(),
            x: 0,
            y: 0,
            dado: String::new(),
            altura: 0,
            largura: 0,
            fonte: 0,
            rotacao: 0,
            modulo: 0,
            tipo_barras: String::new(),
            chave: String::new(),
            valor: String::new(),
        }
    }

    // Tem posição (pode ser movido)
    pub fn posicionavel(&self) -> bool {
        matches!(
            self.tipo,
            Tipo::Texto | Tipo::Barras | Tipo::Qr | Tipo::Linha
        )
    }
}
// #endregion

// #region Exibição
// O rótulo do elemento na lista
pub fn rotulo(e: &Elemento) -> String {
    let nome = match e.tipo {
        Tipo::Texto => "Texto",
        Tipo::Barras => "Barras",
        Tipo::Qr => "QR Code",
        Tipo::Linha => "Linha",
        Tipo::Config => return rotulo_config(e),
        Tipo::Desconhecido => return format!("? {}", resumir(e.bruto.trim(), 30)),
    };
    let dado = if e.dado.is_empty() {
        String::new()
    } else {
        format!(": {}", resumir(&e.dado, 25))
    };
    format!("{nome}{dado}  ({}, {})", e.x, e.y)
}

// O rótulo de um comando de configuração
fn rotulo_config(e: &Elemento) -> String {
    match e.chave.as_str() {
        "PW" => format!("Largura: {} dots", e.valor),
        "LL" | "H" => format!("Altura: {} dots", e.valor),
        "c" => format!("Largura: {} pol", e.valor),
        "D" => format!("Densidade: {}", e.valor),
        // Nomes que um leigo entende, com o comando entre parênteses
        "CI" if e.valor == "28" => "Codificação UTF-8, com acentos (^CI28)".into(),
        "CI" => format!("Codificação de caracteres (^CI{})", e.valor),
        "PR" => format!("Velocidade de impressão (^PR{})", e.valor),
        "MD" => format!("Escuridão da impressão (^MD{})", e.valor),
        "LH" => format!("Origem da etiqueta (^LH{})", e.valor),
        "PQ" => format!("Quantidade de cópias (^PQ{})", e.valor),
        "STX" => "Início".into(),
        "ETX" => "Fim".into(),
        outro => format!("Configuração ({outro}{})", e.valor),
    }
}

// Corta o texto em `limite` caracteres
fn resumir(texto: &str, limite: usize) -> String {
    if texto.chars().count() > limite {
        format!("{}…", texto.chars().take(limite).collect::<String>())
    } else {
        texto.to_string()
    }
}
// #endregion

// #region Edição
// Move o elemento (sem deixar a posição negativa)
pub fn mover(e: &mut Elemento, dx: i32, dy: i32) {
    if e.posicionavel() {
        e.x = (e.x + dx).max(0);
        e.y = (e.y + dy).max(0);
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // O ^CI28 aparece com um nome que um leigo entende
    #[test]
    fn config_ci_legivel() {
        let l = crate::modulos::etiquetas::zpl::ler("^XA\n^CI28\n^XZ");
        let ci = l.iter().find(|e| e.chave == "CI").expect("CI");
        assert_eq!(rotulo(ci), "Codificação UTF-8, com acentos (^CI28)");
    }

    #[test]
    fn move_e_rotula() {
        let mut e = Elemento::novo(Tipo::Texto, "");
        e.dado = "Olá".into();
        mover(&mut e, 10, -5);
        assert_eq!((e.x, e.y), (10, 0));
        assert_eq!(rotulo(&e), "Texto: Olá  (10, 0)");
        let mut c = Elemento::novo(Tipo::Config, "^PW812");
        c.chave = "PW".into();
        c.valor = "812".into();
        mover(&mut c, 5, 5);
        assert_eq!((c.x, rotulo(&c)), (0, "Largura: 812 dots".to_string()));
    }
}
// #endregion
