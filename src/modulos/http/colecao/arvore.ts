import { v4 as uuidv4 } from 'uuid';
import type { CollectionNode, RequestModel } from '../http.tipos';

// #region Busca
// Encontra um nó pelo id em qualquer profundidade.
export const acharNo = (nos: CollectionNode[], id: string | null): CollectionNode | null => {
    if (!id) return null;
    for (const no of nos) {
        if (no.id === id) return no;
        if (no.children) {
            const achado = acharNo(no.children, id);
            if (achado) return achado;
        }
    }
    return null;
};

// Caminho da raiz até o nó (inclusive); null se não existir.
export const caminhoAte = (
    nos: CollectionNode[],
    id: string,
    trilha: CollectionNode[] = [],
): CollectionNode[] | null => {
    for (const no of nos) {
        const atual = [...trilha, no];
        if (no.id === id) return atual;
        if (no.children) {
            const achado = caminhoAte(no.children, id, atual);
            if (achado) return achado;
        }
    }
    return null;
};

// Workspace que contém o nó (ou o próprio nó, se for workspace).
export const acharWorkspace = (nos: CollectionNode[], id: string): CollectionNode | null => {
    const caminho = caminhoAte(nos, id);
    return caminho?.find((no) => no.type === 'workspace') ?? null;
};

// Lista as requisições HTTP de um nó em ordem de exibição.
export const listarRequisicoes = (no: CollectionNode): CollectionNode[] => {
    if (no.type === 'request') return no.request && no.request.method !== 'WS' ? [no] : [];
    return (no.children ?? []).flatMap(listarRequisicoes);
};

// Conta as requisições (HTTP e WS) de uma lista de nós.
export const contarRequisicoes = (nos: CollectionNode[]): number =>
    nos.reduce((total, no) => total + (no.type === 'request' ? 1 : 0) + contarRequisicoes(no.children ?? []), 0);
// #endregion

// #region Alteração imutável
// Aplica `alterar` ao nó com o id dado, devolvendo uma nova árvore.
export const alterarNo = (
    nos: CollectionNode[],
    id: string,
    alterar: (no: CollectionNode) => CollectionNode,
): CollectionNode[] =>
    nos.map((no) => {
        if (no.id === id) return alterar(no);
        if (no.children) return { ...no, children: alterarNo(no.children, id, alterar) };
        return no;
    });

// Remove o nó (e seus filhos) da árvore.
export const removerNo = (nos: CollectionNode[], id: string): CollectionNode[] =>
    nos.filter((no) => no.id !== id).map((no) => (no.children ? { ...no, children: removerNo(no.children, id) } : no));

// Acrescenta um filho ao nó pai e o expande.
export const adicionarFilho = (nos: CollectionNode[], paiId: string, filho: CollectionNode): CollectionNode[] =>
    alterarNo(nos, paiId, (pai) => ({ ...pai, expanded: true, children: [...(pai.children ?? []), filho] }));

// Insere `novo` logo depois do nó `irmaoId`, no mesmo nível.
export const inserirDepois = (nos: CollectionNode[], irmaoId: string, novo: CollectionNode): CollectionNode[] => {
    const indice = nos.findIndex((no) => no.id === irmaoId);
    if (indice >= 0) return [...nos.slice(0, indice + 1), novo, ...nos.slice(indice + 1)];
    return nos.map((no) => (no.children ? { ...no, children: inserirDepois(no.children, irmaoId, novo) } : no));
};

// Diz se `alvoId` é o próprio nó ou um de seus descendentes.
export const contemNo = (no: CollectionNode, alvoId: string): boolean =>
    no.id === alvoId || (no.children ?? []).some((filho) => contemNo(filho, alvoId));

// Move um nó: para dentro de uma pasta, antes ou depois de outro nó, ou para a raiz (alvo null).
export const moverNo = (
    nos: CollectionNode[],
    origemId: string,
    alvoId: string | null,
    posicao: 'dentro' | 'antes' | 'depois',
): CollectionNode[] | null => {
    const origem = acharNo(nos, origemId);
    if (!origem || origemId === alvoId) return null;
    if (alvoId && contemNo(origem, alvoId)) return null;

    const semOrigem = removerNo(nos, origemId);
    if (!alvoId) return [...semOrigem, origem];

    const alvo = acharNo(semOrigem, alvoId);
    if (!alvo) return null;
    if (posicao === 'dentro' && alvo.type !== 'request') return adicionarFilho(semOrigem, alvoId, origem);

    const inserir = (lista: CollectionNode[]): CollectionNode[] => {
        const indice = lista.findIndex((no) => no.id === alvoId);
        if (indice >= 0) {
            const destino = posicao === 'antes' ? indice : indice + 1;
            return [...lista.slice(0, destino), origem, ...lista.slice(destino)];
        }
        return lista.map((no) => (no.children ? { ...no, children: inserir(no.children) } : no));
    };
    return inserir(semOrigem);
};
// #endregion

// #region Cópia
// Copia uma requisição com ids novos em todas as linhas (evita estado compartilhado).
export const copiarRequisicao = (req: RequestModel, novoId: string, novoNome: string): RequestModel => {
    const novaLinha = <T extends { id: string }>(linha: T): T => ({ ...linha, id: uuidv4() });
    return {
        ...req,
        id: novoId,
        name: novoNome,
        auth: { ...req.auth, oauth2Config: req.auth.oauth2Config ? { ...req.auth.oauth2Config } : undefined },
        headers: req.headers.map(novaLinha),
        queryParams: (req.queryParams ?? []).map(novaLinha),
        params: (req.params ?? []).map(novaLinha),
        formData: (req.formData ?? []).map(novaLinha),
        wsMessages: req.wsMessages ? [] : undefined,
    };
};
// #endregion
