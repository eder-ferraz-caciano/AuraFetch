import { useCallback } from 'react';
import { isTauri } from '@tauri-apps/api/core';
import { open as tauriOpen } from '@tauri-apps/plugin-dialog';
import { useHttp } from '../http.estado';
import { MAX_FILE_UPLOAD_BYTES, mensagemArquivoGrande } from '../../../compartilhado/rede';
import { mensagemDeErro } from '../../../compartilhado/erro';
import type { ArquivoEscolhido } from '../http.tipos';

// #region Escolha de arquivos
// Nome do arquivo a partir do caminho (Windows ou Unix).
const nomeDoCaminho = (caminho: string) => caminho.split(/[/\\]/).pop() || 'arquivo';

// Escolha de arquivos para upload: diálogo nativo no desktop, <input type=file> no navegador.
export const useArquivos = () => {
    const { addLog } = useHttp();

    // Abre o diálogo nativo (só desktop) e devolve o arquivo escolhido.
    const escolherNoDisco = useCallback(
        async (titulo: string): Promise<ArquivoEscolhido | null> => {
            if (!isTauri()) return null;
            try {
                const caminho = await tauriOpen({ multiple: false, title: titulo });
                if (typeof caminho !== 'string') return null;
                addLog('info', `Arquivo selecionado: ${caminho}`);
                return { name: nomeDoCaminho(caminho), path: caminho };
            } catch (erro) {
                addLog('error', `Erro ao selecionar arquivo: ${mensagemDeErro(erro)}`);
                return null;
            }
        },
        [addLog],
    );

    // Valida um arquivo escolhido no navegador; devolve null se passar do limite.
    const aceitarDoNavegador = useCallback(
        (arquivo: File | undefined): { info: ArquivoEscolhido; arquivo: File } | null => {
            if (!arquivo) return null;
            if (arquivo.size > MAX_FILE_UPLOAD_BYTES) {
                addLog('error', mensagemArquivoGrande(arquivo.name));
                return null;
            }
            return { info: { name: arquivo.name, path: `web::${arquivo.name}` }, arquivo };
        },
        [addLog],
    );

    return { escolherNoDisco, aceitarDoNavegador, ehDesktop: isTauri() };
};
// #endregion
