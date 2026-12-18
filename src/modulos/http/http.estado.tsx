/* eslint-disable react-refresh/only-export-components */
import {
    createContext,
    useCallback,
    useContext,
    useEffect,
    useLayoutEffect,
    useMemo,
    useRef,
    useState,
    type ReactNode,
} from 'react';
import { v4 as uuidv4 } from 'uuid';
import { carregarColecao, carregarGlobais, salvarEstado } from './colecao/persistencia';
import type { CollectionNode, EnvVar, LogEntry, SavedResponse, TipoLog } from './http.tipos';

// #region Tipos do contexto
type Atualizar<T> = (valor: T | ((anterior: T) => T)) => void;

// Estado compartilhado do cliente HTTP.
interface EstadoHttp {
    colecao: CollectionNode[];
    setColecao: Atualizar<CollectionNode[]>;
    globais: EnvVar[];
    setGlobais: Atualizar<EnvVar[]>;
    noAtivoId: string | null;
    selecionarNo: (id: string | null) => void;
    resposta: SavedResponse | null;
    setResposta: Atualizar<SavedResponse | null>;
    logs: LogEntry[];
    setLogs: Atualizar<LogEntry[]>;
    addLog: (tipo: TipoLog, mensagem: string, dados?: unknown) => void;
    timeoutMs: number;
    setTimeoutMs: (ms: number) => void;
    aoTrocarDeNo: React.MutableRefObject<(() => void) | null>;
    lerEstado: () => { colecao: CollectionNode[]; globais: EnvVar[] };
}
// #endregion

const ContextoHttp = createContext<EstadoHttp | null>(null);

// #region Provedor
// Tempo de espera antes de gravar no localStorage (evita gravar a cada tecla).
const ATRASO_GRAVACAO_MS = 300;

// Guarda a coleção, variáveis, nó ativo, resposta e console.
export const ProvedorHttp = ({ children }: { children: ReactNode }) => {
    const [colecao, setColecao] = useState<CollectionNode[]>(carregarColecao);
    const [globais, setGlobais] = useState<EnvVar[]>(carregarGlobais);
    const [noAtivoId, setNoAtivoId] = useState<string | null>(null);
    const [resposta, setResposta] = useState<SavedResponse | null>(null);
    const [logs, setLogs] = useState<LogEntry[]>([]);
    const [timeoutMs, setTimeoutMs] = useState(30_000);
    const avisouCota = useRef(false);
    const aoTrocarDeNo = useRef<(() => void) | null>(null);
    const estadoAtual = useRef({ colecao, globais });

    // Mantém a cópia mais recente para quem roda em sequência (runner, scripts).
    useLayoutEffect(() => {
        estadoAtual.current = { colecao, globais };
    }, [colecao, globais]);

    // Lê o estado já confirmado mais recente, sem depender do render.
    const lerEstado = useCallback(() => estadoAtual.current, []);

    // Acrescenta uma linha ao console.
    const addLog = useCallback((tipo: TipoLog, mensagem: string, dados?: unknown) => {
        setLogs((anteriores) => [
            ...anteriores,
            { id: uuidv4(), timestamp: new Date(), type: tipo, message: mensagem, data: dados },
        ]);
    }, []);

    // Troca o nó ativo, fecha o WebSocket aberto e limpa resposta e console.
    const selecionarNo = useCallback((id: string | null) => {
        aoTrocarDeNo.current?.();
        setNoAtivoId(id);
        setResposta(null);
        setLogs([]);
    }, []);

    // Grava coleção e globais com atraso; avisa uma vez se o localStorage encher.
    useEffect(() => {
        const relogio = setTimeout(() => {
            if (!salvarEstado(colecao, globais) && !avisouCota.current) {
                avisouCota.current = true;
                addLog(
                    'error',
                    'Não foi possível salvar: o armazenamento local está cheio. Exporte o workspace para não perder dados.',
                );
            }
        }, ATRASO_GRAVACAO_MS);
        return () => clearTimeout(relogio);
    }, [colecao, globais, addLog]);

    // Grava imediatamente ao fechar a janela, para não perder a última edição.
    useEffect(() => {
        const gravar = () => salvarEstado(colecao, globais);
        window.addEventListener('beforeunload', gravar);
        return () => window.removeEventListener('beforeunload', gravar);
    }, [colecao, globais]);

    const valor = useMemo(
        () => ({
            colecao,
            setColecao,
            globais,
            setGlobais,
            noAtivoId,
            selecionarNo,
            resposta,
            setResposta,
            logs,
            setLogs,
            addLog,
            timeoutMs,
            setTimeoutMs,
            aoTrocarDeNo,
            lerEstado,
        }),
        [colecao, globais, noAtivoId, selecionarNo, resposta, logs, addLog, timeoutMs, lerEstado],
    );

    return <ContextoHttp.Provider value={valor}>{children}</ContextoHttp.Provider>;
};
// #endregion

// #region Hook
// Acesso ao estado do cliente HTTP.
export const useHttp = (): EstadoHttp => {
    const contexto = useContext(ContextoHttp);
    if (!contexto) throw new Error('useHttp precisa estar dentro de <ProvedorHttp>');
    return contexto;
};
// #endregion
