import { useCallback } from 'react';
import { useHttp } from '../http.estado';
import { useAmbientes } from '../ambiente/useAmbientes';
import { acharNo, caminhoAte } from '../colecao/arvore';
import { executarScript } from './executarScript';
import { safeFetch } from '../../../compartilhado/rede';
import type { OpcoesFetchDoScript, RespostaDoScript } from './script.api';
import type { ResultadoTeste, SavedResponse } from '../http.tipos';

// #region Conversão da resposta
// Converte a resposta exibida no formato que o script recebe.
export const respostaParaScript = (r: SavedResponse): RespostaDoScript => ({
    status: r.status,
    statusText: r.statusText,
    headers: r.headers ?? {},
    body: typeof r.data === 'string' ? r.data : JSON.stringify(r.data),
    time: r.time,
});
// #endregion

// Roda scripts de pasta (pré-requisição) e de testes, isolados em Web Worker.
export const useScripts = () => {
    const { lerEstado, addLog } = useHttp();
    const { gravarNoAmbiente, gravarNaPasta, resolvedorPara, variaveisVisiveis } = useAmbientes();

    // #region Execução
    // Roda um código no contexto do nó; setVar grava na pasta mais próxima.
    const rodar = useCallback(
        async (codigo: string, noId: string, resposta?: SavedResponse): Promise<ResultadoTeste[]> => {
            const resolver = resolvedorPara(noId);
            const caminho = caminhoAte(lerEstado().colecao, noId) ?? [];
            const pasta = [...caminho].reverse().find((no) => no.type === 'folder');

            // fetch dentro do script: resolve {{variáveis}} e usa o fetch do Tauri (sem CORS).
            const buscar = async (url: string, opcoes: OpcoesFetchDoScript): Promise<RespostaDoScript> => {
                const urlFinal = resolver(url);
                const headers = Object.fromEntries(
                    Object.entries(opcoes.headers ?? {}).map(([k, v]) => [resolver(k), resolver(String(v))]),
                );
                const body = typeof opcoes.body === 'string' ? resolver(opcoes.body) : undefined;
                addLog('info', `[fetch] Chamada externa: ${urlFinal}`, {
                    method: opcoes.method ?? 'GET',
                    headers,
                    body,
                });
                const inicio = performance.now();
                const res = await safeFetch(urlFinal, { method: opcoes.method ?? 'GET', headers, body });
                const texto = await res.text();
                const respostaHeaders: Record<string, string> = {};
                res.headers.forEach((v, k) => (respostaHeaders[k] = v));
                let corpo: unknown = texto;
                try {
                    corpo = JSON.parse(texto);
                } catch {
                    // corpo não é JSON: mostra como texto
                }
                addLog(res.ok ? 'success' : 'warn', `[fetch] Resposta: ${res.status} ${res.statusText}`, corpo);
                return {
                    status: res.status,
                    statusText: res.statusText,
                    headers: respostaHeaders,
                    body: texto,
                    time: Math.round(performance.now() - inicio),
                };
            };

            return executarScript(codigo, {
                variaveis: variaveisVisiveis(noId),
                resposta: resposta ? respostaParaScript(resposta) : undefined,
                log: (nivel, mensagem) => addLog(nivel, mensagem),
                setEnv: (chave, valor) => gravarNoAmbiente(noId, chave, valor),
                setVar: (chave, valor) => {
                    if (pasta) gravarNaPasta(pasta.id, chave, valor);
                    else gravarNoAmbiente(noId, chave, valor);
                },
                buscar,
            });
        },
        [lerEstado, addLog, gravarNoAmbiente, gravarNaPasta, resolvedorPara, variaveisVisiveis],
    );

    // Roda o script de pré-requisição de uma pasta; devolve false se falhar.
    const rodarScriptDaPasta = useCallback(
        async (pastaId: string): Promise<boolean> => {
            const codigo = acharNo(lerEstado().colecao, pastaId)?.folderConfig?.setupScript;
            if (!codigo?.trim()) return true;
            addLog('info', 'Executando script da pasta...');
            try {
                await rodar(codigo, pastaId);
                addLog('success', 'Script finalizado. Variaveis injetadas com sucesso.');
                return true;
            } catch (erro) {
                addLog('error', `Falha no Script: ${erro instanceof Error ? erro.message : String(erro)}`);
                return false;
            }
        },
        [lerEstado, rodar, addLog],
    );
    // #endregion

    return { rodar, rodarScriptDaPasta };
};
