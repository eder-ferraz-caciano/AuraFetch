import { useMemo, useState } from 'react';
import { Copy, Terminal, X } from 'lucide-react';
import { Modal } from '../../../componentes/Modal';
import { useHttp } from '../http.estado';
import { ambienteAtivo } from '../ambiente/variaveis';
import { montarRequisicao } from './montarRequisicao';
import { gerarSnippet, LINGUAGENS_SNIPPET, type LinguagemSnippet } from './snippets';
import { mensagemDeErro } from '../../../compartilhado/erro';
import type { RequestModel } from '../http.tipos';
import './SnippetModal.css';

interface PropsSnippet {
    req: RequestModel;
    aberto: boolean;
    aoFechar: () => void;
}

// #region Gerador de snippet
// Mostra a requisição resolvida como cURL, fetch, axios ou Python.
export const SnippetModal = ({ req, aberto, aoFechar }: PropsSnippet) => {
    const { colecao, globais, addLog } = useHttp();
    const [linguagem, setLinguagem] = useState<LinguagemSnippet>('curl');

    // Código gerado; erros de montagem (ex.: GraphQL inválido) viram texto.
    const codigo = useMemo(() => {
        if (!aberto) return '';
        try {
            return gerarSnippet(montarRequisicao(req, colecao, globais), linguagem);
        } catch (erro) {
            return `// ${mensagemDeErro(erro)}`;
        }
    }, [aberto, req, colecao, globais, linguagem]);

    // Copia o snippet.
    const copiar = () => {
        void navigator.clipboard.writeText(codigo);
        addLog('success', 'Snippet copiado!');
    };

    return (
        <Modal aberto={aberto} aoFechar={aoFechar} largura="media">
            <div className="snippet-modal__cabecalho">
                <div className="snippet-modal__linha">
                    <h3 className="snippet-modal__titulo">
                        <Terminal size={18} className="text-accent" /> Gerador de Snippet
                    </h3>
                    <div className="snippet-modal__acoes">
                        <select
                            className="select-input snippet-modal__linguagem"
                            value={linguagem}
                            onChange={(e) => setLinguagem(e.target.value as LinguagemSnippet)}
                        >
                            {LINGUAGENS_SNIPPET.map((l) => (
                                <option key={l.valor} value={l.valor}>
                                    {l.rotulo}
                                </option>
                            ))}
                        </select>
                        <button className="btn btn-secondary" onClick={copiar}>
                            <Copy size={14} /> Copiar
                        </button>
                        <button className="btn-icon" onClick={aoFechar} title="Fechar">
                            <X size={16} />
                        </button>
                    </div>
                </div>
                <p className="snippet-modal__nota">
                    Variáveis resolvidas para o ambiente <b>{ambienteAtivo(colecao, req.id)?.name ?? 'Global'}</b>.
                </p>
            </div>
            <div className="snippet-modal__codigo">
                <pre>{codigo}</pre>
            </div>
        </Modal>
    );
};
// #endregion
