import { isTauri } from '@tauri-apps/api/core';
import { save as tauriSave } from '@tauri-apps/plugin-dialog';
import { writeFile as tauriWriteFile } from '@tauri-apps/plugin-fs';

// #region Salvar arquivo
// Dispara o download no navegador a partir de bytes ou texto.
const baixarNoNavegador = (conteudo: BlobPart, nome: string, mime: string) => {
    const url = URL.createObjectURL(new Blob([conteudo], { type: mime }));
    const link = document.createElement('a');
    link.href = url;
    link.download = nome;
    link.click();
    URL.revokeObjectURL(url);
};

// Salva bytes ou texto: diálogo "Salvar como" no desktop, download no navegador.
// Devolve o caminho salvo, "download" no navegador ou null se o usuário cancelou.
export const salvarArquivo = async (
    conteudo: Uint8Array<ArrayBuffer> | string,
    nome: string,
    mime: string,
    filtro: { nome: string; extensao: string },
): Promise<string | null> => {
    if (!isTauri()) {
        baixarNoNavegador(conteudo, nome, mime);
        return 'download';
    }
    const caminho = await tauriSave({
        filters: [{ name: filtro.nome, extensions: [filtro.extensao] }],
        defaultPath: nome,
    });
    if (!caminho) return null;
    const bytes = typeof conteudo === 'string' ? new TextEncoder().encode(conteudo) : conteudo;
    await tauriWriteFile(caminho, bytes);
    return caminho;
};
// #endregion
