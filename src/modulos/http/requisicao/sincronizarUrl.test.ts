import { describe, expect, it } from 'vitest';
import { aplicarMudancasNaRequisicao, queryParaUrl, urlParaPathParams, urlParaQuery } from './sincronizarUrl';
import { novaRequisicao } from '../colecao/fabricas';

describe('sincronizarUrl', () => {
    it('URL vira lista de query mantendo linhas desligadas', () => {
        const desligada = { id: 'd', key: 'z', value: '1', enabled: false };
        const lista = urlParaQuery('http://a?x=1&y={{v}}', [desligada]);
        expect(lista.map((q) => `${q.key}=${q.value}`)).toEqual(['x=1', 'y={{v}}', 'z=1']);
    });

    it('lista de query vira URL', () => {
        expect(queryParaUrl('http://a?velho=1', [{ id: '1', key: 'n', value: '2', enabled: true }])).toBe(
            'http://a?n=2',
        );
    });

    it('extrai path params ignorando porta e {{variável}}', () => {
        expect(urlParaPathParams('http://host:8080/u/:id/{slug}/{{base}}', []).map((p) => p.key)).toEqual([
            'id',
            'slug',
        ]);
    });

    it('mudança de URL atualiza query e params', () => {
        const req = aplicarMudancasNaRequisicao(novaRequisicao(), { url: 'http://a/:id?q=1' });
        expect(req.queryParams[0].key).toBe('q');
        expect(req.params[0].key).toBe('id');
    });
});
