//! A lista de câmeras salvas: guardada sem a senha (o app antigo guardava a URL inteira
//! no localStorage, com a senha em texto puro).

use super::endereco::ler;

// #region Lista
/// Quantas câmeras a lista guarda.
pub const MAXIMO: usize = 30;

// Lê a lista guardada (uma por linha), ignorando linhas inválidas
pub fn ler_lista(texto: &str) -> Vec<String> {
    texto
        .lines()
        .map(str::trim)
        .filter(|l| ler(l).is_ok())
        .map(str::to_string)
        .collect()
}

// Põe o endereço (já sem a senha) no topo da lista, sem repetir
pub fn incluir(lista: &[String], url: &str) -> Result<Vec<String>, String> {
    let sem_senha = sem_senha(url)?;
    let mut nova = vec![sem_senha.clone()];
    nova.extend(lista.iter().filter(|u| **u != sem_senha).cloned());
    nova.truncate(MAXIMO);
    Ok(nova)
}

// Tira um endereço da lista
pub fn remover(lista: &[String], url: &str) -> Vec<String> {
    let alvo = sem_senha(url).unwrap_or_else(|_| url.to_string());
    lista.iter().filter(|u| **u != alvo).cloned().collect()
}

// A lista no formato guardado
pub fn gravar_lista(lista: &[String]) -> String {
    lista.join("\n")
}

// O endereço sem a senha (o usuário fica, para lembrar com quem entrar)
pub fn sem_senha(url: &str) -> Result<String, String> {
    let mut endereco = ler(url)?;
    endereco.senha.clear();
    Ok(endereco.completo())
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn guarda_sem_senha_e_sem_repetir() {
        let lista = incluir(&[], "rtsp://admin:segredo@10.0.0.2/s").unwrap();
        assert_eq!(lista, vec!["rtsp://admin@10.0.0.2:554/s"]);
        let lista = incluir(&lista, "rtsp://admin:outra@10.0.0.2:554/s").unwrap();
        assert_eq!(lista.len(), 1);
        assert!(remover(&lista, "rtsp://admin@10.0.0.2/s").is_empty());
        assert_eq!(ler_lista("rtsp://a/x\nlixo\n"), vec!["rtsp://a/x"]);
    }
}
// #endregion
