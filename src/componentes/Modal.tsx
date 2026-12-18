import type { ReactNode } from 'react';
import './Modal.css';

// #region Modal
interface PropsModal {
    aberto: boolean;
    aoFechar: () => void;
    largura?: 'pequena' | 'media' | 'grande';
    children: ReactNode;
}

// Janela sobreposta que fecha ao clicar fora ou apertar Esc.
export const Modal = ({ aberto, aoFechar, largura = 'pequena', children }: PropsModal) => {
    if (!aberto) return null;
    return (
        <div className="modal-overlay" onClick={aoFechar} onKeyDown={(e) => e.key === 'Escape' && aoFechar()}>
            <div
                className={`modal-content glass-panel modal-content--${largura}`}
                role="dialog"
                aria-modal="true"
                onClick={(e) => e.stopPropagation()}
            >
                {children}
            </div>
        </div>
    );
};
// #endregion
