//! Código usado por mais de uma ferramenta.

pub mod armazenamento_local;
pub mod arquivo;
#[cfg(any(unix, windows))]
pub mod biblioteca;
pub mod arquivos;
/// Dobra de homóglifos e invisíveis para comparar nomes.
pub mod confusos;
pub mod avisos;
pub mod datas;
pub mod desenho;
pub mod erros;
pub mod estados;
pub mod janela;
pub mod memoria;
pub mod paleta;
pub mod realce;
pub mod rede;
pub mod teclas;
pub mod tema;
pub mod texto;
pub mod tls;
#[cfg(unix)]
pub mod sinais;
