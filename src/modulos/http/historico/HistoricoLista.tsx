import { Clock, Database } from 'lucide-react';
import { EstadoVazio } from '../../../componentes/EstadoVazio';
import type { CollectionNode, HistoryEntry } from '../http.tipos';
import './HistoricoLista.css';

interface PropsHistorico {
    workspace: CollectionNode | null;
    historico: HistoryEntry[];
    aoAbrir: (requisicaoId: string) => void;
}

// #region Histórico
// Últimas execuções do workspace do item selecionado.
export const HistoricoLista = ({ workspace, historico, aoAbrir }: PropsHistorico) => (
    <div className="sidebar-history-container historico">
        {workspace && (
            <div className="historico__workspace">
                <Database size={11} /> {workspace.name}
            </div>
        )}
        {historico.length === 0 ? (
            <EstadoVazio tamanho="pequeno" icone={<Clock size={18} />} texto="Nenhuma requisição feita recentemente." />
        ) : (
            historico.map((h) => (
                <div key={h.id} className="history-card" onClick={() => aoAbrir(h.requestId)}>
                    <div className="historico__linha">
                        <span className={`method-${h.method} historico__metodo`}>{h.method}</span>
                        <span
                            className={`historico__status ${h.status >= 200 && h.status < 300 ? 'historico__status--ok' : 'historico__status--erro'}`}
                        >
                            {h.status}
                        </span>
                    </div>
                    <div className="historico__nome">{h.requestName}</div>
                    <div className="historico__linha historico__rodape">
                        <span className="historico__url">{h.url}</span>
                        <span>
                            {new Date(h.timestamp).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}
                        </span>
                    </div>
                </div>
            ))
        )}
    </div>
);
// #endregion
