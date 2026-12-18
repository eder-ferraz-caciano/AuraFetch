import { describe, expect, it } from 'vitest';
import { lerResposta } from './enviarRequisicao';

// Cria uma Response com o tipo de conteúdo dado.
const resposta = (corpo: BodyInit, tipo?: string) =>
    new Response(corpo, { status: 200, headers: tipo ? { 'content-type': tipo } : {} });

describe('lerResposta', () => {
    it('classifica JSON, HTML, texto, imagem e binário', async () => {
        expect((await lerResposta(resposta('{"a":1}', 'application/json'), 0)).type).toBe('json');
        expect((await lerResposta(resposta('{"a":1}', 'application/problem+json'), 0)).data).toEqual({ a: 1 });
        expect((await lerResposta(resposta('<p>', 'text/html; charset=utf-8'), 0)).type).toBe('html');
        expect((await lerResposta(resposta('oi', 'text/plain'), 0)).data).toBe('oi');
        const img = await lerResposta(resposta(new Uint8Array([1, 2, 3]), 'image/png'), 0);
        expect(img).toMatchObject({ type: 'image', size: 3 });
        expect(String(img.data).startsWith('data:image/png;base64,')).toBe(true);
        expect((await lerResposta(resposta(new Uint8Array([0]), 'application/zip'), 0)).type).toBe('binary');
    });

    it('sem content-type tenta JSON e cai para texto', async () => {
        expect((await lerResposta(resposta('[1]'), 0)).type).toBe('json');
        expect((await lerResposta(resposta(''), 0)).data).toBe('(Sem corpo / Resposta vazia)');
    });
});
