import { describe, expect, it } from 'vitest';
import { aplicarPathParams, montarRequisicao, resolverAuth } from './montarRequisicao';
import { novaPasta, noRequisicao, novoWorkspace } from '../colecao/fabricas';
import type { CollectionNode, RequestModel } from '../http.tipos';

// Coloca a requisição numa pasta com auth bearer e header herdado.
const cenario = (dados: Partial<RequestModel>) => {
    const req = noRequisicao(dados);
    const pasta: CollectionNode = {
        ...novaPasta(),
        folderConfig: {
            auth: { type: 'bearer', token: '{{tok}}' },
            headers: [{ id: 'h', key: 'X-Pasta', value: '1', enabled: true }],
        },
        children: [req],
    };
    const ws = novoWorkspace('w');
    ws.children = [pasta];
    return { arvore: [ws], req: req.request! };
};
const globais = [
    { id: '1', key: 'base', value: 'https://api.test' },
    { id: '2', key: 'tok', value: 'abc' },
];

describe('montarRequisicao', () => {
    it('urlencoded troca o Content-Type JSON padrão', () => {
        const { arvore, req } = cenario({
            method: 'POST',
            url: 'https://a.b',
            bodyType: 'urlencoded',
            formData: [{ id: 'f', key: 'a', value: '1', type: 'text', enabled: true }],
        });
        const m = montarRequisicao(req, arvore, globais);
        const tipo = Object.entries(m.headers).filter(([k]) => k.toLowerCase() === 'content-type');
        expect(tipo).toEqual([['Content-Type', 'application/x-www-form-urlencoded']]);
    });

    it('resolve URL, path params, query sem duplicar e auth herdada', () => {
        const { arvore, req } = cenario({
            url: '{{base}}/users/:id?x=1',
            params: [{ id: 'p', key: 'id', value: '7', enabled: true }],
            queryParams: [{ id: 'q', key: 'x', value: '1', enabled: true }],
        });
        const m = montarRequisicao(req, arvore, globais);
        expect(m.url).toBe('https://api.test/users/7?x=1');
        expect(m.headers.Authorization).toBe('Bearer abc');
        expect(m.headers['X-Pasta']).toBe('1');
    });

    it('header da requisição sobrescreve o herdado sem diferenciar maiúsculas', () => {
        const { arvore, req } = cenario({
            url: 'https://a.b',
            headers: [{ id: 'x', key: 'x-pasta', value: '2', enabled: true }],
        });
        const m = montarRequisicao(req, arvore, globais);
        expect(m.headers['x-pasta']).toBe('2');
        expect(m.headers['X-Pasta']).toBeUndefined();
    });

    it('basic auth aceita acentos e api key vai para a query', () => {
        const { arvore, req } = cenario({
            url: 'https://a.b',
            auth: { type: 'basic', username: 'joão', password: 'ç' },
        });
        expect(montarRequisicao(req, arvore, globais).headers.Authorization).toBe(
            `Basic ${Buffer.from('joão:ç').toString('base64')}`,
        );
        const outro = cenario({
            url: 'https://a.b',
            auth: { type: 'apikey', apiKeyKey: 'k', apiKeyValue: 'v w', apiKeyIn: 'query' },
        });
        expect(montarRequisicao(outro.req, outro.arvore, globais).url).toBe('https://a.b?k=v%20w');
    });

    it('monta corpo JSON, urlencoded e erro claro em GraphQL inválido', () => {
        const json = cenario({ method: 'POST', url: 'https://a.b', headers: [], body: '{"t":"{{tok}}"}' });
        const m = montarRequisicao(json.req, json.arvore, globais);
        expect(m.corpo).toEqual({ tipo: 'texto', conteudo: '{"t":"abc"}', contentType: 'application/json' });
        expect(m.headers['Content-Type']).toBe('application/json');

        const form = cenario({
            method: 'POST',
            url: 'https://a.b',
            headers: [],
            bodyType: 'urlencoded',
            formData: [{ id: 'f', key: 'a', value: 'b c', type: 'text', enabled: true }],
        });
        expect(montarRequisicao(form.req, form.arvore, globais).corpo).toMatchObject({ conteudo: 'a=b+c' });

        const gql = cenario({
            method: 'POST',
            url: 'https://a.b',
            bodyType: 'graphql',
            graphqlQuery: '{ a }',
            graphqlVariables: '{x',
        });
        expect(() => montarRequisicao(gql.req, gql.arvore, globais)).toThrow('GraphQL');
    });

    it('GET não leva corpo', () => {
        const { arvore, req } = cenario({ url: 'https://a.b', body: '{"a":1}' });
        expect(montarRequisicao(req, arvore, globais).corpo.tipo).toBe('nenhum');
    });

    it('path param não troca prefixo de outro nome nem {{variável}}', () => {
        const p = [{ id: '1', key: 'id', value: '9', enabled: true }];
        expect(aplicarPathParams('/a/:id/:idx/{id}/{{id}}', p, (t) => t)).toBe('/a/9/:idx/9/{{id}}');
    });

    it('requisição sem auth própria e sem pasta configurada fica sem auth', () => {
        const req = noRequisicao();
        expect(resolverAuth([req], req.id)).toEqual({ type: 'none' });
    });
});
