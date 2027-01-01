//! O motor de inferência: o ONNX Runtime do sistema (`/usr/lib64/libonnxruntime.so.1`, do
//! pacote `onnxruntime`), aberto em tempo de execução. Atrás de um trait, para os testes do
//! trabalhador usarem um motor falso (lento ou rápido) sem modelo.

use std::path::Path;
use std::sync::OnceLock;

// #region Trait
/// Quem roda o modelo: recebe a entrada CHW `lado × lado` e devolve a saída crua.
pub trait Inferir: Send {
    fn lado(&self) -> u32;
    fn classes(&self) -> usize;
    fn rodar(&mut self, entrada: &[f32]) -> Result<Vec<f32>, String>;
}
// #endregion

// #region ONNX Runtime
/// A biblioteca do ONNX Runtime (a do sistema; `AURAFETCH_ONNXRUNTIME` troca). No Windows, a da
/// pasta de dados e sempre pelo caminho completo: a `onnxruntime.dll` do System32 é uma versão
/// antiga, do próprio Windows.
fn biblioteca() -> String {
    std::env::var("AURAFETCH_ONNXRUNTIME").unwrap_or_else(|_| {
        if cfg!(windows) {
            crate::modulos::http::armazenamento::pasta_dados()
                .map(|p| p.join("bibliotecas").join("onnxruntime.dll").display().to_string())
                .unwrap_or_default()
        } else {
            "libonnxruntime.so.1".into()
        }
    })
}

// Como instalar o ONNX Runtime neste sistema
fn como_instalar() -> String {
    if cfg!(windows) {
        format!(
            "O ONNX Runtime não está instalado. Baixe o onnxruntime-win-x64 (1.24 ou mais novo) de github.com/microsoft/onnxruntime/releases e copie a onnxruntime.dll para {}",
            biblioteca()
        )
    } else {
        "O ONNX Runtime não está instalado. Instale com: sudo dnf install onnxruntime".into()
    }
}

/// O ambiente do ONNX Runtime, criado uma vez.
static AMBIENTE: OnceLock<Result<ort::environment::Environment, String>> = OnceLock::new();

// O ambiente (carrega a biblioteca na primeira vez)
fn ambiente() -> Result<&'static ort::environment::Environment, String> {
    AMBIENTE
        .get_or_init(|| {
            // Sem o arquivo, a resposta é como instalar (o Windows só daria o código do erro)
            if cfg!(windows) && std::env::var("AURAFETCH_ONNXRUNTIME").is_err() && !Path::new(&biblioteca()).is_file() {
                return Err(como_instalar());
            }
            ort::init_from(biblioteca())
                .map_err(|e| match std::env::var("AURAFETCH_ONNXRUNTIME") {
                    // O caminho veio da variável: o problema é ele, não a instalação
                    Ok(caminho) => {
                        eprintln!("aurafetch[deteccao] ONNX Runtime em {caminho}: {e}");
                        format!(
                            "Não abri o ONNX Runtime em {caminho} (variável AURAFETCH_ONNXRUNTIME). Corrija o caminho ou remova a variável para usar o do sistema."
                        )
                    }
                    Err(_) => {
                        eprintln!("aurafetch[deteccao] ONNX Runtime do sistema: {e}");
                        // O arquivo está lá mas não serve: versão antiga ou dependência que falta
                        if cfg!(windows) {
                            format!("A onnxruntime.dll de {} não abriu: {e}. Use a versão 1.24 ou mais nova, de 64 bits.", biblioteca())
                        } else {
                            como_instalar()
                        }
                    }
                })?
                .with_name("AuraFetch")
                .build()
                .map_err(|e| format!("ONNX Runtime: {e}"))
        })
        .as_ref()
        .map_err(Clone::clone)
}

/// O modelo aberto numa sessão do ONNX Runtime.
pub struct Onnx {
    sessao: ort::session::Session,
    lado: u32,
    classes: usize,
}

// Abre o modelo com `threads` threads de inferência (a tela e o vídeo ficam com o resto)
pub fn abrir(arquivo: &Path, threads: usize) -> Result<Onnx, String> {
    let ambiente = ambiente()?;
    let erro = |e: ort::Error| format!("Modelo {}: {e}", arquivo.display());
    let sessao = ort::session::Session::builder(ambiente)
        .map_err(erro)?
        .with_optimization_level(ort::session::builder::GraphOptimizationLevel::Level3)
        .map_err(|e| format!("ONNX Runtime: {e}"))?
        .with_intra_threads(threads.max(1))
        .map_err(|e| format!("ONNX Runtime: {e}"))?
        .commit_from_file(arquivo)
        .map_err(erro)?;
    // A entrada [1, 3, lado, lado] e a saída [1, N, 5 + classes]
    let lado = sessao
        .inputs()
        .first()
        .and_then(|i| i.dtype().tensor_shape())
        .and_then(|s| s.last().copied())
        .filter(|l| *l > 0)
        .ok_or("O modelo não diz o tamanho da entrada (esperado [1, 3, lado, lado]).")?
        as u32;
    let classes = sessao
        .outputs()
        .first()
        .and_then(|o| o.dtype().tensor_shape())
        .and_then(|s| s.last().copied())
        .filter(|c| *c > 5)
        .map(|c| c as usize - 5)
        .ok_or("A saída do modelo não é a do YOLOX ([1, N, 5 + classes]).")?;
    Ok(Onnx {
        sessao,
        lado,
        classes,
    })
}

impl Inferir for Onnx {
    fn lado(&self) -> u32 {
        self.lado
    }

    fn classes(&self) -> usize {
        self.classes
    }

    // Roda uma imagem e devolve a saída crua em linhas de 5 + classes
    fn rodar(&mut self, entrada: &[f32]) -> Result<Vec<f32>, String> {
        let l = self.lado as usize;
        let tensor = ort::value::TensorRef::from_array_view(([1usize, 3, l, l], entrada))
            .map_err(|e| format!("Entrada do modelo: {e}"))?;
        let saidas = self
            .sessao
            .run(ort::inputs![tensor])
            .map_err(|e| format!("Inferência: {e}"))?;
        let (_, dados) = saidas[0]
            .try_extract_tensor::<f32>()
            .map_err(|e| format!("Saída do modelo: {e}"))?;
        Ok(dados.to_vec())
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    // A biblioteca do sistema carrega: sem modelo, o erro é do arquivo, não do ONNX Runtime
    #[test]
    fn onnxruntime_do_sistema_carrega() {
        let erro = match super::abrir(std::path::Path::new("/nao/existe.onnx"), 1) {
            Ok(_) => panic!("abriu um modelo que não existe"),
            Err(e) => e,
        };
        assert!(erro.starts_with("Modelo /nao/existe.onnx"), "{erro}");
    }
}
// #endregion
