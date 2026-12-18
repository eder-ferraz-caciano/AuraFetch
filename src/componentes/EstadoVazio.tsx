import type { ReactNode } from 'react';
import './EstadoVazio.css';

// #region Estado vazio
interface PropsEstadoVazio {
    icone: ReactNode;
    texto: ReactNode;
    tamanho?: 'pequeno' | 'grande';
}

// Ícone em círculo tracejado com uma frase, para áreas ainda sem conteúdo.
export const EstadoVazio = ({ icone, texto, tamanho = 'grande' }: PropsEstadoVazio) => (
    <div className={`estado-vazio estado-vazio--${tamanho}`}>
        <div className="estado-vazio__icone">{icone}</div>
        <span className="estado-vazio__texto">{texto}</span>
    </div>
);
// #endregion
