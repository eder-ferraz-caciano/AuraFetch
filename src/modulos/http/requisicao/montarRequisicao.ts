import { caminhoAte } from '../colecao/arvore';
import { aplicarVariaveis, criarBuscaDeVariavel } from '../ambiente/variaveis';
import { textoParaBase64 } from '../../../compartilhado/base64';
import {
    METODOS_COM_CORPO,
    type ArquivoEscolhido,
    type AuthConfig,
    type CollectionNode,
    type EnvVar,
    type HttpMethod,
    type RequestHeader,
    type RequestModel,
} from '../http.tipos';

// #region Tipos do resultado
// Campo de form-data já com as variáveis resolvidas.
export type CampoFormMontado =
    | { tipo: 'texto'; chave: string; valor: string }
    | { tipo: 'arquivo'; chave: string; arquivo: ArquivoEscolhido; webFile?: File };

// Corpo descrito de forma neutra; quem envia transforma em bytes.
export type CorpoMontado =
    | { tipo: 'nenhum' }
    | { tipo: 'texto'; conteudo: string; contentType: string }
    | { tipo: 'form-data'; campos: CampoFormMontado[] }
    | { tipo: 'binario'; arquivo: ArquivoEscolhido; webFile?: File };

// Requisição pronta para envio ou para gerar snippet.
export interface RequisicaoMontada {
    metodo: HttpMethod;
    url: string;
    headers: Record<string, string>;
    corpo: CorpoMontado;
}
// #endregion

// #region Herança da árvore
// Autenticação efetiva: a da requisição ou, se "herdar", a da pasta mais próxima configurada.
export const resolverAuth = (colecao: CollectionNode[], noId: string): AuthConfig => {
    const caminho = caminhoAte(colecao, noId) ?? [];
    const alvo = caminho[caminho.length - 1];
    if (alvo?.type === 'request' && alvo.request && alvo.request.auth.type !== 'inherit') return alvo.request.auth;
    if (alvo?.type === 'folder' && alvo.folderConfig) return alvo.folderConfig.auth;

    const pastas = caminho.slice(0, -1).reverse();
    const herdada = pastas.find((no) => {
        const tipo = no.folderConfig?.auth.type;
        return tipo && tipo !== 'none' && tipo !== 'inherit';
    });
    return herdada?.folderConfig?.auth ?? { type: 'none' };
};

// Headers herdados das pastas, da raiz para o nó.
export const resolverHeadersHerdados = (colecao: CollectionNode[], noId: string): RequestHeader[] =>
    (caminhoAte(colecao, noId) ?? []).slice(0, -1).flatMap((no) => no.folderConfig?.headers ?? []);
// #endregion

// #region Auxiliares
// Grava um header substituindo outro de mesmo nome (sem diferenciar maiúsculas).
export const definirHeader = (headers: Record<string, string>, chave: string, valor: string) => {
    const existente = Object.keys(headers).find((k) => k.toLowerCase() === chave.toLowerCase());
    if (existente) delete headers[existente];
    headers[chave] = valor;
};

// Diz se já existe um header com esse nome.
export const temHeader = (headers: Record<string, string>, chave: string) =>
    Object.keys(headers).some((k) => k.toLowerCase() === chave.toLowerCase());

// Escapa texto para uso literal dentro de uma RegExp.
const escaparRegex = (texto: string) => texto.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

// Troca :chave e {chave} da URL pelo valor (sem tocar em {{variáveis}} nem em :chaveMaior).
export const aplicarPathParams = (url: string, params: RequestHeader[], resolver: (t: string) => string): string =>
    params
        .filter((p) => p.enabled && p.key.trim())
        .reduce((atual, p) => {
            const chave = escaparRegex(p.key.trim());
            const valor = encodeURIComponent(resolver(p.value.trim()));
            return atual
                .replace(new RegExp(`:${chave}(?=[/?#]|$)`, 'g'), valor)
                .replace(new RegExp(`(?<!\\{)\\{${chave}\\}(?!\\})`, 'g'), valor);
        }, url);
// #endregion

