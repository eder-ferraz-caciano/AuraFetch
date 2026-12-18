import { describe, expect, it } from 'vitest';
import { aplicarVariaveis, criarBuscaDeVariavel, variaveisPendentes } from './variaveis';
import { novaPasta, noRequisicao, novoWorkspace } from '../colecao/fabricas';
import type { CollectionNode } from '../http.tipos';

// Workspace com ambiente ativo, pasta com variável e globais.
const cenario = () => {
    const req = noRequisicao();
    const pasta: CollectionNode = {
        ...novaPasta(),
        folderConfig: { auth: { type: 'none' }, variables: [{ id: 'f', key: 'nivel', value: 'pasta' }] },
        children: [req],
    };
    const ws = novoWorkspace('w');
    ws.workspaceConfig!.environments = [
        {
            id: 'e',
            name: 'DEV',
            variables: [
                { id: 'a', key: 'base_url', value: 'http://{{host}}' },
                { id: 'b', key: 'nivel', value: 'ambiente' },
            ],
        },
    ];
    ws.workspaceConfig!.activeEnvironmentId = 'e';
    ws.children = [pasta];
    const globais = [
        { id: 'g', key: 'host', value: 'api.local' },
        { id: 'h', key: 'desligada', value: 'x', enabled: false },
    ];
    return { arvore: [ws], req, globais };
};

describe('variaveis', () => {
    it('pasta > ambiente > global, com variáveis aninhadas', () => {
        const { arvore, req, globais } = cenario();
        const buscar = criarBuscaDeVariavel(arvore, globais, req.id);
        expect(aplicarVariaveis('{{base_url}}/{{ nivel }}', buscar)).toBe('http://api.local/pasta');
    });

    it('mantém chaves desconhecidas e ignora variáveis desligadas', () => {
        const { arvore, req, globais } = cenario();
        const buscar = criarBuscaDeVariavel(arvore, globais, req.id);
        const texto = aplicarVariaveis('{{nada}}-{{desligada}}', buscar);
        expect(texto).toBe('{{nada}}-{{desligada}}');
        expect(variaveisPendentes(texto)).toEqual(['nada', 'desligada']);
    });

    it('não entra em laço com variável que aponta para si', () => {
        const buscar = (c: string) => (c === 'a' ? '{{a}}' : undefined);
        expect(aplicarVariaveis('{{a}}', buscar)).toBe('{{a}}');
    });
});
