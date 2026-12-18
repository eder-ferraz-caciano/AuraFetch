import type { CollectionNode, ResultadoTeste } from '../http.tipos';

// #region Tipos
// Opções escolhidas antes de rodar.
export interface OpcoesRunner {
    iteracoes: number;
    atrasoMs: number;
    rodarScriptsDasPastas: boolean;
    pararNaFalha: boolean;
}

// Linha do relatório: uma requisição em uma iteração.
export interface LinhaRunner {
    iteracao: number;
    requisicaoId: string;
    nome: string;
    metodo: string;
    url: string;
    status: number;
    tempoMs: number;
    testes: ResultadoTeste[];
    erro?: string;
}

// Placar final da execução.
export interface ResumoRunner {
    total: number;
    sucesso: number;
    falhas: number;
    testesPassaram: number;
    testesTotal: number;
    tempoMedioMs: number;
}
// #endregion

// #region Regras
// Opções padrão: uma volta, sem atraso, com scripts das pastas.
export const OPCOES_PADRAO: OpcoesRunner = {
    iteracoes: 1,
    atrasoMs: 0,
    rodarScriptsDasPastas: true,
    pararNaFalha: false,
};

// Uma linha falha se a rede falhou, se o status não é 2xx/3xx ou se algum teste falhou.
export const linhaFalhou = (l: LinhaRunner) => l.status === 0 || l.status >= 400 || l.testes.some((t) => !t.passou);

// Calcula o placar a partir das linhas.
export const resumir = (linhas: LinhaRunner[]): ResumoRunner => {
    const testes = linhas.flatMap((l) => l.testes);
    const falhas = linhas.filter(linhaFalhou).length;
    return {
        total: linhas.length,
        sucesso: linhas.length - falhas,
        falhas,
        testesPassaram: testes.filter((t) => t.passou).length,
        testesTotal: testes.length,
        tempoMedioMs: linhas.length ? Math.round(linhas.reduce((soma, l) => soma + l.tempoMs, 0) / linhas.length) : 0,
    };
};

// Pastas no caminho até a requisição (da raiz do runner para dentro), cujos scripts rodam antes dela.
export const pastasAte = (
    raiz: CollectionNode,
    alvoId: string,
    trilha: CollectionNode[] = [],
): CollectionNode[] | null => {
    const atual = raiz.type === 'folder' ? [...trilha, raiz] : trilha;
    if (raiz.id === alvoId) return trilha;
    for (const filho of raiz.children ?? []) {
        const achado = pastasAte(filho, alvoId, atual);
        if (achado) return achado;
    }
    return null;
};
// #endregion
