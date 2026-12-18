import { useCallback } from 'react';
import { v4 as uuidv4 } from 'uuid';
import { useHttp } from '../http.estado';
import { alterarNo, acharWorkspace, caminhoAte } from '../colecao/arvore';
import { aplicarVariaveis, criarBuscaDeVariavel } from './variaveis';
import type { CollectionNode, Environment, EnvVar } from '../http.tipos';

// Ações sobre os ambientes de um workspace e resolução de {{variáveis}}.
export const useAmbientes = () => {
    const { setColecao, setGlobais, addLog, lerEstado } = useHttp();

    // #region Alteração do workspace
    // Altera os ambientes do workspace indicado.
    const alterarAmbientes = useCallback(
        (
            wsId: string,
            mudar: (
                config: NonNullable<CollectionNode['workspaceConfig']>,
            ) => Partial<NonNullable<CollectionNode['workspaceConfig']>>,
        ) =>
            setColecao((atual) =>
                alterarNo(atual, wsId, (no) =>
                    no.type === 'workspace' && no.workspaceConfig
                        ? { ...no, workspaceConfig: { ...no.workspaceConfig, ...mudar(no.workspaceConfig) } }
                        : no,
                ),
            ),
        [setColecao],
    );

    // Ativa um ambiente (ou nenhum, com null).
    const ativarAmbiente = useCallback(
        (wsId: string, ambienteId: string | null) =>
            alterarAmbientes(wsId, () => ({ activeEnvironmentId: ambienteId })),
        [alterarAmbientes],
    );

    // Cria um ambiente vazio e devolve o id.
    const criarAmbiente = useCallback(
        (wsId: string): string => {
            const id = uuidv4();
            alterarAmbientes(wsId, (c) => ({
                environments: [...c.environments, { id, name: 'Novo Ambiente', variables: [] }],
            }));
            return id;
        },
        [alterarAmbientes],
    );

    // Exclui o ambiente e o desativa se estava ativo.
    const excluirAmbiente = useCallback(
        (wsId: string, ambienteId: string) =>
            alterarAmbientes(wsId, (c) => ({
                environments: c.environments.filter((e) => e.id !== ambienteId),
                activeEnvironmentId: c.activeEnvironmentId === ambienteId ? null : c.activeEnvironmentId,
            })),
        [alterarAmbientes],
    );

    // Altera nome ou variáveis de um ambiente.
    const alterarAmbiente = useCallback(
        (wsId: string, ambienteId: string, mudancas: Partial<Environment>) =>
            alterarAmbientes(wsId, (c) => ({
                environments: c.environments.map((e) => (e.id === ambienteId ? { ...e, ...mudancas } : e)),
            })),
        [alterarAmbientes],
    );
    // #endregion

    // #region Variáveis gravadas por scripts
    // Grava uma chave numa lista de variáveis (atualiza ou acrescenta).
    const gravarNaLista = (lista: EnvVar[], chave: string, valor: string): EnvVar[] =>
        lista.some((v) => v.key === chave)
            ? lista.map((v) => (v.key === chave ? { ...v, value: valor } : v))
            : [...lista, { id: uuidv4(), key: chave, value: valor }];

    // aurafetch.setEnv: grava no ambiente ativo; sem ambiente ativo, vira global.
    const gravarNoAmbiente = useCallback(
        (noId: string, chave: string, valor: string) => {
            const ws = acharWorkspace(lerEstado().colecao, noId);
            const ativo = ws?.workspaceConfig?.activeEnvironmentId;
            if (ws && ativo) {
                alterarAmbientes(ws.id, (c) => ({
                    environments: c.environments.map((e) =>
                        e.id === ativo ? { ...e, variables: gravarNaLista(e.variables, chave, valor) } : e,
                    ),
                }));
                addLog('success', `[aurafetch] Variavel de Ambiente '${chave}' salva (${valor.substring(0, 10)}...)`);
            } else {
                setGlobais((atuais) => gravarNaLista(atuais, chave, valor));
                addLog('success', `[aurafetch] Variavel Global '${chave}' salva`);
            }
        },
        [lerEstado, alterarAmbientes, setGlobais, addLog],
    );

    // aurafetch.setVar: grava na pasta indicada.
    const gravarNaPasta = useCallback(
        (pastaId: string, chave: string, valor: string) => {
            setColecao((atual) =>
                alterarNo(atual, pastaId, (no) =>
                    no.type === 'folder'
                        ? {
                              ...no,
                              folderConfig: {
                                  ...(no.folderConfig ?? { auth: { type: 'none' } }),
                                  variables: gravarNaLista(no.folderConfig?.variables ?? [], chave, valor),
                              },
                          }
                        : no,
                ),
            );
            addLog('success', `[aurafetch] Variavel da Pasta '${chave}' = ${valor.substring(0, 10)}...`);
        },
        [setColecao, addLog],
    );
    // #endregion

    // #region Resolução
    // Função que resolve {{variáveis}} no contexto de um nó.
    const resolvedorPara = useCallback(
        (noId: string) => {
            const { colecao, globais } = lerEstado();
            const buscar = criarBuscaDeVariavel(colecao, globais, noId);
            return (texto: string) => aplicarVariaveis(texto, buscar);
        },
        [lerEstado],
    );

    // Todas as variáveis visíveis para um nó (globais < ambiente < pastas), para os scripts.
    const variaveisVisiveis = useCallback(
        (noId: string): Record<string, string> => {
            const { colecao, globais } = lerEstado();
            const buscar = criarBuscaDeVariavel(colecao, globais, noId);
            const ws = acharWorkspace(colecao, noId);
            const chaves = new Set<string>(globais.map((g) => g.key));
            ws?.workspaceConfig?.environments.forEach((e) => e.variables.forEach((v) => chaves.add(v.key)));
            caminhoAte(colecao, noId)?.forEach((no) => no.folderConfig?.variables?.forEach((v) => chaves.add(v.key)));
            const mapa: Record<string, string> = {};
            chaves.forEach((chave) => {
                const valor = buscar(chave);
                if (valor !== undefined) mapa[chave] = valor;
            });
            return mapa;
        },
        [lerEstado],
    );
    // #endregion

    return {
        ativarAmbiente,
        criarAmbiente,
        excluirAmbiente,
        alterarAmbiente,
        gravarNoAmbiente,
        gravarNaPasta,
        resolvedorPara,
        variaveisVisiveis,
    };
};
