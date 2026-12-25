//! Alertas: "pessoa na zona X". Uma pessoa precisa aparecer em quadros seguidos (histerese:
//! um quadro só pode ser ruído) e, depois de avisar, a mesma zona espera um tempo antes de
//! avisar de novo (o intervalo), para não virar uma notificação por quadro.

use super::classes::{self, Grupo};
use super::saida::Caixa;
use super::zonas::Zona;

// #region Tipos
/// Quantas detecções seguidas disparam o alerta.
pub const HISTERESE: u32 = 2;
/// Segundos entre dois alertas da mesma zona.
pub const INTERVALO: f64 = 60.0;
/// O nome da "zona" quando a câmera não tem nenhuma desenhada.
pub const IMAGEM_TODA: &str = "imagem toda";

/// Um alerta a mostrar: a zona, a classe e a caixa que disparou.
#[derive(Clone, Debug, PartialEq)]
pub struct Alerta {
    pub zona: String,
    pub classe: usize,
    pub confianca: f32,
    pub caixa: Caixa,
}

/// O estado de uma zona: quantas vezes seguidas teve pessoa e quando avisou por último.
#[derive(Clone, Debug, Default)]
struct Situacao {
    seguidas: u32,
    ultimo: Option<f64>,
}

/// Quem decide os alertas (uma por câmera aberta).
#[derive(Default)]
pub struct Vigia {
    situacoes: Vec<(String, Situacao)>,
}
// #endregion

// #region Decisão
impl Vigia {
    // Recebe as caixas de um quadro (no instante `agora`, em segundos) e devolve os alertas
    pub fn observar(
        &mut self,
        caixas: &[Caixa],
        zonas: &[Zona],
        largura: u32,
        altura: u32,
        agora: f64,
    ) -> Vec<Alerta> {
        let pessoas: Vec<&Caixa> = caixas
            .iter()
            .filter(|c| classes::grupo(c.classe) == Grupo::Pessoa)
            .collect();
        // Sem zonas desenhadas, a imagem toda é a zona
        let toda = [Zona {
            nome: IMAGEM_TODA.into(),
            pontos: vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        }];
        let zonas = if zonas.is_empty() { &toda[..] } else { zonas };
        let mut alertas = Vec::new();
        for zona in zonas {
            let melhor = pessoas
                .iter()
                .filter(|c| zona.tem(c, largura, altura))
                .max_by(|a, b| a.confianca.total_cmp(&b.confianca));
            let situacao = self.situacao(&zona.nome);
            let Some(caixa) = melhor else {
                situacao.seguidas = 0;
                continue;
            };
            situacao.seguidas += 1;
            let descansou = situacao.ultimo.is_none_or(|u| agora - u >= INTERVALO);
            if situacao.seguidas >= HISTERESE && descansou {
                situacao.ultimo = Some(agora);
                alertas.push(Alerta {
                    zona: zona.nome.clone(),
                    classe: caixa.classe,
                    confianca: caixa.confianca,
                    caixa: **caixa,
                });
            }
        }
        alertas
    }

    // O estado da zona (criado na primeira vez)
    fn situacao(&mut self, zona: &str) -> &mut Situacao {
        if let Some(i) = self.situacoes.iter().position(|(z, _)| z == zona) {
            return &mut self.situacoes[i].1;
        }
        self.situacoes.push((zona.to_string(), Situacao::default()));
        &mut self.situacoes.last_mut().expect("acabou de entrar").1
    }
}

// A frase do alerta: "Pessoa na zona Portão (87%)"
pub fn frase(alerta: &Alerta) -> String {
    let classe = classes::nome(alerta.classe);
    let mut nome = classe.chars();
    let classe = nome
        .next()
        .map(|c| c.to_uppercase().chain(nome).collect::<String>())
        .unwrap_or_default();
    let onde = if alerta.zona == IMAGEM_TODA {
        "na imagem".to_string()
    } else {
        // As zonas se chamam "Zona 1", "Zona 2": "na Zona 1", não "na zona Zona 1"
        if alerta.zona.to_lowercase().starts_with("zona") {
            format!("na {}", alerta.zona)
        } else {
            format!("na zona {}", alerta.zona)
        }
    };
    format!("{classe} {onde} ({:.0}%)", alerta.confianca * 100.0)
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // Uma pessoa com os pés no meio do quadro 100×100
    fn pessoa() -> Caixa {
        Caixa {
            classe: 0,
            confianca: 0.8,
            x1: 40.0,
            y1: 20.0,
            x2: 60.0,
            y2: 50.0,
        }
    }

    // Um quadro só não alerta; o segundo seguido sim; depois espera o intervalo
    #[test]
    fn histerese_e_intervalo() {
        let mut v = Vigia::default();
        let p = [pessoa()];
        assert!(v.observar(&p, &[], 100, 100, 0.0).is_empty());
        let a = v.observar(&p, &[], 100, 100, 0.2);
        assert_eq!(a.len(), 1);
        assert_eq!(frase(&a[0]), "Pessoa na imagem (80%)");
        assert!(v.observar(&p, &[], 100, 100, 10.0).is_empty());
        assert_eq!(v.observar(&p, &[], 100, 100, 61.0).len(), 1);
    }

    // Quadro sem pessoa zera a contagem; carro não alerta; fora da zona não alerta
    #[test]
    fn so_pessoa_e_so_na_zona() {
        let mut v = Vigia::default();
        let p = [pessoa()];
        v.observar(&p, &[], 100, 100, 0.0);
        v.observar(&[], &[], 100, 100, 0.1);
        assert!(v.observar(&p, &[], 100, 100, 0.2).is_empty());
        let carro = [Caixa {
            classe: 2,
            ..pessoa()
        }];
        let mut v = Vigia::default();
        v.observar(&carro, &[], 100, 100, 0.0);
        assert!(v.observar(&carro, &[], 100, 100, 0.1).is_empty());
        let portao = [Zona {
            nome: "Portão".into(),
            pontos: vec![(0.0, 0.8), (1.0, 0.8), (1.0, 1.0), (0.0, 1.0)],
        }];
        let mut v = Vigia::default();
        v.observar(&p, &portao, 100, 100, 0.0);
        assert!(v.observar(&p, &portao, 100, 100, 0.1).is_empty());
        let embaixo = [Caixa {
            y2: 90.0,
            ..pessoa()
        }];
        v.observar(&embaixo, &portao, 100, 100, 0.2);
        let a = v.observar(&embaixo, &portao, 100, 100, 0.3);
        assert_eq!(frase(&a[0]), "Pessoa na zona Portão (80%)");
        let mut b = a[0].clone();
        b.zona = "Zona 1".into();
        assert_eq!(frase(&b), "Pessoa na Zona 1 (80%)");
    }
}
// #endregion
