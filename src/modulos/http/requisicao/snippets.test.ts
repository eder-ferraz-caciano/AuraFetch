import { describe, expect, it } from 'vitest';
import { gerarSnippet } from './snippets';
import type { RequisicaoMontada } from './montarRequisicao';

const req: RequisicaoMontada = {
    metodo: 'POST',
    url: 'https://api.exemplo.com/dados',
    headers: { 'Content-Type': 'application/json', 'X-App-Token': "o'k" },
    corpo: { tipo: 'texto', conteudo: '{"a":"it\'s"}', contentType: 'application/json' },
};

describe('snippets', () => {
    it('cURL escapa aspas simples', () => {
        const curl = gerarSnippet(req, 'curl');
        expect(curl).toContain(`--header 'X-App-Token: o'\\''k'`);
        expect(curl).toContain(`--data '{"a":"it'\\''s"}'`);
    });

    it('fetch, axios e python', () => {
        expect(gerarSnippet(req, 'fetch')).toContain('fetch("https://api.exemplo.com/dados"');
        expect(gerarSnippet(req, 'axios')).toContain('method: "post"');
        expect(gerarSnippet(req, 'python')).toContain('requests.request(');
    });
});
