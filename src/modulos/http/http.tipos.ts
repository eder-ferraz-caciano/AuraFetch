// #region Métodos e autenticação
// Métodos HTTP aceitos; WS marca uma conexão WebSocket na árvore.
export type HttpMethod = 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE' | 'HEAD' | 'OPTIONS' | 'WS';

// Métodos que aparecem no seletor da barra de URL.
export const METODOS_HTTP: Exclude<HttpMethod, 'WS'>[] = ['GET', 'POST', 'PUT', 'PATCH', 'DELETE', 'HEAD', 'OPTIONS'];

// Métodos que levam corpo na requisição.
export const METODOS_COM_CORPO: HttpMethod[] = ['POST', 'PUT', 'PATCH', 'DELETE'];

export type AuthType = 'none' | 'bearer' | 'basic' | 'apikey' | 'inherit' | 'oauth2';

// Configuração do OAuth 2.0 (hoje só o access token é aplicado).
export interface OAuth2Config {
    clientId: string;
    clientSecret: string;
    accessTokenUrl: string;
    authUrl: string;
    scope: string;
    accessToken: string;
}

// Autenticação de uma requisição ou pasta.
export interface AuthConfig {
    type: AuthType;
    token?: string;
    username?: string;
    password?: string;
    apiKeyKey?: string;
    apiKeyValue?: string;
    apiKeyIn?: 'header' | 'query';
    oauth2Config?: OAuth2Config;
}
// #endregion

// #region Pares chave/valor e variáveis
// Linha de header, query ou path param.
export interface RequestHeader {
    id: string;
    key: string;
    value: string;
    enabled: boolean;
}

// Variável de ambiente, global ou de pasta.
export interface EnvVar {
    id: string;
    key: string;
    value: string;
    enabled?: boolean;
}

// Ambiente de um workspace (DEV, PROD...).
export interface Environment {
    id: string;
    name: string;
    variables: EnvVar[];
}
// #endregion

// #region Requisição
export type RequestBodyType = 'json' | 'form-data' | 'urlencoded' | 'binary' | 'none' | 'graphql' | 'ws';

// Arquivo escolhido para upload (caminho no desktop ou "web::nome" no navegador).
export interface ArquivoEscolhido {
    name: string;
    path: string;
}

// Campo de form-data ou x-www-form-urlencoded.
export interface FormDataField {
    id: string;
    key: string;
    value: string;
    type: 'text' | 'file';
    enabled: boolean;
    fileInfo?: ArquivoEscolhido;
    webFile?: File;
}

// Mensagem exibida no chat de WebSocket.
export interface WsMessage {
    id: string;
    type: 'sent' | 'received' | 'info' | 'error';
    text: string;
    timestamp: number;
}

// Requisição salva na coleção.
export interface RequestModel {
    id: string;
    name: string;
    method: HttpMethod;
    url: string;
    auth: AuthConfig;
    headers: RequestHeader[];
    queryParams: RequestHeader[];
    params: RequestHeader[];
    body: string;
    bodyType: RequestBodyType;
    formData: FormDataField[];
    graphqlQuery?: string;
    graphqlVariables?: string;
    testScript?: string;
    wsMessages?: WsMessage[];
    binaryFile?: ArquivoEscolhido | null;
    webBinaryFile?: File;
}
// #endregion

// #region Resposta
export type TipoResposta = 'json' | 'image' | 'pdf' | 'html' | 'text' | 'binary' | 'ws';

// Valor JSON genérico devolvido por uma API.
export type ValorJson = string | number | boolean | null | ValorJson[] | { [chave: string]: ValorJson };

// Resposta guardada para exibição (não vai para o localStorage).
export interface SavedResponse {
    status: number;
    statusText: string;
    data: ValorJson;
    time: number;
    size?: number;
    type?: TipoResposta;
    contentType?: string;
    headers?: Record<string, string>;
    tests?: ResultadoTeste[];
}

// Resultado de um aurafetch.test().
export interface ResultadoTeste {
    nome: string;
    passou: boolean;
    erro?: string;
}
// #endregion

// #region Árvore da coleção
// Configuração herdada pelos filhos de uma pasta.
export interface FolderConfig {
    auth: AuthConfig;
    variables?: EnvVar[];
    setupScript?: string;
    headers?: RequestHeader[];
}

// Configuração própria de um workspace.
export interface WorkspaceConfig {
    environments: Environment[];
    activeEnvironmentId: string | null;
    history: HistoryEntry[];
}

// Nó da árvore: workspace, pasta ou requisição.
export interface CollectionNode {
    id: string;
    name: string;
    type: 'folder' | 'request' | 'workspace';
    children?: CollectionNode[];
    request?: RequestModel;
    folderConfig?: FolderConfig;
    workspaceConfig?: WorkspaceConfig;
    expanded?: boolean;
}

// Formato antigo (antes da árvore de workspaces), usado só na migração.
export interface LegacyWorkspace {
    id: string;
    name: string;
    collection: CollectionNode[];
    environments: Environment[];
    activeEnvironmentId: string | null;
    history?: HistoryEntry[];
}

// Entrada do histórico de um workspace.
export interface HistoryEntry {
    id: string;
    requestId: string;
    requestName: string;
    method: HttpMethod;
    url: string;
    timestamp: string;
    status: number;
}
// #endregion

// #region Console
export type TipoLog = 'log' | 'error' | 'warn' | 'info' | 'success';

// Linha do console da requisição.
export interface LogEntry {
    id: string;
    timestamp: Date;
    type: TipoLog;
    message: string;
    data?: unknown;
}
// #endregion
