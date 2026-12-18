import React from 'react';
import { Zap } from 'lucide-react';
import './DevToolsSidebar.css';

// Barra lateral exibida no modo Dev Tools
export const DevToolsSidebar: React.FC = () => {
    return (
        <div className="devtools-lateral">
            <div className="devtools-lateral__cabecalho">
                <div className="devtools-lateral__icone">
                    <Zap size={24} />
                </div>
                <div>
                    <h3 className="devtools-lateral__titulo">Dev Tools</h3>
                    <p className="devtools-lateral__subtitulo">Utilitários para desenvolvedores</p>
                </div>
            </div>

            <div className="devtools-lateral__divisor" />

            <p className="devtools-lateral__descricao">
                Geradores, conversores, validadores e ferramentas de rede para acelerar seu desenvolvimento.
            </p>
        </div>
    );
};
