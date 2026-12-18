// #region Mensagem de erro
// Extrai uma mensagem legível de qualquer valor lançado.
export const mensagemDeErro = (erro: unknown): string => {
    if (erro instanceof Error) return erro.message;
    if (typeof erro === 'string') return erro;
    try {
        return JSON.stringify(erro) ?? 'Erro desconhecido';
    } catch {
        return 'Erro desconhecido';
    }
};
// #endregion
