//! A navegação da tela do Diagram como num navegador: o lugar aberto (visão geral, uma
//! pasta ou um arquivo), o histórico com voltar e avançar e a trilha (raiz › pasta ›
//! arquivo). Cada item do histórico leva junto o que a tela guarda dele (o grafo desenhado,
//! com o zoom e a posição).

use crate::compartilhado::arquivos::pasta_de;

// #region Lugar
/// O que está aberto no diagrama.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Local {
    Geral,
    Pasta(String),
    Arquivo(String),
}

// A trilha até o lugar: (rótulo, lugar), da raiz até ele
pub fn trilha(local: &Local, projeto: &str) -> Vec<(String, Local)> {
    let mut itens = vec![(projeto.to_string(), Local::Geral)];
    let pasta = match local {
        Local::Geral => return itens,
        Local::Pasta(p) => p.as_str(),
        Local::Arquivo(a) => pasta_de(a),
    };
    if pasta != "." {
        itens.push((format!("{pasta}/"), Local::Pasta(pasta.to_string())));
    }
    if let Local::Arquivo(a) = local {
        itens.push((a.rsplit('/').next().unwrap_or(a).to_string(), local.clone()));
    }
    itens
}
// #endregion

// #region Histórico
/// O histórico: os lugares visitados, cada um com o que a tela guarda dele, e o atual.
#[derive(Debug)]
pub struct Historico<T> {
    itens: Vec<(Local, T)>,
    atual: usize,
}

impl<T> Default for Historico<T> {
    fn default() -> Self {
        Self {
            itens: Vec::new(),
            atual: 0,
        }
    }
}

impl<T> Historico<T> {
    // Começa de novo (projeto novo): devolve o que a tela guardava, para liberar
    pub fn limpar(&mut self) -> Vec<T> {
        self.atual = 0;
        self.itens.drain(..).map(|(_, t)| t).collect()
    }

    // Vai para um lugar novo: o "avançar" que existia some (e é devolvido para liberar)
    pub fn ir(&mut self, local: Local, guardado: T) -> Vec<T> {
        let descartados = if self.itens.is_empty() {
            Vec::new()
        } else {
            self.itens.drain(self.atual + 1..).map(|(_, t)| t).collect()
        };
        self.itens.push((local, guardado));
        self.atual = self.itens.len() - 1;
        descartados
    }

    // Volta um lugar (false: já está no primeiro)
    pub fn voltar(&mut self) -> bool {
        let pode = self.pode_voltar();
        if pode {
            self.atual -= 1;
        }
        pode
    }

    // Avança um lugar (false: já está no último)
    pub fn avancar(&mut self) -> bool {
        let pode = self.pode_avancar();
        if pode {
            self.atual += 1;
        }
        pode
    }

    // Pula para um lugar já visitado para trás (a trilha): o mais recente com esse lugar
    pub fn voltar_para(&mut self, local: &Local) -> bool {
        match self.itens[..self.atual]
            .iter()
            .rposition(|(l, _)| l == local)
        {
            Some(i) => {
                self.atual = i;
                true
            }
            None => false,
        }
    }

    pub fn pode_voltar(&self) -> bool {
        self.atual > 0
    }

    pub fn pode_avancar(&self) -> bool {
        self.atual + 1 < self.itens.len()
    }

    // O lugar atual e o que a tela guarda dele
    pub fn atual(&self) -> Option<&(Local, T)> {
        self.itens.get(self.atual)
    }

    pub fn atual_mut(&mut self) -> Option<&mut (Local, T)> {
        self.itens.get_mut(self.atual)
    }

    // Tudo o que a tela guarda (para esconder os grafos que não são o atual)
    pub fn guardados(&self) -> impl Iterator<Item = &T> {
        self.itens.iter().map(|(_, t)| t)
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn desce_tres_niveis_volta_e_avanca() {
        let mut h = Historico::default();
        h.ir(Local::Geral, 0);
        h.ir(Local::Pasta("src".into()), 1);
        h.ir(Local::Arquivo("src/a.rs".into()), 2);
        h.ir(Local::Arquivo("src/b.rs".into()), 3);
        assert!(h.voltar() && h.voltar() && h.voltar());
        assert_eq!(h.atual(), Some(&(Local::Geral, 0)));
        assert!(!h.voltar());
        assert!(h.avancar());
        assert_eq!(h.atual().map(|a| a.1), Some(1));
        // Ir para outro lugar descarta o avançar
        assert_eq!(h.ir(Local::Pasta("lib".into()), 4), vec![2, 3]);
        assert!(!h.pode_avancar());
        assert!(h.voltar_para(&Local::Geral));
        assert_eq!(h.atual().map(|a| a.1), Some(0));
        assert_eq!(h.limpar(), vec![0, 1, 4]);
    }

    #[test]
    fn trilha_da_raiz_ao_arquivo() {
        let t = trilha(&Local::Arquivo("src/forms/a.rs".into()), "app");
        let rotulos: Vec<&str> = t.iter().map(|(r, _)| r.as_str()).collect();
        assert_eq!(rotulos, ["app", "src/forms/", "a.rs"]);
        assert_eq!(trilha(&Local::Arquivo("x.rs".into()), "app").len(), 2);
    }
}
// #endregion
