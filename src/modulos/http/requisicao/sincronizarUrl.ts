import { v4 as uuidv4 } from 'uuid';
import type { RequestHeader, RequestModel } from '../http.tipos';

// #region URL ⇄ query params
// Reescreve a parte de query da URL a partir da lista de query params.
export const queryParaUrl = (url: string, query: RequestHeader[]): string => {
    const base = url.split('?')[0];
    const partes = query.filter((q) => q.enabled && q.key.trim()).map((q) => `${q.key.trim()}=${q.value}`);
    return partes.length ? `${base}?${partes.join('&')}` : base;
};

// Lê a query da URL e devolve a lista, reaproveitando ids e mantendo as linhas desligadas.
export const urlParaQuery = (url: string, atuais: RequestHeader[]): RequestHeader[] => {
    const indice = url.indexOf('?');
    const desligadas = atuais.filter((q) => !q.enabled);
    if (indice === -1) return desligadas;

    const usados = new Set<string>();
    const ligadas = url
        .slice(indice + 1)
        .split('&')
        .filter((parte) => parte.length > 0)
        .map((parte) => {
            const [chave, ...resto] = parte.split('=');
            const valor = resto.join('=');
            const existente = atuais.find(
                (q) => q.enabled && q.key === chave && q.value === valor && !usados.has(q.id),
            );
            const id = existente?.id ?? uuidv4();
            usados.add(id);
            return { id, key: chave, value: valor, enabled: true };
        });
    return [...ligadas, ...desligadas];
};
// #endregion

// #region URL → path params
// Extrai :param e {param} da URL (ignora {{variáveis}} e a porta em host:8080).
export const urlParaPathParams = (url: string, atuais: RequestHeader[]): RequestHeader[] => {
    const caminho = url.split('?')[0].replace(/^[a-z][a-z0-9+.-]*:\/\/[^/]*/i, '');
    const chaves = [
        ...Array.from(caminho.matchAll(/(?:^|\/):([a-zA-Z0-9_-]+)(?=\/|$|#)/g), (m) => m[1]),
        ...Array.from(caminho.matchAll(/(?<!\{)\{([a-zA-Z0-9_-]+)\}(?!\})/g), (m) => m[1]),
    ];
    return [...new Set(chaves)].map((chave) => {
        const existente = atuais.find((p) => p.key === chave);
        return { id: existente?.id ?? uuidv4(), key: chave, value: existente?.value ?? '', enabled: true };
    });
};
// #endregion

// #region Aplicar mudanças na requisição
// Junta as mudanças e mantém URL, query e path params coerentes entre si.
export const aplicarMudancasNaRequisicao = (req: RequestModel, mudancas: Partial<RequestModel>): RequestModel => {
    const proxima = { ...req, ...mudancas };
    if (mudancas.url !== undefined) {
        proxima.queryParams = urlParaQuery(mudancas.url, proxima.queryParams ?? []);
        proxima.params = urlParaPathParams(mudancas.url, proxima.params ?? []);
    } else if (mudancas.queryParams !== undefined) {
        proxima.url = queryParaUrl(proxima.url, mudancas.queryParams);
    }
    return proxima;
};
// #endregion
