import type { ReactNode } from 'react';
import './Abas.css';

// #region Abas
// Uma aba: chave interna, rótulo e contador opcional.
export interface Aba<C extends string> {
    chave: C;
    rotulo: ReactNode;
    contador?: number | string;
}

interface PropsAbas<C extends string> {
    abas: Aba<C>[];
    ativa: C;
    aoEscolher: (chave: C) => void;
    estilo?: 'linha' | 'config';
    className?: string;
}

// Barra de abas; "linha" para requisição/resposta, "config" para workspace e pasta.
export const Abas = <C extends string>({ abas, ativa, aoEscolher, estilo = 'linha', className = '' }: PropsAbas<C>) => {
    const config = estilo === 'config';
    return (
        <div className={`${config ? 'ws-config-tabs' : 'tabs'} ${className}`} role="tablist">
            {abas.map((aba) => (
                <button
                    key={aba.chave}
                    role="tab"
                    aria-selected={aba.chave === ativa}
                    className={`${config ? 'ws-config-tab' : 'tab'} ${aba.chave === ativa ? 'active' : ''}`}
                    onClick={() => aoEscolher(aba.chave)}
                >
                    {aba.rotulo}
                    {aba.contador !== undefined && aba.contador !== 0 && aba.contador !== '' && (
                        <span className={config ? 'tab-count' : 'badge'}>{aba.contador}</span>
                    )}
                </button>
            ))}
        </div>
    );
};
// #endregion
