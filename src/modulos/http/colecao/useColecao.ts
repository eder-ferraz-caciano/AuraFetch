import { useCallback } from 'react';
import { v4 as uuidv4 } from 'uuid';
import { useHttp } from '../http.estado';
import {
    acharNo,
    adicionarFilho,
    alterarNo,
    acharWorkspace,
    copiarRequisicao,
    inserirDepois,
    moverNo,
    removerNo,
} from './arvore';
import { noRequisicao, noWebSocket, novaPasta, novoWorkspace, workspaceExemploCrud } from './fabricas';
import { ehColecaoPostman, importarColecaoPostman } from './importarPostman';
import { aplicarMudancasNaRequisicao } from '../requisicao/sincronizarUrl';
import { salvarArquivo } from '../../../compartilhado/salvarArquivo';
import { mensagemDeErro } from '../../../compartilhado/erro';
import type { CollectionNode, EnvVar, FolderConfig, HistoryEntry, RequestModel } from '../http.tipos';

// #region Limites
// Quantas entradas de histórico cada workspace guarda.
const MAX_HISTORICO = 50;
// #endregion

// Ações sobre a árvore da coleção (criar, renomear, mover, importar...).
export const useColecao = () => {
    const { colecao, setColecao, setGlobais, noAtivoId, selecionarNo, addLog } = useHttp();

    // #region Edição de nós
    // Altera um nó pelo id.
    const alterar = useCallback(
        (id: string, mudar: (no: CollectionNode) => CollectionNode) =>
            setColecao((atual) => alterarNo(atual, id, mudar)),
        [setColecao],
    );

    // Aplica mudanças na requisição mantendo URL, query e path params coerentes.
    const alterarRequisicao = useCallback(
        (id: string, mudancas: Partial<RequestModel>) =>
            alterar(id, (no) =>
                no.type === 'request' && no.request
                    ? {
                          ...no,
                          name: mudancas.name ?? no.name,
                          request: aplicarMudancasNaRequisicao(no.request, mudancas),
                      }
                    : no,
            ),
        [alterar],
    );

    // Altera a configuração herdável de uma pasta.
    const alterarPasta = useCallback(
        (id: string, mudancas: Partial<FolderConfig>) =>
            alterar(id, (no) =>
                no.type === 'folder'
                    ? {
                          ...no,
                          folderConfig: {
                              ...(no.folderConfig ?? { auth: { type: 'none' }, variables: [] }),
                              ...mudancas,
                          },
                      }
                    : no,
            ),
        [alterar],
    );

    // Abre ou fecha uma pasta/workspace na árvore.
    const alternarExpansao = useCallback(
        (id: string) => alterar(id, (no) => ({ ...no, expanded: !no.expanded })),
        [alterar],
    );

    // Renomeia qualquer nó (e o nome interno da requisição).
    const renomear = useCallback(
        (id: string, nome: string) => {
            const limpo = nome.trim();
            if (!limpo) return;
            alterar(id, (no) =>
                no.request ? { ...no, name: limpo, request: { ...no.request, name: limpo } } : { ...no, name: limpo },
            );
            addLog('info', `Renomeado para "${limpo}"`);
        },
        [alterar, addLog],
    );
    // #endregion

    // #region Criação
    // Acrescenta um filho e o seleciona.
    const criarFilho = useCallback(
        (paiId: string, filho: CollectionNode, mensagem: string) => {
            setColecao((atual) => adicionarFilho(atual, paiId, filho));
            selecionarNo(filho.id);
            addLog('success', mensagem);
        },
        [setColecao, selecionarNo, addLog],
    );

    // Nova requisição HTTP dentro da pasta/workspace.
    const adicionarRequisicao = useCallback(
        (paiId: string) => criarFilho(paiId, noRequisicao({ name: 'Nova Rota' }), 'Nova rota adicionada ao agrupador.'),
        [criarFilho],
    );

    // Nova conexão WebSocket dentro da pasta/workspace.
    const adicionarWebSocket = useCallback(
        (paiId: string) => criarFilho(paiId, noWebSocket(), 'Nova conexão WebSocket adicionada.'),
        [criarFilho],
    );

    // Nova pasta dentro da pasta/workspace.
    const adicionarPasta = useCallback(
        (paiId: string) => criarFilho(paiId, novaPasta(), 'Nova pasta criada'),
        [criarFilho],
    );

    // Novo workspace no fim da árvore.
    const adicionarWorkspace = useCallback(
        (nome: string) => {
            if (!nome.trim()) return;
            setColecao((atual) => [...atual, novoWorkspace(nome.trim())]);
        },
        [setColecao],
    );

    // Duplica uma requisição logo abaixo da original.
    const duplicar = useCallback(
        (id: string) => {
            const original = acharNo(colecao, id);
            if (!original?.request) return;
            const request = copiarRequisicao(original.request, uuidv4(), `${original.name} (Cópia)`);
            setColecao((atual) =>
                inserirDepois(atual, id, { id: request.id, name: request.name, type: 'request', request }),
            );
            selecionarNo(request.id);
            addLog('success', `Requisição clonada: ${request.name}`);
        },
        [colecao, setColecao, selecionarNo, addLog],
    );

    // Cria o workspace de exemplo com CRUD e login automático.
    const criarExemplo = useCallback(() => {
        const ws = workspaceExemploCrud();
        setColecao((atual) => [...atual, ws]);
        selecionarNo(ws.id);
        addLog('success', 'Nova Workspace de Exemplo criada com ambientes Prod/Dev e CRUD completo');
    }, [setColecao, selecionarNo, addLog]);
    // #endregion

    // #region Exclusão e movimentação
    // Exclui o nó e seus filhos.
    const excluir = useCallback(
        (id: string) => {
            const no = acharNo(colecao, id);
            setColecao((atual) => removerNo(atual, id));
            if (noAtivoId && no && acharNo([no], noAtivoId)) selecionarNo(null);
            addLog('warn', `Item deletado: ${no?.name ?? ''}`);
        },
        [colecao, noAtivoId, setColecao, selecionarNo, addLog],
    );

    // Move um nó por arrastar e soltar.
    const mover = useCallback(
        (origemId: string, alvoId: string | null, posicao: 'dentro' | 'antes' | 'depois') => {
            const nova = moverNo(colecao, origemId, alvoId, posicao);
            if (!nova) {
                if (alvoId && origemId !== alvoId)
                    addLog(
                        'error',
                        'Operação inválida: Não é possível mover uma pasta para dentro de si mesma ou de seus filhos.',
                    );
                return;
            }
            setColecao(nova);
            addLog('success', `Movido: ${acharNo(colecao, origemId)?.name} para ${alvoId ? 'nova posição' : 'Raiz'}`);
        },
        [colecao, setColecao, addLog],
    );
    // #endregion

    // #region Histórico
    // Registra uma execução no histórico do workspace da requisição.
    const registrarHistorico = useCallback(
        (requisicaoId: string, entrada: Omit<HistoryEntry, 'id' | 'requestId' | 'timestamp'>) =>
            setColecao((atual) => {
                const ws = acharWorkspace(atual, requisicaoId);
                if (!ws) return atual;
                const nova: HistoryEntry = {
                    ...entrada,
                    id: uuidv4(),
                    requestId: requisicaoId,
                    timestamp: new Date().toISOString(),
                };
                return alterarNo(atual, ws.id, (no) =>
                    no.workspaceConfig
                        ? {
                              ...no,
                              workspaceConfig: {
                                  ...no.workspaceConfig,
                                  history: [nova, ...no.workspaceConfig.history].slice(0, MAX_HISTORICO),
                              },
                          }
                        : no,
                );
            }),
        [setColecao],
    );
    // #endregion

    // #region Importar e exportar
    // Exporta toda a coleção e as globais em JSON.
    const exportar = useCallback(
        async (globais: EnvVar[]) => {
            try {
                const conteudo = JSON.stringify({ collection: colecao, globals: globais }, null, 2);
                const destino = await salvarArquivo(conteudo, 'aurafetch_workspace.json', 'application/json', {
                    nome: 'AuraFetch Workspace',
                    extensao: 'json',
                });
                if (destino === 'download') addLog('success', 'Workspace exportado (download iniciado).');
                else if (destino) addLog('success', `Workspace exportado com sucesso em: ${destino}`);
            } catch (erro) {
                addLog('error', `Falha ao exportar workspace: ${mensagemDeErro(erro)}`);
            }
        },
        [colecao, addLog],
    );

    // Importa um arquivo do AuraFetch (substitui tudo) ou uma coleção do Postman (vira workspace novo).
    const importar = useCallback(
        async (arquivo: File) => {
            try {
                const obj: unknown = JSON.parse(await arquivo.text());
                if (ehColecaoPostman(obj)) {
                    const { workspace, avisos } = importarColecaoPostman(obj);
                    setColecao((atual) => [...atual, workspace]);
                    selecionarNo(workspace.id);
                    addLog('success', `Coleção do Postman "${workspace.name}" importada.`);
                    avisos.forEach((aviso) => addLog('warn', aviso));
                    return;
                }
                const dados = obj as { collection?: unknown; globals?: unknown };
                const nos = Array.isArray(dados.collection) ? dados.collection : obj;
                if (
                    !Array.isArray(nos) ||
                    !nos.every((n) => typeof n?.id === 'string' && typeof n?.type === 'string')
                ) {
                    throw new Error('formato não reconhecido');
                }
                const confirmado = window.confirm(
                    `Importar "${arquivo.name}" vai substituir todas as coleções atuais. Exporte antes se quiser guardar. Continuar?`,
                );
                if (!confirmado) {
                    addLog('info', 'Importação cancelada.');
                    return;
                }
                setColecao(nos as CollectionNode[]);
                if (Array.isArray(dados.globals)) setGlobais(dados.globals as EnvVar[]);
                selecionarNo(null);
                addLog('success', `Importação de "${arquivo.name}" concluída.`);
            } catch (erro) {
                const mensagem = `O arquivo JSON é inválido (${mensagemDeErro(erro)}).`;
                addLog('error', mensagem);
                window.alert(mensagem);
            }
        },
        [setColecao, setGlobais, selecionarNo, addLog],
    );
    // #endregion

    return {
        alterar,
        alterarRequisicao,
        alterarPasta,
        alternarExpansao,
        renomear,
        adicionarRequisicao,
        adicionarWebSocket,
        adicionarPasta,
        adicionarWorkspace,
        duplicar,
        criarExemplo,
        excluir,
        mover,
        registrarHistorico,
        exportar,
        importar,
    };
};
