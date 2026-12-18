import { v4 as uuidv4 } from 'uuid';
import type { CollectionNode, RequestModel } from '../http.tipos';

// #region Requisições
// Requisição HTTP nova com os headers padrão de JSON.
export const novaRequisicao = (dados: Partial<RequestModel> = {}): RequestModel => ({
    id: uuidv4(),
    name: 'Nova Requisição',
    method: 'GET',
    url: '{{base_url}}/todos/1',
    auth: { type: 'inherit' },
    headers: [
        { id: uuidv4(), key: 'Content-Type', value: 'application/json', enabled: true },
        { id: uuidv4(), key: 'Accept', value: 'application/json', enabled: true },
    ],
    queryParams: [],
    params: [],
    body: '',
    bodyType: 'json',
    formData: [],
    binaryFile: null,
    ...dados,
});

// Nó de requisição HTTP para a árvore.
export const noRequisicao = (dados: Partial<RequestModel> = {}): CollectionNode => {
    const request = novaRequisicao(dados);
    return { id: request.id, name: request.name, type: 'request', request };
};

// Nó de conexão WebSocket para a árvore.
export const noWebSocket = (): CollectionNode =>
    noRequisicao({
        name: 'Conexão WebSocket',
        method: 'WS',
        url: 'wss://echo.websocket.org',
        bodyType: 'ws',
        wsMessages: [],
    });
// #endregion

// #region Pastas e workspaces
// Pasta vazia sem autenticação.
export const novaPasta = (nome = 'Nova Pasta'): CollectionNode => ({
    id: uuidv4(),
    name: nome,
    type: 'folder',
    expanded: true,
    children: [],
    folderConfig: { auth: { type: 'none' }, variables: [] },
});

// Workspace novo com um ambiente e uma pasta.
export const novoWorkspace = (nome: string): CollectionNode => ({
    id: uuidv4(),
    name: nome,
    type: 'workspace',
    expanded: true,
    workspaceConfig: {
        environments: [{ id: uuidv4(), name: 'Produção', variables: [] }],
        activeEnvironmentId: null,
        history: [],
    },
    children: [{ ...novaPasta(), expanded: false }],
});
// #endregion

// #region Exemplo CRUD
// Script de login usado no exemplo (mantém o contrato aurafetch.setEnv / log).
const SCRIPT_LOGIN_EXEMPLO = `// Exemplo prático de Login na API:
const res = await tauriFetch("{{base_url}}/auth/login", {
  method: "POST",
  headers: { "Content-Type": "application/json" },
  body: JSON.stringify({ email: "admin@empresa.com", password: "senha123" })
});
const data = await res.json();
aurafetch.setEnv("token_acesso", data.token);
aurafetch.log("Token renovado e salvo na pasta!");`;

// Testes de exemplo que rodam após a resposta.
const TESTES_EXEMPLO = `aurafetch.test("status 2xx", () => {
  aurafetch.expect(aurafetch.response.status).toBeLessThan(300);
});`;

// Workspace de exemplo com ambientes DEV/PROD, login automático e CRUD de usuários.
export const workspaceExemploCrud = (): CollectionNode => {
    const devId = uuidv4();
    const idParam = () => [{ id: uuidv4(), key: 'id', value: '1', enabled: true }];
    return {
        id: uuidv4(),
        name: 'Workspace de Exemplo (CRUD)',
        type: 'workspace',
        expanded: true,
        workspaceConfig: {
            activeEnvironmentId: devId,
            history: [],
            environments: [
                {
                    id: devId,
                    name: 'DEV (LocalHost)',
                    variables: [
                        { id: uuidv4(), key: 'base_url', value: 'http://127.0.0.1:3333' },
                        { id: uuidv4(), key: 'token_acesso', value: '' },
                    ],
                },
                {
                    id: uuidv4(),
                    name: 'PROD (Nuvem)',
                    variables: [
                        { id: uuidv4(), key: 'base_url', value: 'https://api.empresa.com.br' },
                        { id: uuidv4(), key: 'token_acesso', value: '' },
                    ],
                },
            ],
        },
        children: [
            {
                ...novaPasta('API (Módulo de Usuários)'),
                folderConfig: {
                    auth: { type: 'bearer', token: '{{token_acesso}}' },
                    variables: [],
                    setupScript: SCRIPT_LOGIN_EXEMPLO,
                },
                children: [
                    noRequisicao({ name: '1. Listar (GET)', url: '{{base_url}}/users', testScript: TESTES_EXEMPLO }),
                    noRequisicao({ name: '2. Exibir por ID (GET)', url: '{{base_url}}/users/:id', params: idParam() }),
                    noRequisicao({
                        name: '3. Salvar (POST)',
                        method: 'POST',
                        url: '{{base_url}}/users',
                        body: '{\n  "name": "João Silva",\n  "email": "joao@email.com",\n  "role": "admin"\n}',
                    }),
                    noRequisicao({
                        name: '4. Editar (PUT)',
                        method: 'PUT',
                        url: '{{base_url}}/users/:id',
                        params: idParam(),
                        body: '{\n  "role": "manager"\n}',
                    }),
                    noRequisicao({
                        name: '5. Deletar (DELETE)',
                        method: 'DELETE',
                        url: '{{base_url}}/users/:id',
                        params: idParam(),
                    }),
                ],
            },
        ],
    };
};
// #endregion
