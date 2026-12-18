import { ColecaoSidebar } from '../http/colecao/ColecaoSidebar';
import { DevToolsSidebar } from '../devtools/DevToolsSidebar';
import './Sidebar.css';

export type ModoApp = 'http' | 'devtools';

// #region Sidebar
// Alternador de modo e o conteúdo lateral do modo ativo.
export const Sidebar = ({ modo, aoMudarModo }: { modo: ModoApp; aoMudarModo: (modo: ModoApp) => void }) => (
    <div className="sidebar">
        <div className="sidebar-mode-switch">
            <button className={`mode-btn ${modo === 'http' ? 'active' : ''}`} onClick={() => aoMudarModo('http')}>
                HTTP Client
            </button>
            <button
                className={`mode-btn ${modo === 'devtools' ? 'active' : ''}`}
                onClick={() => aoMudarModo('devtools')}
            >
                Dev Tools
            </button>
        </div>
        {modo === 'http' ? <ColecaoSidebar /> : <DevToolsSidebar />}
    </div>
);
// #endregion
