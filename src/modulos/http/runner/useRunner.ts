import { useCallback, useRef, useState } from 'react';
import { useExecucao, aguardarEstado } from '../requisicao/useExecucao';
import { useScripts } from '../script/useScripts';
import { listarRequisicoes } from '../colecao/arvore';
import { pastasAte, linhaFalhou, type LinhaRunner, type OpcoesRunner } from './runner';
import type { CollectionNode } from '../http.tipos';

// #region Execução em lote
// Espera um tempo, mas acorda antes se o usuário parar.
const esperar = (ms: number, sinal: AbortSignal) =>
    new Promise<void>((ok) => {
        if (ms <= 0 || sinal.aborted) return ok();
        const relogio = setTimeout(ok, ms);
        sinal.addEventListener('abort', () => {
            clearTimeout(relogio);
            ok();
        });
    });

// Roda em sequência todas as requisições HTTP de uma pasta ou workspace.
export const useRunner = (raiz: CollectionNode) => {
    const { executar } = useExecucao();
    const { rodarScriptDaPasta } = useScripts();
    const [linhas, setLinhas] = useState<LinhaRunner[]>([]);
    const [rodando, setRodando] = useState(false);
    const [atual, setAtual] = useState<string | null>(null);
    const controle = useRef<AbortController | null>(null);
    const requisicoes = listarRequisicoes(raiz);

    // Inicia a execução com as opções escolhidas.
    const iniciar = useCallback(
        async (opcoes: OpcoesRunner) => {
            const sinal = new AbortController();
            controle.current = sinal;
            setLinhas([]);
            setRodando(true);

            try {
                for (let iteracao = 1; iteracao <= opcoes.iteracoes && !sinal.signal.aborted; iteracao++) {
                    const scriptsRodados = new Set<string>();
                    for (const no of requisicoes) {
                        if (sinal.signal.aborted) break;
                        setAtual(no.id);

                        // Scripts das pastas do caminho, uma vez por iteração.
                        if (opcoes.rodarScriptsDasPastas) {
                            for (const pasta of pastasAte(raiz, no.id) ?? []) {
                                if (scriptsRodados.has(pasta.id)) continue;
                                scriptsRodados.add(pasta.id);
                                await rodarScriptDaPasta(pasta.id);
                                await aguardarEstado();
                            }
                        }

                        const { resposta, montada } = await executar(no.id, sinal.signal);
                        const linha: LinhaRunner = {
                            iteracao,
                            requisicaoId: no.id,
                            nome: no.name,
                            metodo: no.request?.method ?? 'GET',
                            url: montada?.url ?? no.request?.url ?? '',
                            status: resposta.status,
                            tempoMs: resposta.time,
                            testes: resposta.tests ?? [],
                            erro: resposta.status === 0 ? String(resposta.data) : undefined,
                        };
                        setLinhas((anteriores) => [...anteriores, linha]);
                        await aguardarEstado();

                        if (opcoes.pararNaFalha && linhaFalhou(linha)) {
                            sinal.abort();
                            break;
                        }
                        await esperar(opcoes.atrasoMs, sinal.signal);
                    }
                }
            } finally {
                setRodando(false);
                setAtual(null);
                controle.current = null;
            }
        },
        [raiz, requisicoes, executar, rodarScriptDaPasta],
    );

    // Para a execução (a requisição em andamento é cancelada).
    const parar = useCallback(() => controle.current?.abort(), []);

    return { requisicoes, linhas, rodando, atual, iniciar, parar };
};
// #endregion
