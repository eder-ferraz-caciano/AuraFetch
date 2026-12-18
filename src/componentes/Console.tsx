import { useEffect, useRef } from 'react';
import { Copy, Terminal, Trash2 } from 'lucide-react';
import { EstadoVazio } from './EstadoVazio';
import './Console.css';

// #region Tipos
// Linha do console (mesmo formato do LogEntry do cliente HTTP).
export interface LinhaConsole {
    id: string;
    timestamp: Date | string;
    type: string;
    message: string;
    data?: unknown;
}

interface PropsConsole {
    linhas: LinhaConsole[];
    aoLimpar: () => void;
    aoCopiar?: () => void;
    titulo?: string;
    compacto?: boolean;
}
// #endregion

// #region Auxiliares
// Hora local da linha.
const hora = (l: LinhaConsole) =>
    (l.timestamp instanceof Date ? l.timestamp : new Date(l.timestamp)).toLocaleTimeString();

// Dados extras da linha como texto.
const dadosComoTexto = (dados: unknown) => (typeof dados === 'string' ? dados : JSON.stringify(dados, null, 2));

// Todas as linhas como texto, para copiar.
const consoleComoTexto = (linhas: LinhaConsole[]) =>
    linhas
        .map((l) => `[${hora(l)}] ${l.message}${l.data !== undefined ? `\n${dadosComoTexto(l.data)}` : ''}`)
        .join('\n\n');
// #endregion

// #region Console
// Lista de logs com rolagem automática, copiar e limpar.
export const Console = ({
    linhas,
    aoLimpar,
    aoCopiar,
    titulo = 'Saídas e Rastros do Script',
    compacto = false,
}: PropsConsole) => {
    const fim = useRef<HTMLDivElement>(null);

    // Rola até a última linha quando chega log novo.
    useEffect(() => {
        fim.current?.scrollIntoView?.({ behavior: 'smooth' });
    }, [linhas]);

    // Copia o console para a área de transferência.
    const copiar = () => {
        void navigator.clipboard.writeText(consoleComoTexto(linhas));
        aoCopiar?.();
    };

    return (
        <div className={`console-panel console ${compacto ? 'console--compacto' : ''}`}>
            <div className="console-header console__cabecalho">
                <span className="console__titulo">{titulo}</span>
                <div className="console__acoes">
                    <button className="btn-icon" onClick={copiar} title="Copiar Logs">
                        <Copy size={14} />
                    </button>
                    <button className="btn-icon" onClick={aoLimpar} title="Limpar Tudo">
                        <Trash2 size={14} />
                    </button>
                </div>
            </div>
            <div className="console-logs console__linhas">
                {linhas.map((l) => (
                    <div key={l.id} className={`log-line log-${l.type}`}>
                        <span className="log-time console__hora">[{hora(l)}]</span>
                        <span className="log-msg console__mensagem">{l.message}</span>
                        {l.data !== undefined && l.data !== null && (
                            <pre className="console__dados">{dadosComoTexto(l.data)}</pre>
                        )}
                    </div>
                ))}
                {linhas.length === 0 && (
                    <EstadoVazio tamanho="pequeno" icone={<Terminal size={14} />} texto="Nenhum log disponível." />
                )}
                <div ref={fim} />
            </div>
        </div>
    );
};
// #endregion
