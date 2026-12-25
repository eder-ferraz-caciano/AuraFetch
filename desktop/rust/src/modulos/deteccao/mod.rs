//! Detecção de objetos 100% local sobre o vídeo RTSP: nenhum quadro sai da máquina.
//!
//! O caminho: a torneira de quadros (`rtsp::quadros`) guarda o último quadro do player; o
//! trabalhador, numa thread própria, pega o mais novo (os que chegaram enquanto ele pensava
//! ficam para trás), separa as lentes (a câmera dupla 1920×2160 são duas de 1920×1080),
//! prepara cada uma (`preparo`), roda o modelo ONNX (`motor`, ONNX Runtime do sistema) e
//! decodifica as caixas (`saida`). A tela lê o resultado, desenha as caixas e as zonas, e os
//! alertas (`alertas`) gravam o evento com miniatura (`eventos`) na pasta de dados.

pub mod alertas;
pub mod classes;
pub mod cpu;
pub mod eventos;
pub mod modelo;
pub mod motor;
#[doc(hidden)]
pub mod onnx_teste;
pub mod preparo;
pub mod saida;
pub mod trabalhador;
pub mod zonas;