// #region Montagem
// Resolve variáveis, herança, auth, query e corpo de uma requisição.
export const montarRequisicao = (
    req: RequestModel,
    colecao: CollectionNode[],
    globais: EnvVar[],
): RequisicaoMontada => {
    const buscar = criarBuscaDeVariavel(colecao, globais, req.id);
    const resolver = (texto: string) => aplicarVariaveis(texto, buscar);

    // URL: base + path params + query (a lista de query é a fonte da verdade)
    const [base, queryDaUrl = ''] = req.url.split(/\?(.*)/s);
    let url = aplicarPathParams(resolver(base.trim()), req.params ?? [], resolver);
    const query = (req.queryParams ?? []).filter((q) => q.enabled && q.key.trim());
    const partes = query.length
        ? query.map((q) => `${encodeURIComponent(resolver(q.key.trim()))}=${encodeURIComponent(resolver(q.value))}`)
        : queryDaUrl
          ? [resolver(queryDaUrl)]
          : [];

    // Headers: herdados das pastas, depois os da requisição
    const headers: Record<string, string> = {};
    [...resolverHeadersHerdados(colecao, req.id), ...req.headers]
        .filter((h) => h.enabled && h.key.trim())
        .forEach((h) => definirHeader(headers, resolver(h.key.trim()), resolver(h.value.trim())));

    // Autenticação
    const auth = resolverAuth(colecao, req.id);
    if (auth.type === 'bearer' && auth.token) {
        definirHeader(headers, 'Authorization', `Bearer ${resolver(auth.token)}`);
    } else if (auth.type === 'oauth2' && auth.oauth2Config?.accessToken) {
        definirHeader(headers, 'Authorization', `Bearer ${resolver(auth.oauth2Config.accessToken)}`);
    } else if (auth.type === 'basic' && auth.username) {
        const credencial = textoParaBase64(`${resolver(auth.username)}:${resolver(auth.password ?? '')}`);
        definirHeader(headers, 'Authorization', `Basic ${credencial}`);
    } else if (auth.type === 'apikey' && auth.apiKeyKey && auth.apiKeyValue) {
        const chave = resolver(auth.apiKeyKey);
        const valor = resolver(auth.apiKeyValue);
        if (auth.apiKeyIn === 'query') partes.push(`${encodeURIComponent(chave)}=${encodeURIComponent(valor)}`);
        else definirHeader(headers, chave, valor);
    }

    if (partes.length) url += `?${partes.join('&')}`;

    return { metodo: req.method, url, headers, corpo: montarCorpo(req, headers, resolver) };
};

// Descreve o corpo conforme o tipo escolhido e completa o Content-Type quando falta.
const montarCorpo = (
    req: RequestModel,
    headers: Record<string, string>,
    resolver: (t: string) => string,
): CorpoMontado => {
    if (!METODOS_COM_CORPO.includes(req.method) || req.bodyType === 'none') return { tipo: 'nenhum' };

    const comTipo = (contentType: string): string => {
        if (!temHeader(headers, 'Content-Type')) headers['Content-Type'] = contentType;
        return contentType;
    };
    const camposAtivos = (req.formData ?? []).filter((f) => f.enabled && f.key.trim());

    switch (req.bodyType) {
        case 'json':
            if (!req.body) return { tipo: 'nenhum' };
            return { tipo: 'texto', conteudo: resolver(req.body), contentType: comTipo('application/json') };

        case 'graphql': {
            if (!req.graphqlQuery) return { tipo: 'nenhum' };
            let variables: unknown = {};
            const textoVars = req.graphqlVariables?.trim() ? resolver(req.graphqlVariables) : '';
            if (textoVars) {
                try {
                    variables = JSON.parse(textoVars);
                } catch {
                    throw new Error('As variáveis do GraphQL não são um JSON válido.');
                }
            }
            const conteudo = JSON.stringify({ query: resolver(req.graphqlQuery), variables });
            return { tipo: 'texto', conteudo, contentType: comTipo('application/json') };
        }

        case 'urlencoded': {
            // O Content-Type padrão (application/json) daria corpo vazio no servidor.
            const atual = Object.keys(headers).find((k) => k.toLowerCase() === 'content-type');
            if (atual && /json/i.test(headers[atual])) delete headers[atual];
            const params = new URLSearchParams();
            camposAtivos
                .filter((f) => f.type === 'text')
                .forEach((f) => params.append(resolver(f.key), resolver(f.value)));
            return {
                tipo: 'texto',
                conteudo: params.toString(),
                contentType: comTipo('application/x-www-form-urlencoded'),
            };
        }

        case 'form-data': {
            const existente = Object.keys(headers).find((k) => k.toLowerCase() === 'content-type');
            if (existente) delete headers[existente];
            const campos: CampoFormMontado[] = [];
            camposAtivos.forEach((f) => {
                if (f.type === 'text') campos.push({ tipo: 'texto', chave: resolver(f.key), valor: resolver(f.value) });
                else if (f.fileInfo)
                    campos.push({ tipo: 'arquivo', chave: resolver(f.key), arquivo: f.fileInfo, webFile: f.webFile });
            });
            return { tipo: 'form-data', campos };
        }

        case 'binary':
            if (!req.binaryFile) return { tipo: 'nenhum' };
            comTipo('application/octet-stream');
            return { tipo: 'binario', arquivo: req.binaryFile, webFile: req.webBinaryFile };

        default:
            return { tipo: 'nenhum' };
    }
};
// #endregion
