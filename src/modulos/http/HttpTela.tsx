import { useHttp } from './http.estado';
import { acharNo } from './colecao/arvore';
import { BoasVindas } from './BoasVindas';
import { WorkspaceTela } from './workspace/WorkspaceTela';
import { PastaTela } from './pasta/PastaTela';
import { RequisicaoTela } from './requisicao/RequisicaoTela';

// #region Área principal HTTP
// Escolhe a tela conforme o tipo do nó selecionado.
export const HttpTela = () => {
    const { colecao, noAtivoId } = useHttp();
    const no = noAtivoId ? acharNo(colecao, noAtivoId) : null;

    if (!no) return <BoasVindas />;
    if (no.type === 'workspace') return <WorkspaceTela key={no.id} workspace={no} />;
    if (no.type === 'folder') return <PastaTela key={no.id} pasta={no} />;
    if (no.request) return <RequisicaoTela key={no.id} req={no.request} />;
    return <BoasVindas />;
};
// #endregion
