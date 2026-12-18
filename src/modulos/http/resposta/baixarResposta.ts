import { salvarArquivo } from '../../../compartilhado/salvarArquivo';
import { dataUrlParaBytes } from '../../../compartilhado/base64';
import type { SavedResponse } from '../http.tipos';

// #region Extensões
// Extensão do arquivo a partir do tipo MIME.
const EXTENSAO_POR_MIME: Record<string, string> = {
    'image/png': 'png',
    'image/jpeg': 'jpg',
    'image/gif': 'gif',
    'image/webp': 'webp',
    'image/svg+xml': 'svg',
    'image/bmp': 'bmp',
    'image/tiff': 'tiff',
    'image/x-icon': 'ico',
    'image/avif': 'avif',
    'application/pdf': 'pdf',
    'application/json': 'json',
    'application/xml': 'xml',
    'text/xml': 'xml',
    'application/zip': 'zip',
    'application/gzip': 'gz',
    'application/x-gzip': 'gz',
    'application/x-tar': 'tar',
    'application/x-7z-compressed': '7z',
    'application/x-rar-compressed': 'rar',
    'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet': 'xlsx',
    'application/vnd.openxmlformats-officedocument.wordprocessingml.document': 'docx',
    'application/vnd.openxmlformats-officedocument.presentationml.presentation': 'pptx',
    'application/vnd.ms-excel': 'xls',
    'application/msword': 'doc',
    'application/vnd.ms-powerpoint': 'ppt',
    'text/html': 'html',
    'text/css': 'css',
    'text/javascript': 'js',
    'text/csv': 'csv',
    'text/plain': 'txt',
    'application/javascript': 'js',
    'application/wasm': 'wasm',
    'audio/mpeg': 'mp3',
    'audio/wav': 'wav',
    'audio/ogg': 'ogg',
    'video/mp4': 'mp4',
    'video/webm': 'webm',
    'font/woff': 'woff',
    'font/woff2': 'woff2',
    'font/ttf': 'ttf',
    'font/otf': 'otf',
};

// Extensão de reserva pelo tipo classificado.
const EXTENSAO_POR_TIPO: Record<string, string> = {
    json: 'json',
    image: 'png',
    pdf: 'pdf',
    html: 'html',
    binary: 'bin',
};
// #endregion

// #region Download
// Corpo da resposta como texto legível.
export const respostaComoTexto = (r: SavedResponse) =>
    typeof r.data === 'object' ? JSON.stringify(r.data, null, 2) : String(r.data);

// Salva o corpo da resposta com nome e extensão adequados.
export const baixarResposta = async (r: SavedResponse, nomeRequisicao: string): Promise<string | null> => {
    const mime = r.contentType?.split(';')[0].trim().toLowerCase() ?? '';
    const extensao = EXTENSAO_POR_MIME[mime] ?? EXTENSAO_POR_TIPO[r.type ?? ''] ?? 'txt';
    const nome = `response_${nomeRequisicao.replace(/[^a-z0-9]/gi, '_').toLowerCase()}.${extensao}`;
    const filtro = { nome: 'Arquivo de Resposta', extensao };

    if (typeof r.data === 'string' && r.data.startsWith('data:')) {
        const { mime: mimeDados, bytes } = dataUrlParaBytes(r.data);
        return salvarArquivo(bytes, nome, mimeDados, filtro);
    }
    return salvarArquivo(respostaComoTexto(r), nome, mime || 'text/plain', filtro);
};
// #endregion
