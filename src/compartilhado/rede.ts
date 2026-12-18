import { isTauri } from '@tauri-apps/api/core';
import { fetch as tauriFetch } from '@tauri-apps/plugin-http';
import { readFile as tauriReadFile } from '@tauri-apps/plugin-fs';

// #region Requisições
// fetch do Tauri no desktop (sem CORS) ou fetch do navegador na versão web.
export const safeFetch = async (url: string, init?: RequestInit): Promise<Response> => {
    if (isTauri()) return tauriFetch(url, init);
    return fetch(url, init);
};
// #endregion

// #region Arquivos para upload
// Limite de upload, para não travar a interface lendo arquivos enormes.
export const MAX_FILE_UPLOAD_MB = 50;
export const MAX_FILE_UPLOAD_BYTES = MAX_FILE_UPLOAD_MB * 1024 * 1024;

// Mensagem padrão de arquivo acima do limite.
export const mensagemArquivoGrande = (nome: string, bytes?: number) =>
    `Arquivo "${nome}" excede o limite de ${MAX_FILE_UPLOAD_MB}MB` +
    (bytes
        ? ` (${(bytes / 1024 / 1024).toFixed(1)}MB). Reduza o tamanho do arquivo.`
        : '. Selecione um arquivo menor.');

// Lê um arquivo do disco (desktop) respeitando o limite de tamanho.
export const lerArquivoDoDisco = async (caminho: string, nome: string): Promise<Uint8Array<ArrayBuffer>> => {
    if (!isTauri()) {
        throw new Error('Upload de arquivo do disco só está disponível no aplicativo desktop.');
    }
    const bytes = await tauriReadFile(caminho);
    if (bytes.length > MAX_FILE_UPLOAD_BYTES) throw new Error(mensagemArquivoGrande(nome, bytes.length));
    return bytes as Uint8Array<ArrayBuffer>;
};

// Lê um arquivo escolhido no navegador ou no desktop.
export const lerArquivoEscolhido = async (
    arquivo: { name: string; path: string },
    webFile: File | undefined,
    dicaReescolha: string,
): Promise<Uint8Array<ArrayBuffer>> => {
    if (isTauri()) return lerArquivoDoDisco(arquivo.path, arquivo.name);
    if (!webFile) {
        throw new Error(`Arquivo "${arquivo.name}" precisa ser selecionado novamente. ${dicaReescolha}`);
    }
    if (webFile.size > MAX_FILE_UPLOAD_BYTES) throw new Error(mensagemArquivoGrande(webFile.name));
    return new Uint8Array(await webFile.arrayBuffer());
};
// #endregion
