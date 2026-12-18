import { v4 as uuidv4 } from 'uuid';
import { novaRequisicao } from './fabricas';
import type { CollectionNode, Environment, EnvVar, LegacyWorkspace } from '../http.tipos';

// #region Chaves do localStorage
export const CHAVE_COLECAO = 'aurafetch_collection_v2';
export const CHAVE_GLOBAIS = 'aurafetch_globals';
const CHAVE_WORKSPACES_ANTIGOS = 'aurafetch_workspaces';
const CHAVE_COLECAO_ANTIGA = 'aurafetch_collection';
const CHAVE_ENVS_ANTIGOS = 'aurafetch_envs';
const CHAVE_ENV_ATIVO_ANTIGO = 'aurafetch_env_active';
// #endregion

// #region Coleção inicial
// Workspace de boas-vindas criado na primeira execução.
const colecaoInicial = (): CollectionNode[] => [
    {
        id: 'ws_default',
        name: 'Workspace Padrão',
        type: 'workspace',
        expanded: true,
        workspaceConfig: {
            environments: [
                {
                    id: 'env_dev',
                    name: 'Ambiente DEV',
                    variables: [{ id: uuidv4(), key: 'base_url', value: 'http://localhost:3000' }],
                },
                {
                    id: 'env_prod',
                    name: 'Ambiente PROD',
                    variables: [{ id: uuidv4(), key: 'base_url', value: 'https://api.myapp.com' }],
                },
            ],
            activeEnvironmentId: 'env_dev',
            history: [],
        },
        children: [
            {
                id: '1',
                name: 'Meu Servidor/Projeto',
                type: 'folder',
                expanded: true,
                folderConfig: { auth: { type: 'bearer', token: '{{token_acesso}}' }, variables: [] },
                children: [
                    {
                        id: '1a',
                        name: 'Listar Dados (Rota GET)',
                        type: 'request',
                        request: novaRequisicao({ id: '1a', name: 'Listar Dados (Rota GET)' }),
                    },
                ],
            },
        ],
    },
];
// #endregion

// #region Leitura com migração
// Lê JSON do localStorage; se estiver corrompido, apaga as chaves indicadas.
const lerJson = <T>(chave: string, limparEmErro: string[] = [chave]): T | null => {
    try {
        const texto = localStorage.getItem(chave);
        return texto ? (JSON.parse(texto) as T) : null;
    } catch {
        limparEmErro.forEach((c) => localStorage.removeItem(c));
        return null;
    }
};

// Carrega a coleção, migrando formatos antigos quando necessário.
export const carregarColecao = (): CollectionNode[] => {
    const atual = lerJson<CollectionNode[]>(CHAVE_COLECAO);
    if (Array.isArray(atual)) return atual;

    const workspaces = lerJson<LegacyWorkspace[]>(CHAVE_WORKSPACES_ANTIGOS);
    if (Array.isArray(workspaces)) {
        return workspaces.map((ws) => ({
            id: ws.id,
            name: ws.name,
            type: 'workspace',
            expanded: true,
            workspaceConfig: {
                environments: ws.environments || [],
                activeEnvironmentId: ws.activeEnvironmentId,
                history: ws.history || [],
            },
            children: ws.collection || [],
        }));
    }

    const limparAntigos = [CHAVE_COLECAO_ANTIGA, CHAVE_ENVS_ANTIGOS, CHAVE_ENV_ATIVO_ANTIGO];
    const antiga = lerJson<CollectionNode[]>(CHAVE_COLECAO_ANTIGA, limparAntigos);
    if (Array.isArray(antiga)) {
        return [
            {
                id: 'ws_default',
                name: 'Workspace Padrão',
                type: 'workspace',
                expanded: true,
                workspaceConfig: {
                    environments: lerJson<Environment[]>(CHAVE_ENVS_ANTIGOS) ?? [],
                    activeEnvironmentId: localStorage.getItem(CHAVE_ENV_ATIVO_ANTIGO),
                    history: [],
                },
                children: antiga,
            },
        ];
    }

    return colecaoInicial();
};

// Carrega as variáveis globais.
export const carregarGlobais = (): EnvVar[] => {
    const globais = lerJson<EnvVar[]>(CHAVE_GLOBAIS);
    return Array.isArray(globais) ? globais : [];
};
// #endregion

// #region Gravação
// Remove o que não pode ir para o localStorage (objetos File do navegador).
const semArquivosDoNavegador = (chave: string, valor: unknown) =>
    chave === 'webFile' || chave === 'webBinaryFile' ? undefined : valor;

// Grava coleção e globais; devolve false se o localStorage recusar (cota esgotada).
export const salvarEstado = (colecao: CollectionNode[], globais: EnvVar[]): boolean => {
    try {
        localStorage.setItem(CHAVE_COLECAO, JSON.stringify(colecao, semArquivosDoNavegador));
        localStorage.setItem(CHAVE_GLOBAIS, JSON.stringify(globais));
        return true;
    } catch {
        return false;
    }
};
// #endregion
