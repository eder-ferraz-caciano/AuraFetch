import { acharWorkspace, caminhoAte } from '../colecao/arvore';
import type { CollectionNode, Environment, EnvVar } from '../http.tipos';

// #region Ambiente ativo
// Ambiente ativo do workspace que contém o nó.
export const ambienteAtivo = (colecao: CollectionNode[], noId: string): Environment | null => {
    const ws = acharWorkspace(colecao, noId);
    const config = ws?.workspaceConfig;
    if (!config) return null;
    return config.environments.find((env) => env.id === config.activeEnvironmentId) ?? null;
};
// #endregion

// #region Resolução de {{variáveis}}
// Quantas vezes uma variável pode apontar para outra antes de parar.
const MAX_NIVEIS = 5;

// Variável habilitada (as sem o campo `enabled` contam como habilitadas).
const ativa = (v: EnvVar) => v.enabled !== false;

// Monta a função que acha o valor de uma chave: pasta mais próxima > ambiente ativo > globais.
export const criarBuscaDeVariavel = (colecao: CollectionNode[], globais: EnvVar[], noId: string) => {
    const pastas = (caminhoAte(colecao, noId) ?? []).filter((no) => no.type === 'folder').reverse();
    const ambiente = ambienteAtivo(colecao, noId);

    return (chave: string): string | undefined => {
        for (const pasta of pastas) {
            const v = pasta.folderConfig?.variables?.find((x) => x.key === chave && ativa(x));
            if (v) return String(v.value ?? '');
        }
        const doAmbiente = ambiente?.variables.find((x) => x.key === chave && ativa(x));
        if (doAmbiente) return String(doAmbiente.value ?? '');
        const global = globais.find((x) => x.key === chave && ativa(x));
        if (global) return String(global.value ?? '');
        return undefined;
    };
};

// Substitui {{chave}} pelo valor; chaves desconhecidas ficam como estão.
export const aplicarVariaveis = (texto: string, buscar: (chave: string) => string | undefined): string => {
    if (!texto) return texto;
    let resultado = texto;
    for (let nivel = 0; nivel < MAX_NIVEIS && resultado.includes('{{'); nivel++) {
        const proximo = resultado.replace(
            /\{\{([^}]+)\}\}/g,
            (original, chave: string) => buscar(chave.trim()) ?? original,
        );
        if (proximo === resultado) break;
        resultado = proximo;
    }
    return resultado;
};

// Lista as {{chaves}} que continuam sem valor após a resolução.
export const variaveisPendentes = (texto: string): string[] => [
    ...new Set(Array.from(texto.matchAll(/\{\{([^}]+)\}\}/g), (m) => m[1].trim())),
];
// #endregion
