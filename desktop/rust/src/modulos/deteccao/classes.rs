//! As 80 classes do COCO (a ordem do modelo) com o nome em português, e os grupos do filtro.

// #region Tabela
/// Os nomes das classes, na ordem das saídas do modelo.
pub const NOMES: [&str; 80] = [
    "pessoa",
    "bicicleta",
    "carro",
    "moto",
    "avião",
    "ônibus",
    "trem",
    "caminhão",
    "barco",
    "semáforo",
    "hidrante",
    "placa de pare",
    "parquímetro",
    "banco",
    "pássaro",
    "gato",
    "cachorro",
    "cavalo",
    "ovelha",
    "vaca",
    "elefante",
    "urso",
    "zebra",
    "girafa",
    "mochila",
    "guarda-chuva",
    "bolsa",
    "gravata",
    "mala",
    "frisbee",
    "esquis",
    "snowboard",
    "bola",
    "pipa",
    "taco de beisebol",
    "luva de beisebol",
    "skate",
    "prancha de surfe",
    "raquete",
    "garrafa",
    "taça",
    "copo",
    "garfo",
    "faca",
    "colher",
    "tigela",
    "banana",
    "maçã",
    "sanduíche",
    "laranja",
    "brócolis",
    "cenoura",
    "cachorro-quente",
    "pizza",
    "rosquinha",
    "bolo",
    "cadeira",
    "sofá",
    "vaso de planta",
    "cama",
    "mesa",
    "vaso sanitário",
    "TV",
    "notebook",
    "mouse",
    "controle remoto",
    "teclado",
    "celular",
    "micro-ondas",
    "forno",
    "torradeira",
    "pia",
    "geladeira",
    "livro",
    "relógio",
    "vaso",
    "tesoura",
    "ursinho",
    "secador",
    "escova de dentes",
];
// #endregion

// #region Grupos
/// Os grupos do filtro da tela.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grupo {
    Pessoa,
    Veiculo,
    Animal,
    Outro,
}

// O grupo de uma classe (bicicleta, carro, moto, ônibus e caminhão são veículos)
pub fn grupo(classe: usize) -> Grupo {
    match classe {
        0 => Grupo::Pessoa,
        1 | 2 | 3 | 5 | 7 => Grupo::Veiculo,
        14..=23 => Grupo::Animal,
        _ => Grupo::Outro,
    }
}

// O nome da classe (um índice fora da tabela vira "objeto N")
pub fn nome(classe: usize) -> String {
    NOMES
        .get(classe)
        .map_or_else(|| format!("objeto {classe}"), |n| n.to_string())
}

/// Quais grupos a tela quer ver.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Filtro {
    pub pessoas: bool,
    pub veiculos: bool,
    pub animais: bool,
    pub outros: bool,
}

impl Default for Filtro {
    // Pessoas, veículos e animais (os objetos da casa só fazem barulho numa câmera de rua)
    fn default() -> Self {
        Self {
            pessoas: true,
            veiculos: true,
            animais: true,
            outros: false,
        }
    }
}

impl Filtro {
    // Esta classe passa no filtro?
    pub fn aceita(&self, classe: usize) -> bool {
        match grupo(classe) {
            Grupo::Pessoa => self.pessoas,
            Grupo::Veiculo => self.veiculos,
            Grupo::Animal => self.animais,
            Grupo::Outro => self.outros,
        }
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // Os grupos e o filtro padrão (sem os objetos da casa)
    #[test]
    fn grupos_e_filtro() {
        assert_eq!(nome(0), "pessoa");
        assert_eq!(grupo(3), Grupo::Veiculo);
        assert_eq!(grupo(16), Grupo::Animal);
        let f = Filtro::default();
        assert!(f.aceita(0) && f.aceita(2) && f.aceita(16));
        assert!(!f.aceita(62));
        assert_eq!(nome(99), "objeto 99");
    }
}
// #endregion
