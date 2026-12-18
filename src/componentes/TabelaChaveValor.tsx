import { Plus, Trash2 } from 'lucide-react';
import { v4 as uuidv4 } from 'uuid';
import './TabelaChaveValor.css';

// #region Tipos
// Linha editável: chave, valor e, opcionalmente, ligada/desligada.
export interface LinhaChaveValor {
    id: string;
    key: string;
    value: string;
    enabled?: boolean;
}

interface PropsTabela<T extends LinhaChaveValor> {
    linhas: T[];
    aoMudar: (linhas: T[]) => void;
    mostrarAtivo?: boolean;
    titulo?: string;
    rotuloChave?: string;
    rotuloValor?: string;
    placeholderChave?: string;
    placeholderValor?: string;
    textoAdicionar?: string;
    sugestoesChave?: string;
    limparChave?: (chave: string) => string;
}
// #endregion

// #region Tabela
// Tabela de pares chave/valor com adicionar, remover e ligar/desligar linhas.
export const TabelaChaveValor = <T extends LinhaChaveValor>({
    linhas,
    aoMudar,
    mostrarAtivo = false,
    titulo,
    rotuloChave = mostrarAtivo ? 'Key' : 'Nome na Variável {{nome}}',
    rotuloValor = mostrarAtivo ? 'Value' : 'Valor Exato',
    placeholderChave = 'Chave',
    placeholderValor = 'Valor',
    textoAdicionar = 'Adicionar Linha',
    sugestoesChave,
    limparChave = (chave) => chave,
}: PropsTabela<T>) => {
    // Troca um campo de uma linha sem mexer no objeto original.
    const mudar = (id: string, campo: Partial<LinhaChaveValor>) =>
        aoMudar(linhas.map((linha) => (linha.id === id ? { ...linha, ...campo } : linha)));

    const classeGrade = `tabela-kv__grade ${mostrarAtivo ? 'tabela-kv__grade--com-ativo' : ''}`;

    return (
        <div className="headers-container tabela-kv">
            {titulo && <h3 className="tabela-kv__titulo">{titulo}</h3>}
            <div className={`headers-grid header-row-title ${classeGrade}`}>
                {mostrarAtivo && <div />}
                <div>{rotuloChave}</div>
                <div>{rotuloValor}</div>
                <div />
            </div>
            {linhas.map((linha) => (
                <div
                    key={linha.id}
                    className={`headers-grid ${classeGrade} ${mostrarAtivo && linha.enabled === false ? 'tabela-kv__linha--desligada' : ''}`}
                >
                    {mostrarAtivo && (
                        <input
                            type="checkbox"
                            checked={linha.enabled !== false}
                            onChange={(e) => mudar(linha.id, { enabled: e.target.checked })}
                        />
                    )}
                    <input
                        className="text-input"
                        value={linha.key}
                        placeholder={placeholderChave}
                        list={sugestoesChave}
                        onChange={(e) => mudar(linha.id, { key: limparChave(e.target.value) })}
                    />
                    <input
                        className="text-input"
                        value={linha.value}
                        placeholder={placeholderValor}
                        onChange={(e) => mudar(linha.id, { value: e.target.value })}
                    />
                    <button
                        className="btn-icon danger"
                        title="Remover linha"
                        onClick={() => aoMudar(linhas.filter((l) => l.id !== linha.id))}
                    >
                        <Trash2 size={16} />
                    </button>
                </div>
            ))}
            <button
                className="btn btn-secondary tabela-kv__adicionar"
                onClick={() => aoMudar([...linhas, { id: uuidv4(), key: '', value: '', enabled: true } as T])}
            >
                <Plus size={14} /> {textoAdicionar}
            </button>
        </div>
    );
};
// #endregion
