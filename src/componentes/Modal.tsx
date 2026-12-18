import { useEffect, type ReactNode } from 'react';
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
    // Esc fecha mesmo sem foco dentro do modal.
    useEffect(() => {
        if (!aberto) return;
        const aoTeclar = (e: KeyboardEvent) => e.key === 'Escape' && aoFechar();
        window.addEventListener('keydown', aoTeclar);
        return () => window.removeEventListener('keydown', aoTeclar);
    }, [aberto, aoFechar]);

    if (!aberto) return null;
    return (
        <div className="modal-overlay" onClick={aoFechar}>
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
