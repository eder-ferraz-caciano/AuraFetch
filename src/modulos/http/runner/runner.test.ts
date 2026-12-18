import { describe, expect, it } from 'vitest';
import { linhaFalhou, pastasAte, resumir, type LinhaRunner } from './runner';
import { novaPasta, noRequisicao, novoWorkspace } from '../colecao/fabricas';

// Linha com valores padrão para os testes.
const linha = (dados: Partial<LinhaRunner>): LinhaRunner => ({
    iteracao: 1,
    requisicaoId: 'r',
    nome: 'r',
    metodo: 'GET',
    url: 'u',
    status: 200,
    tempoMs: 10,
    testes: [],
    ...dados,
});

describe('runner', () => {
    it('falha por rede, status 4xx/5xx ou teste', () => {
        expect(linhaFalhou(linha({}))).toBe(false);
        expect(linhaFalhou(linha({ status: 0 }))).toBe(true);
        expect(linhaFalhou(linha({ status: 404 }))).toBe(true);
        expect(linhaFalhou(linha({ testes: [{ nome: 't', passou: false }] }))).toBe(true);
    });

    it('resume placar e tempo médio', () => {
        const r = resumir([
            linha({ tempoMs: 10, testes: [{ nome: 'a', passou: true }] }),
            linha({ status: 500, tempoMs: 30 }),
        ]);
        expect(r).toEqual({ total: 2, sucesso: 1, falhas: 1, testesPassaram: 1, testesTotal: 1, tempoMedioMs: 20 });
    });

    it('lista as pastas até a requisição, sem o workspace', () => {
        const req = noRequisicao();
        const interna = { ...novaPasta('interna'), children: [req] };
        const externa = { ...novaPasta('externa'), children: [interna] };
        const ws = { ...novoWorkspace('w'), children: [externa] };
        expect(pastasAte(ws, req.id)?.map((p) => p.name)).toEqual(['externa', 'interna']);
        expect(pastasAte(interna, req.id)?.map((p) => p.name)).toEqual(['interna']);
    });
});
