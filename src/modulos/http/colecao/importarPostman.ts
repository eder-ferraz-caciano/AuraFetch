import { v4 as uuidv4 } from 'uuid';
import { novaPasta, novaRequisicao } from './fabricas';
import { urlParaPathParams } from '../requisicao/sincronizarUrl';
import {
    METODOS_HTTP,
    type AuthConfig,
    type CollectionNode,
    type FormDataField,
    type HttpMethod,
    type RequestModel,
} from '../http.tipos';

// #region Formato Postman v2.1 (só o que o importador lê)
interface PostmanChaveValor {
    key?: string;
    value?: string;
    disabled?: boolean;
    type?: string;
    src?: string | string[];
}

interface PostmanAuth {
    type?: string;
    bearer?: PostmanChaveValor[];
    basic?: PostmanChaveValor[];
    apikey?: PostmanChaveValor[];
    oauth2?: PostmanChaveValor[];
}

interface PostmanEvento {
    listen?: string;
    script?: { exec?: string | string[] };
}

interface PostmanUrl {
    raw?: string;
    query?: PostmanChaveValor[];
    variable?: PostmanChaveValor[];
}

interface PostmanRequisicao {
    method?: string;
    header?: PostmanChaveValor[];
    url?: string | PostmanUrl;
    auth?: PostmanAuth;
    body?: {
        mode?: string;
        raw?: string;
        urlencoded?: PostmanChaveValor[];
        formdata?: PostmanChaveValor[];
        graphql?: { query?: string; variables?: string };
    };
}

interface PostmanItem {
    name?: string;
    item?: PostmanItem[];
    request?: PostmanRequisicao | string;
    event?: PostmanEvento[];
    auth?: PostmanAuth;
}

export interface ColecaoPostman {
    info?: { name?: string; schema?: string };
    item?: PostmanItem[];
    variable?: PostmanChaveValor[];
    auth?: PostmanAuth;
    event?: PostmanEvento[];
}
// #endregion

// #region Detecção
// Diz se o JSON parece uma coleção do Postman (v2.0 ou v2.1).
export const ehColecaoPostman = (obj: unknown): obj is ColecaoPostman => {
    if (typeof obj !== 'object' || obj === null) return false;
    const info = (obj as ColecaoPostman).info;
    return (
        Array.isArray((obj as ColecaoPostman).item) &&
        typeof info?.schema === 'string' &&
        info.schema.includes('getpostman.com')
    );
};
// #endregion

// #region Conversão
// Valor de uma chave numa lista chave/valor do Postman.
const valorDe = (lista: PostmanChaveValor[] | undefined, chave: string) =>
    lista?.find((item) => item.key === chave)?.value ?? '';

// Junta as linhas de um script do Postman.
const textoDoScript = (eventos: PostmanEvento[] | undefined, tipo: 'prerequest' | 'test'): string => {
    const exec = eventos?.find((e) => e.listen === tipo)?.script?.exec;
    return (Array.isArray(exec) ? exec.join('\n') : (exec ?? '')).trim();
};

// Converte a autenticação do Postman.
const converterAuth = (auth: PostmanAuth | undefined, padrao: AuthConfig): AuthConfig => {
    switch (auth?.type) {
        case 'noauth':
            return { type: 'none' };
        case 'bearer':
            return { type: 'bearer', token: valorDe(auth.bearer, 'token') };
        case 'basic':
            return {
                type: 'basic',
                username: valorDe(auth.basic, 'username'),
                password: valorDe(auth.basic, 'password'),
            };
        case 'apikey':
            return {
                type: 'apikey',
                apiKeyKey: valorDe(auth.apikey, 'key'),
                apiKeyValue: valorDe(auth.apikey, 'value'),
                apiKeyIn: valorDe(auth.apikey, 'in') === 'query' ? 'query' : 'header',
            };
        case 'oauth2':
            return {
                type: 'oauth2',
                oauth2Config: {
                    accessToken: valorDe(auth.oauth2, 'accessToken'),
                    clientId: valorDe(auth.oauth2, 'clientId'),
                    clientSecret: valorDe(auth.oauth2, 'clientSecret'),
                    accessTokenUrl: valorDe(auth.oauth2, 'accessTokenUrl'),
                    authUrl: valorDe(auth.oauth2, 'authUrl'),
                    scope: valorDe(auth.oauth2, 'scope'),
                },
            };
        default:
            return padrao;
    }
};

