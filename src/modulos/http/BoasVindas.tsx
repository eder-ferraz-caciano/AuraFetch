import { Database } from 'lucide-react';
import { useColecao } from './colecao/useColecao';
import './BoasVindas.css';

// #region Boas-vindas
// Tela inicial quando nada está selecionado.
export const BoasVindas = () => {
    const { adicionarWorkspace, criarExemplo } = useColecao();
    return (
        <div className="boas-vindas fade-in">
            <img
                className="boas-vindas__logo"
                src={`${import.meta.env.BASE_URL}aurafetch_logo.png`}
                alt="AuraFetch Logo"
                width={80}
            />
            <h2 className="boas-vindas__titulo">AuraFetch</h2>
            <p className="boas-vindas__texto">
                Selecione uma requisição no menu lateral ou crie uma nova para começar.
            </p>
            <button className="btn btn-primary" onClick={() => adicionarWorkspace('Novo Workspace')}>
                <Database size={16} /> Novo Workspace
            </button>
            <div className="boas-vindas__separador">
                <button className="btn btn-primary boas-vindas__exemplo" onClick={criarExemplo}>
                    <Database size={16} /> Gerar Template CRUD + Login Automático
                </button>
            </div>
        </div>
    );
};
// #endregion
