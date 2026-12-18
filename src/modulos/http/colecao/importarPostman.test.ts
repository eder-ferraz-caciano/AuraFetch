import { describe, expect, it } from 'vitest';
import { ehColecaoPostman, importarColecaoPostman } from './importarPostman';

const colecao = {
    info: { name: 'Loja', schema: 'https://schema.getpostman.com/json/collection/v2.1.0/collection.json' },
    variable: [{ key: 'baseUrl', value: 'https://loja.test' }],
    auth: { type: 'bearer', bearer: [{ key: 'token', value: '{{tok}}' }] },
    item: [
        {
            name: 'Produtos',
            item: [
                {
                    name: 'Detalhe',
                    request: {
                        method: 'GET',
                        url: {
                            raw: '{{baseUrl}}/produtos/:id?ativo=1',
                            query: [{ key: 'ativo', value: '1' }],
                            variable: [{ key: 'id', value: '3' }],
                        },
                    },
                    event: [
                        { listen: 'test', script: { exec: ['pm.test("ok", () => pm.response.to.have.status(200));'] } },
                    ],
                },
                {
                    name: 'Criar',
                    request: { method: 'POST', url: '{{baseUrl}}/produtos', body: { mode: 'raw', raw: '{"n":1}' } },
                },
            ],
        },
    ],
};

describe('importarPostman', () => {
    it('detecta só coleções do Postman', () => {
        expect(ehColecaoPostman(colecao)).toBe(true);
        expect(ehColecaoPostman({ collection: [] })).toBe(false);
    });

    it('converte pastas, requisições, variáveis, auth e testes', () => {
        const { workspace, avisos } = importarColecaoPostman(colecao);
        expect(avisos).toEqual([]);
        expect(workspace.workspaceConfig?.environments[0].variables[0]).toMatchObject({
            key: 'baseUrl',
            value: 'https://loja.test',
        });
        const raiz = workspace.children![0];
        expect(raiz.folderConfig?.auth).toEqual({ type: 'bearer', token: '{{tok}}' });
        const [detalhe, criar] = raiz.children![0].children!;
        expect(detalhe.request?.params[0]).toMatchObject({ key: 'id', value: '3' });
        expect(detalhe.request?.queryParams[0]).toMatchObject({ key: 'ativo', value: '1' });
        expect(detalhe.request?.testScript).toContain('pm.test');
        expect(criar.request).toMatchObject({ method: 'POST', bodyType: 'json', body: '{"n":1}' });
    });
});