// Converte linhas chave/valor em linhas do AuraFetch.
const linhas = (lista: PostmanChaveValor[] | undefined) =>
    (lista ?? []).map((item) => ({
        id: uuidv4(),
        key: item.key ?? '',
        value: item.value ?? '',
        enabled: !item.disabled,
    }));

// Converte uma requisição do Postman.
const converterRequisicao = (
    nome: string,
    pm: PostmanRequisicao,
    eventos: PostmanEvento[] | undefined,
    avisos: string[],
): RequestModel => {
    const url = typeof pm.url === 'string' ? pm.url : (pm.url?.raw ?? '');
    const metodo = (pm.method ?? 'GET').toUpperCase() as HttpMethod;
    const corpo = pm.body;
    const variaveisUrl = typeof pm.url === 'object' ? pm.url.variable : undefined;
    const params = urlParaPathParams(url, []).map((p) => ({ ...p, value: valorDe(variaveisUrl, p.key) }));

    const req = novaRequisicao({
        name: nome,
        method: METODOS_HTTP.includes(metodo as (typeof METODOS_HTTP)[number]) ? metodo : 'GET',
        url,
        auth: converterAuth(pm.auth, { type: 'inherit' }),
        headers: linhas(pm.header),
        queryParams: typeof pm.url === 'object' ? linhas(pm.url.query) : [],
        params,
        bodyType: 'none',
        testScript: textoDoScript(eventos, 'test') || undefined,
    });

    if (textoDoScript(eventos, 'prerequest')) {
        avisos.push(`"${nome}": o pre-request da requisição não foi importado (o AuraFetch roda scripts por pasta).`);
    }

    if (corpo?.mode === 'raw') {
        req.bodyType = 'json';
        req.body = corpo.raw ?? '';
    } else if (corpo?.mode === 'urlencoded' || corpo?.mode === 'formdata') {
        req.bodyType = corpo.mode === 'urlencoded' ? 'urlencoded' : 'form-data';
        req.formData = ((corpo.mode === 'urlencoded' ? corpo.urlencoded : corpo.formdata) ?? []).map(
            (campo): FormDataField => ({
                id: uuidv4(),
                key: campo.key ?? '',
                value: campo.value ?? '',
                enabled: !campo.disabled,
                type: campo.type === 'file' ? 'file' : 'text',
            }),
        );
        if (req.formData.some((c) => c.type === 'file'))
            avisos.push(`"${nome}": arquivos de form-data precisam ser escolhidos de novo.`);
    } else if (corpo?.mode === 'graphql') {
        req.bodyType = 'graphql';
        req.graphqlQuery = corpo.graphql?.query ?? '';
        req.graphqlVariables = corpo.graphql?.variables ?? '';
    }
    return req;
};

// Converte itens (pastas e requisições) recursivamente.
const converterItens = (itens: PostmanItem[], avisos: string[]): CollectionNode[] =>
    itens.map((item) => {
        const nome = item.name ?? 'Sem nome';
        if (Array.isArray(item.item)) {
            return {
                ...novaPasta(nome),
                expanded: true,
                folderConfig: {
                    auth: converterAuth(item.auth, { type: 'none' }),
                    variables: [],
                    setupScript: textoDoScript(item.event, 'prerequest') || undefined,
                },
                children: converterItens(item.item, avisos),
            };
        }
        const pm = typeof item.request === 'string' ? { url: item.request } : (item.request ?? {});
        const request = converterRequisicao(nome, pm, item.event, avisos);
        return { id: request.id, name: nome, type: 'request', request };
    });

// Converte uma coleção do Postman em um workspace do AuraFetch.
export const importarColecaoPostman = (pm: ColecaoPostman): { workspace: CollectionNode; avisos: string[] } => {
    const avisos: string[] = [];
    const nome = pm.info?.name || 'Coleção Postman';
    const ambienteId = uuidv4();
    const raiz: CollectionNode = {
        ...novaPasta(nome),
        folderConfig: {
            auth: converterAuth(pm.auth, { type: 'none' }),
            variables: [],
            setupScript: textoDoScript(pm.event, 'prerequest') || undefined,
        },
        children: converterItens(pm.item ?? [], avisos),
    };
    if (textoDoScript(pm.event, 'test')) avisos.push('Os testes no nível da coleção não foram importados.');

    return {
        avisos,
        workspace: {
            id: uuidv4(),
            name: nome,
            type: 'workspace',
            expanded: true,
            workspaceConfig: {
                activeEnvironmentId: ambienteId,
                history: [],
                environments: [{ id: ambienteId, name: 'Variáveis da coleção', variables: linhas(pm.variable) }],
            },
            children: [raiz],
        },
    };
};
// #endregion
