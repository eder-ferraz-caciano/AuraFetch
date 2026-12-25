//! Um modelo ONNX minúsculo, montado byte a byte (sem Python nem download), para testar a
//! detecção inteira sem o YOLOX: entrada `[1, 3, lado, lado]` e saída `[1, N, 85]` no formato
//! do YOLOX. Uma linha da saída tem objeto = média da entrada / 255: um quadro branco vira uma
//! pessoa com confiança 1 e um preto não vira nada. Assim se vê que o quadro passa pelo
//! preparo, pelo ONNX Runtime e pela decodificação.

use super::saida;

// #region Tipos
/// A caixa que o modelo devolve, na grade de passo 8: célula (`GX`, `GY`), 16 × 16 pixels.
pub const GX: u32 = 3;
pub const GY: u32 = 4;
/// Lado da caixa em pixels do modelo.
pub const LADO_CAIXA: f32 = 16.0;
// #endregion

// #region Modelo
// Os bytes do modelo para uma entrada de `lado` (múltiplo de 32)
pub fn modelo(lado: u32) -> Vec<u8> {
    let n = saida::linhas(lado);
    let largura = 85usize;
    let mut base = vec![0f32; n * largura];
    let mut mascara = vec![0f32; n * largura];
    let linha = (GY * (lado / 8) + GX) as usize;
    let v = &mut base[linha * largura..(linha + 1) * largura];
    // Centro no meio da célula, tamanho 2 × passo (exp(ln 2) × 8), classe 0 (pessoa)
    v[0] = 0.5;
    v[1] = 0.5;
    v[2] = (LADO_CAIXA / 8.0).ln();
    v[3] = (LADO_CAIXA / 8.0).ln();
    v[5] = 1.0;
    mascara[linha * largura + 4] = 1.0 / 255.0;
    let forma = [1, n as i64, largura as i64];
    let mut grafo = Vec::new();
    // media = ReduceMean(images) (todos os eixos, sem manter: escalar)
    no(
        &mut grafo,
        "ReduceMean",
        &["images"],
        "media",
        Some(("keepdims", 0)),
    );
    no(&mut grafo, "Mul", &["media", "mascara"], "objeto", None);
    no(&mut grafo, "Add", &["base", "objeto"], "output", None);
    campo_bytes(&mut grafo, 2, b"minusculo");
    campo_bytes(&mut grafo, 5, &tensor("base", &forma, &base));
    campo_bytes(&mut grafo, 5, &tensor("mascara", &forma, &mascara));
    let l = lado as i64;
    campo_bytes(&mut grafo, 11, &valor("images", &[1, 3, l, l]));
    campo_bytes(&mut grafo, 12, &valor("output", &forma));
    let mut m = Vec::new();
    campo_varint(&mut m, 1, 8); // ir_version
    campo_bytes(&mut m, 2, b"AuraFetch testes");
    campo_bytes(&mut m, 7, &grafo);
    let mut opset = Vec::new();
    campo_varint(&mut opset, 2, 13);
    campo_bytes(&mut m, 8, &opset);
    m
}

// Grava o modelo num arquivo
pub fn gravar(arquivo: &std::path::Path, lado: u32) -> std::io::Result<()> {
    if let Some(pai) = arquivo.parent() {
        std::fs::create_dir_all(pai)?;
    }
    std::fs::write(arquivo, modelo(lado))
}
// #endregion

// #region Protobuf
// Varint do protobuf
fn varint(b: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        b.push((v as u8) | 0x80);
        v >>= 7;
    }
    b.push(v as u8);
}

// Campo numérico (tipo 0)
fn campo_varint(b: &mut Vec<u8>, campo: u64, v: u64) {
    varint(b, campo << 3);
    varint(b, v);
}

// Campo com tamanho (tipo 2): texto, bytes ou mensagem
fn campo_bytes(b: &mut Vec<u8>, campo: u64, dados: &[u8]) {
    varint(b, (campo << 3) | 2);
    varint(b, dados.len() as u64);
    b.extend_from_slice(dados);
}

// NodeProto: entradas, saída, operação e um atributo inteiro opcional
fn no(
    grafo: &mut Vec<u8>,
    op: &str,
    entradas: &[&str],
    saida: &str,
    atributo: Option<(&str, i64)>,
) {
    let mut n = Vec::new();
    for e in entradas {
        campo_bytes(&mut n, 1, e.as_bytes());
    }
    campo_bytes(&mut n, 2, saida.as_bytes());
    campo_bytes(&mut n, 3, saida.as_bytes());
    campo_bytes(&mut n, 4, op.as_bytes());
    if let Some((nome, valor)) = atributo {
        let mut a = Vec::new();
        campo_bytes(&mut a, 1, nome.as_bytes());
        campo_varint(&mut a, 3, valor as u64);
        campo_varint(&mut a, 20, 2); // INT
        campo_bytes(&mut n, 5, &a);
    }
    campo_bytes(grafo, 1, &n);
}

// TensorProto float com os dados crus (little-endian)
fn tensor(nome: &str, forma: &[i64], dados: &[f32]) -> Vec<u8> {
    let mut t = Vec::new();
    for d in forma {
        campo_varint(&mut t, 1, *d as u64);
    }
    campo_varint(&mut t, 2, 1); // FLOAT
    campo_bytes(&mut t, 8, nome.as_bytes());
    let crus: Vec<u8> = dados.iter().flat_map(|f| f.to_le_bytes()).collect();
    campo_bytes(&mut t, 9, &crus);
    t
}

// ValueInfoProto de um tensor float com forma fixa
fn valor(nome: &str, forma: &[i64]) -> Vec<u8> {
    let mut formato = Vec::new();
    for d in forma {
        let mut dim = Vec::new();
        campo_varint(&mut dim, 1, *d as u64);
        campo_bytes(&mut formato, 1, &dim);
    }
    let mut tensor = Vec::new();
    campo_varint(&mut tensor, 1, 1); // FLOAT
    campo_bytes(&mut tensor, 2, &formato);
    let mut tipo = Vec::new();
    campo_bytes(&mut tipo, 1, &tensor);
    let mut v = Vec::new();
    campo_bytes(&mut v, 1, nome.as_bytes());
    campo_bytes(&mut v, 2, &tipo);
    v
}
// #endregion
