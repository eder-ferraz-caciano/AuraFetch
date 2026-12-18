import { describe, expect, it } from 'vitest';
import {
    acharNo,
    acharWorkspace,
    contarRequisicoes,
    copiarRequisicao,
    listarRequisicoes,
    moverNo,
    removerNo,
} from './arvore';
import { novaPasta, noRequisicao, noWebSocket, novoWorkspace } from './fabricas';
import type { CollectionNode } from '../http.tipos';

// #region Árvore de exemplo
const montarArvore = () => {
    const req1 = noRequisicao({ name: 'r1' });
    const req2 = noRequisicao({ name: 'r2' });
    const ws = noWebSocket();
    const pasta: CollectionNode = { ...novaPasta('p'), children: [req1, ws] };
    const workspace: CollectionNode = { ...novoWorkspace('w'), children: [pasta, req2] };
    return { arvore: [workspace], workspace, pasta, req1, req2, ws };
};
// #endregion

describe('arvore', () => {
    it('acha nós e o workspace dono', () => {
        const { arvore, workspace, req1 } = montarArvore();
        expect(acharNo(arvore, req1.id)?.name).toBe('r1');
        expect(acharNo(arvore, 'nada')).toBeNull();
        expect(acharWorkspace(arvore, req1.id)?.id).toBe(workspace.id);
    });

    it('lista só requisições HTTP em ordem e conta todas', () => {
        const { arvore, workspace } = montarArvore();
        expect(listarRequisicoes(workspace).map((n) => n.name)).toEqual(['r1', 'r2']);
        expect(contarRequisicoes(arvore)).toBe(3);
    });

    it('remove sem mutar a árvore original', () => {
        const { arvore, req1 } = montarArvore();
        const nova = removerNo(arvore, req1.id);
        expect(acharNo(nova, req1.id)).toBeNull();
        expect(acharNo(arvore, req1.id)).not.toBeNull();
    });

    it('move para dentro, antes e depois, e recusa mover pasta para dentro de si', () => {
        const { arvore, pasta, req1, req2 } = montarArvore();
        const dentro = moverNo(arvore, req2.id, pasta.id, 'dentro')!;
        expect(acharNo(dentro, pasta.id)?.children?.map((n) => n.name)).toEqual(['r1', 'Conexão WebSocket', 'r2']);
        const antes = moverNo(arvore, req2.id, req1.id, 'antes')!;
        expect(acharNo(antes, pasta.id)?.children?.[0].name).toBe('r2');
        expect(moverNo(arvore, pasta.id, req1.id, 'depois')).toBeNull();
    });

    it('copia requisição com ids novos nas linhas', () => {
        const { req1 } = montarArvore();
        const copia = copiarRequisicao(req1.request!, 'novo', 'cópia');
        expect(copia.id).toBe('novo');
        expect(copia.headers[0].id).not.toBe(req1.request!.headers[0].id);
        copia.headers[0].key = 'X';
        expect(req1.request!.headers[0].key).toBe('Content-Type');
    });
});
