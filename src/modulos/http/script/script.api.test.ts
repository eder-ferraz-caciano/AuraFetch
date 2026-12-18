import { describe, expect, it } from 'vitest';
import { criarExpect, criarExpectChai, rodarCodigo, type MensagemDoWorker, type PonteDoScript } from './script.api';

// Ponte falsa que guarda as mensagens e responde fetch com JSON fixo.
const ponteFalsa = () => {
    const mensagens: MensagemDoWorker[] = [];
    const ponte: PonteDoScript = {
        enviar: (m) => mensagens.push(m),
        buscar: async (url) => ({
            status: 200,
            statusText: 'OK',
            headers: { 'content-type': 'application/json' },
            body: JSON.stringify({ url, token: 't1' }),
            time: 1,
        }),
    };
    return { mensagens, ponte };
};

const resposta = {
    status: 201,
    statusText: 'Created',
    headers: { 'x-id': '9' },
    body: '{"id":9,"tags":["a"]}',
    time: 12,
};

describe('script.api', () => {
    it('mantém o contrato setEnv / setVar / log e recusa nulo', async () => {
        const { mensagens, ponte } = ponteFalsa();
        await rodarCodigo(
            `const r = await fetch("/login"); const d = await r.json();
             aurafetch.setEnv("token", d.token); aurafetch.setVar("n", 5); aurafetch.setEnv("x", null); aurafetch.log({ ok: true });`,
            {},
            undefined,
            ponte,
        );
        expect(mensagens).toContainEqual({ tipo: 'setEnv', chave: 'token', valor: 't1' });
        expect(mensagens).toContainEqual({ tipo: 'setVar', chave: 'n', valor: '5' });
        expect(mensagens.some((m) => m.tipo === 'log' && m.nivel === 'error' && m.mensagem.includes("'x'"))).toBe(true);
        expect(mensagens.some((m) => m.tipo === 'log' && m.mensagem.includes('"ok": true'))).toBe(true);
    });

    it('roda testes, inclusive assíncronos, sobre a resposta', async () => {
        const { ponte } = ponteFalsa();
        const testes = await rodarCodigo(
            `aurafetch.test("201", () => aurafetch.expect(aurafetch.response.status).toBe(201));
             aurafetch.test("corpo", async () => { const b = await aurafetch.response.json(); aurafetch.expect(b).toHaveProperty("id"); });
             aurafetch.test("falha", () => aurafetch.expect(1).toBe(2));`,
            {},
            resposta,
            ponte,
        );
        expect(testes.map((t) => [t.nome, t.passou])).toEqual([
            ['201', true],
            ['corpo', true],
            ['falha', false],
        ]);
        expect(testes[2].erro).toContain('esperava 1 ser 2');
    });

    it('aceita scripts no estilo Postman (pm.*)', async () => {
        const { mensagens, ponte } = ponteFalsa();
        const testes = await rodarCodigo(
            `pm.test("status", () => pm.response.to.have.status(201));
             pm.test("chai", () => { pm.expect(pm.response.code).to.equal(201); pm.expect([1]).to.be.an("array"); pm.expect(true).to.be.true; pm.expect(1).to.not.equal(2); });
             pm.environment.set("id", 9);`,
            {},
            resposta,
            ponte,
        );
        expect(testes.every((t) => t.passou)).toBe(true);
        expect(mensagens).toContainEqual({ tipo: 'setEnv', chave: 'id', valor: '9' });
    });

    it('erro de sintaxe ou exceção sobe para quem chamou', async () => {
        const { ponte } = ponteFalsa();
        await expect(rodarCodigo('throw new Error("boom")', {}, undefined, ponte)).rejects.toThrow('boom');
    });

    it('asserções expect e chai', () => {
        expect(() => criarExpect('abc').toContain('b')).not.toThrow();
        expect(() => criarExpect([{ a: 1 }]).toContain({ a: 1 })).not.toThrow();
        expect(() => criarExpect({ a: { b: 1 } }).toHaveProperty('a.c')).toThrow();
        const chai = criarExpectChai({ a: 1 }) as { to: { have: { property: (k: string) => void } } };
        expect(() => chai.to.have.property('a')).not.toThrow();
    });
});
