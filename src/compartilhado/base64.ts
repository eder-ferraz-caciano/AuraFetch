// #region Conversões Base64
// Tamanho do bloco usado na conversão, para não estourar a pilha com arquivos grandes.
const BLOCO = 8192;

// Converte bytes em Base64 em blocos (O(n), seguro para arquivos grandes).
export const bytesParaBase64 = (bytes: Uint8Array | ArrayBuffer): string => {
    const dados = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
    let binario = '';
    for (let i = 0; i < dados.length; i += BLOCO) {
        binario += String.fromCharCode(...dados.subarray(i, i + BLOCO));
    }
    return btoa(binario);
};

// Converte Base64 de volta em bytes.
export const base64ParaBytes = (b64: string): Uint8Array<ArrayBuffer> => {
    const binario = atob(b64);
    const bytes = new Uint8Array(binario.length);
    for (let i = 0; i < binario.length; i++) bytes[i] = binario.charCodeAt(i);
    return bytes;
};

// Codifica texto (UTF-8) em Base64; btoa puro quebra com acentos.
export const textoParaBase64 = (texto: string): string => bytesParaBase64(new TextEncoder().encode(texto));

// Separa uma data URL em tipo MIME e bytes.
export const dataUrlParaBytes = (dataUrl: string): { mime: string; bytes: Uint8Array<ArrayBuffer> } => {
    const [cabecalho, b64 = ''] = dataUrl.split(',');
    const mime = cabecalho.split(':')[1]?.split(';')[0] || 'application/octet-stream';
    return { mime, bytes: base64ParaBytes(b64) };
};
// #endregion
