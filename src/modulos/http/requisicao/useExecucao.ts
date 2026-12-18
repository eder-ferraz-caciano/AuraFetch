import { useCallback } from 'react';
import { useHttp } from '../http.estado';
import { useColecao } from '../colecao/useColecao';
import { useScripts } from '../script/useScripts';
import { acharNo } from '../colecao/arvore';
import { ambienteAtivo } from '../ambiente/variaveis';
import { montarRequisicao, type RequisicaoMontada } from './montarRequisicao';
import { enviarRequisicao } from './enviarRequisicao';
import { mensagemDeErro } from '../../../compartilhado/erro';
import type { SavedResponse } from '../http.tipos';

// #region Resultado
// Resultado de uma execução (resposta, mesmo de erro, e a requisição montada).
export interface ResultadoExecucao {
    resposta: SavedResponse;
    montada: RequisicaoMontada | null;
}

// Espera o React aplicar as mudanças pendentes (ex.: variáveis gravadas por script).
export const aguardarEstado = () => new Promise<void>((ok) => setTimeout(ok, 0));
// #endregion

// Monta, envia, roda os testes e registra no histórico uma requisição da coleção.
export const useExecucao = () => {
    const { lerEstado, timeoutMs, addLog } = useHttp();
    const { registrarHistorico } = useColecao();
    const { rodar } = useScripts();

    // #region Execução
    // Executa a requisição `noId`; nunca lança: erros viram resposta com status 0.
    const executar = useCallback(
        async (noId: string, sinal: AbortSignal): Promise<ResultadoExecucao> => {
            const { colecao, globais } = lerEstado();
            const req = acharNo(colecao, noId)?.request;
            if (!req) throw new Error('Requisição não encontrada.');

            const ambiente = ambienteAtivo(colecao, noId);
            if (ambiente) addLog('info', `[Ambiente: ${ambiente.name}] resolvendo variaveis para o disparo...`);
            else
                addLog(
                    'warn',
                    '[Aviso] Nenhum Ambiente ativo no Workspace. Variaveis do ambiente nao serao resolvidas.',
                );

            let montada: RequisicaoMontada | null = null;
            let resposta: SavedResponse;
            const inicio = performance.now();
            try {
                montada = montarRequisicao(req, colecao, globais);
                addLog('info', `INICIANDO REQUISIÇÃO: ${montada.metodo} ${montada.url}`);
                addLog('log', `REQ OUT: Request Packet -> ${montada.url}`, {
                    Method: montada.metodo,
                    URL: montada.url,
                    Headers: montada.headers,
                    Body: montada.corpo.tipo === 'texto' ? montada.corpo.conteudo : montada.corpo.tipo,
                });
                resposta = await enviarRequisicao(montada, sinal, timeoutMs);
                addLog(
                    resposta.status >= 200 && resposta.status < 300 ? 'success' : 'warn',
                    `RES IN: HTTP ${resposta.status} ${resposta.statusText} [Tempo: ${resposta.time}ms]`,
                    {
                        Status: `${resposta.status} ${resposta.statusText}`.trim(),
                        Time: `${resposta.time}ms`,
                        Headers: resposta.headers,
                        Type: resposta.type,
                        Body:
                            resposta.type === 'image' || resposta.type === 'pdf' || resposta.type === 'binary'
                                ? '[Binary Content]'
                                : resposta.data,
                    },
                );
            } catch (erro) {
                const abortado = erro instanceof DOMException && erro.name === 'AbortError';
                const mensagem = mensagemDeErro(erro);
                resposta = {
                    status: 0,
                    statusText: abortado
                        ? 'Abortado'
                        : erro instanceof Error && erro.name !== 'Error'
                          ? erro.name
                          : 'Network Error',
                    data: mensagem,
                    time: Math.round(performance.now() - inicio),
                };
                addLog('error', `Falha no disparo. Erro: ${mensagem}`, {
                    Status: '0 Network Error',
                    Error: mensagem,
                    Note: 'Possível CORS, DNS, timeout, conexão recusada ou cancelamento manual.',
                });
            }

            if (req.testScript?.trim() && resposta.status !== 0) {
                try {
                    resposta.tests = await rodar(req.testScript, noId, resposta);
                    const falhas = resposta.tests.filter((t) => !t.passou).length;
                    addLog(
                        falhas ? 'warn' : 'success',
                        `Testes: ${resposta.tests.length - falhas}/${resposta.tests.length} passaram`,
                    );
                } catch (erro) {
                    resposta.tests = [{ nome: 'Script de testes', passou: false, erro: mensagemDeErro(erro) }];
                    addLog('error', `Falha no script de testes: ${mensagemDeErro(erro)}`);
                }
            }

            registrarHistorico(noId, {
                requestName: req.name,
                method: req.method,
                url: montada?.url ?? req.url,
                status: resposta.status,
            });
            return { resposta, montada };
        },
        [lerEstado, timeoutMs, addLog, registrarHistorico, rodar],
    );
    // #endregion

    return { executar };
};
