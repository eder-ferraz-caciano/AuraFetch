import { mensagemDeErro } from '../../../compartilhado/erro';
import type { MensagemDoWorker, MensagemParaWorker, OpcoesFetchDoScript, RespostaDoScript } from './script.api';
import type { ResultadoTeste, TipoLog } from '../http.tipos';

// #region Execução do script no worker
// Tempo máximo de um script antes de ser interrompido (evita laço infinito).
export const TEMPO_LIMITE_SCRIPT_MS = 30_000;

// O que a tela precisa fornecer para o script rodar.
export interface ContextoDoScript {
    variaveis: Record<string, string>;
    resposta?: RespostaDoScript;
    log: (nivel: TipoLog, mensagem: string) => void;
    setEnv: (chave: string, valor: string) => void;
    setVar: (chave: string, valor: string) => void;
    buscar: (url: string, opcoes: OpcoesFetchDoScript) => Promise<RespostaDoScript>;
    tempoLimiteMs?: number;
}

// Roda o código em um Web Worker e devolve os testes; rejeita em erro ou tempo esgotado.
export const executarScript = (codigo: string, contexto: ContextoDoScript): Promise<ResultadoTeste[]> =>
    new Promise((resolver, rejeitar) => {
        const worker = new Worker(new URL('./script.worker.ts', import.meta.url), { type: 'module' });
        const limite = contexto.tempoLimiteMs ?? TEMPO_LIMITE_SCRIPT_MS;

        const encerrar = () => {
            clearTimeout(relogio);
            worker.terminate();
        };
        const relogio = setTimeout(() => {
            encerrar();
            rejeitar(new Error(`Script interrompido: passou de ${limite / 1000}s.`));
        }, limite);

        const responder = (mensagem: MensagemParaWorker) => worker.postMessage(mensagem);

        worker.onerror = (evento) => {
            encerrar();
            rejeitar(new Error(evento.message || 'Erro ao carregar o script.'));
        };

        worker.onmessage = async (evento: MessageEvent<MensagemDoWorker>) => {
            const msg = evento.data;
            switch (msg.tipo) {
                case 'log':
                    contexto.log(msg.nivel, msg.mensagem);
                    break;
                case 'setEnv':
                    contexto.setEnv(msg.chave, msg.valor);
                    break;
                case 'setVar':
                    contexto.setVar(msg.chave, msg.valor);
                    break;
                case 'fetch':
                    try {
                        responder({
                            tipo: 'respostaFetch',
                            id: msg.id,
                            resposta: await contexto.buscar(msg.url, msg.opcoes),
                        });
                    } catch (erro) {
                        responder({ tipo: 'respostaFetch', id: msg.id, erro: mensagemDeErro(erro) });
                    }
                    break;
                case 'fim':
                    encerrar();
                    if (msg.erro) rejeitar(new Error(msg.erro));
                    else resolver(msg.testes);
                    break;
            }
        };

        responder({ tipo: 'iniciar', codigo, variaveis: contexto.variaveis, resposta: contexto.resposta });
    });
// #endregion
