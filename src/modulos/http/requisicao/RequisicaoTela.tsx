import { useCallback, useEffect, useRef, useState } from 'react';
import { Globe } from 'lucide-react';
import { Abas } from '../../../componentes/Abas';
import { TabelaChaveValor } from '../../../componentes/TabelaChaveValor';
import { useHttp } from '../http.estado';
import { useColecao } from '../colecao/useColecao';
import { useExecucao } from './useExecucao';
import { useConexaoWs } from '../websocket/useConexaoWs';
import { AuthEditor } from '../auth/AuthEditor';
import { BarraUrl } from './BarraUrl';
import { CorpoEditor } from './CorpoEditor';
import { TestesEditor } from './TestesEditor';
import { SnippetModal } from './SnippetModal';
import { ChatWebSocket } from '../websocket/ChatWebSocket';
import { RespostaPainel, type AbaResposta } from '../resposta/RespostaPainel';
import type { RequestModel } from '../http.tipos';
import './RequisicaoTela.css';

// #region Constantes
type AbaRequisicao = 'params' | 'queries' | 'auth' | 'headers' | 'body' | 'tests';

// Headers comuns sugeridos ao digitar a chave.
const HEADERS_COMUNS = [
    'Content-Type',
    'Accept',
    'Authorization',
    'Cache-Control',
    'User-Agent',
    'X-Requested-With',
    'Origin',
    'Referer',
];

// Largura mínima do painel da requisição ao redimensionar.
const LARGURA_MINIMA = 320;

// Espaço mínimo que sobra para o painel de resposta.
const LARGURA_MINIMA_RESPOSTA = 320;

// Tempo até mostrar a tela "Processando..." numa requisição demorada.
const ATRASO_SOBREPOSICAO_MS = 3000;
// #endregion

// #region Tela da requisição
// Editor completo de uma requisição HTTP ou WebSocket, com o painel de resposta.
export const RequisicaoTela = ({ req }: { req: RequestModel }) => {
    const { setResposta, addLog } = useHttp();
    const { alterarRequisicao } = useColecao();
    const { executar } = useExecucao();
    const ws = useConexaoWs(req.method === 'WS' ? req : null);

    const [abaReq, setAbaReq] = useState<AbaRequisicao>('auth');
    const [abaResp, setAbaResp] = useState<AbaResposta>('response');
    const [carregando, setCarregando] = useState(false);
    const [sobreposicao, setSobreposicao] = useState(false);
    const [snippetAberto, setSnippetAberto] = useState(false);
    const [repetindo, setRepetindo] = useState(false);
    const [intervaloMs, setIntervaloMs] = useState(5000);
    const [largura, setLargura] = useState<number | null>(null);
    const cancelamento = useRef<AbortController | null>(null);
    const redimensionando = useRef(false);

    // Altera a requisição ativa.
    const mudar = useCallback(
        (mudancas: Partial<RequestModel>) => alterarRequisicao(req.id, mudancas),
        [alterarRequisicao, req.id],
    );

    // #region Envio
    // Envia a requisição (ou conecta/desconecta o WebSocket).
    const enviar = useCallback(async () => {
        if (req.method === 'WS') {
            if (ws.conectado) await ws.desconectar();
            else await ws.conectar();
            return;
        }
        if (cancelamento.current) return;
        const controle = new AbortController();
        cancelamento.current = controle;
        setCarregando(true);
        const relogio = setTimeout(() => setSobreposicao(true), ATRASO_SOBREPOSICAO_MS);
        try {
            const { resposta } = await executar(req.id, controle.signal);
            setResposta(resposta);
            if (resposta.tests?.some((t) => !t.passou)) setAbaResp('tests');
            else setAbaResp((aba) => (aba === 'tests' && !resposta.tests?.length ? 'response' : aba));
        } finally {
            clearTimeout(relogio);
            cancelamento.current = null;
            setCarregando(false);
            setSobreposicao(false);
        }
    }, [req.method, req.id, ws, executar, setResposta]);

    // Cancela a requisição em andamento.
    const cancelar = useCallback(() => {
        if (!cancelamento.current) return;
        cancelamento.current.abort();
        addLog('warn', 'Requisição cancelada pelo usuário.');
    }, [addLog]);

    // Versão sempre atual de enviar, para o atalho de teclado e o loop.
    const enviarAtual = useRef(enviar);
    useEffect(() => {
        enviarAtual.current = enviar;
    }, [enviar]);

    // Ctrl/Cmd+Enter envia de qualquer lugar da tela.
    useEffect(() => {
        const aoTeclar = (e: KeyboardEvent) => {
            if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') {
                e.preventDefault();
                e.stopPropagation();
                void enviarAtual.current();
            }
        };
        window.addEventListener('keydown', aoTeclar, true);
        return () => window.removeEventListener('keydown', aoTeclar, true);
    }, []);

    // Disparo repetido a cada intervalo enquanto o loop estiver ligado.
    useEffect(() => {
        if (!repetindo) return;
        addLog('info', `Automação iniciada. Executando a cada ${intervaloMs}ms.`);
        const relogio = setInterval(() => void enviarAtual.current(), intervaloMs);
        return () => {
            clearInterval(relogio);
            addLog('warn', 'Automação interrompida.');
        };
    }, [repetindo, intervaloMs, addLog]);

    // Ao sair da tela, cancela o que estiver em andamento.
    useEffect(() => () => cancelamento.current?.abort(), []);
    // #endregion

    // #region Redimensionar painéis
    // Arrastar a divisória ajusta a largura do painel da requisição.
    useEffect(() => {
        const mover = (e: MouseEvent) => {
            if (!redimensionando.current) return;
            const painel = document.querySelector('.editor-layout')?.getBoundingClientRect();
            const maximo = (painel?.width ?? window.innerWidth) - LARGURA_MINIMA_RESPOSTA;
            setLargura(Math.min(maximo, Math.max(LARGURA_MINIMA, e.clientX - (painel?.left ?? 0))));
        };
        const soltar = () => {
            if (!redimensionando.current) return;
            redimensionando.current = false;
            document.body.classList.remove('redimensionando');
        };
        window.addEventListener('mousemove', mover);
        window.addEventListener('mouseup', soltar);
        return () => {
            window.removeEventListener('mousemove', mover);
            window.removeEventListener('mouseup', soltar);
        };
    }, []);
    // #endregion

    const ehWs = req.method === 'WS';
    const contar = (linhas: { key: string }[] | undefined) => (linhas ?? []).filter((l) => l.key).length || undefined;

    return (
        <>
            <BarraUrl
                req={req}
                aoMudar={mudar}
                carregando={carregando}
                aoEnviar={() => void enviar()}
                aoCancelar={cancelar}
                aoAbrirSnippet={() => setSnippetAberto(true)}
                repetindo={repetindo}
                intervaloMs={intervaloMs}
                aoMudarIntervalo={setIntervaloMs}
                aoAlternarRepeticao={() => setRepetindo((r) => !r)}
                ws={ws}
            />

            <div className="editor-layout">
                <div className="request-panel requisicao-tela__painel" style={largura ? { width: largura } : undefined}>
                    {ehWs ? (
                        <ChatWebSocket
                            mensagens={req.wsMessages ?? []}
                            conectado={ws.conectado}
                            aoEnviar={ws.enviar}
                            aoLimpar={ws.limpar}
                        />
                    ) : (
                        <>
                            <Abas
                                ativa={abaReq}
                                aoEscolher={setAbaReq}
                                abas={[
                                    { chave: 'params', rotulo: 'Params', contador: contar(req.params) },
                                    { chave: 'queries', rotulo: 'Query', contador: contar(req.queryParams) },
                                    { chave: 'auth', rotulo: 'Auth' },
                                    { chave: 'headers', rotulo: 'Headers', contador: contar(req.headers) },
                                    { chave: 'body', rotulo: 'Body' },
                                    {
                                        chave: 'tests',
                                        rotulo: 'Testes',
                                        contador: req.testScript?.trim() ? '•' : undefined,
                                    },
                                ]}
                            />
                            <div className="requisicao-tela__conteudo">
                                {abaReq === 'params' && (
                                    <>
                                        <p className="requisicao-tela__ajuda">
                                            Substitui <code>:id</code> ou <code>{'{id}'}</code> na URL.
                                        </p>
                                        <TabelaChaveValor
                                            titulo="Path Parameters"
                                            mostrarAtivo
                                            linhas={req.params ?? []}
                                            aoMudar={(params) => mudar({ params })}
                                        />
                                    </>
                                )}
                                {abaReq === 'queries' && (
                                    <>
                                        <TabelaChaveValor
                                            titulo="Query Parameters"
                                            mostrarAtivo
                                            linhas={req.queryParams ?? []}
                                            aoMudar={(queryParams) => mudar({ queryParams })}
                                        />
                                    </>
                                )}
                                {abaReq === 'auth' && (
                                    <div className="glass-panel requisicao-tela__auth">
                                        <AuthEditor daRequisicao auth={req.auth} aoMudar={(auth) => mudar({ auth })} />
                                    </div>
                                )}
                                {abaReq === 'headers' && (
                                    <>
                                        <TabelaChaveValor
                                            mostrarAtivo
                                            linhas={req.headers}
                                            aoMudar={(headers) => mudar({ headers })}
                                            rotuloChave="Chave"
                                            rotuloValor="Valor"
                                            placeholderChave="Ex: Content-Type"
                                            placeholderValor="Ex: application/json ou {{var}}"
                                            textoAdicionar="Adicionar Header"
                                            sugestoesChave="common-headers"
                                        />
                                        <datalist id="common-headers">
                                            {HEADERS_COMUNS.map((h) => (
                                                <option key={h} value={h} />
                                            ))}
                                        </datalist>
                                    </>
                                )}
                                {abaReq === 'body' && <CorpoEditor req={req} aoMudar={mudar} />}
                                {abaReq === 'tests' && (
                                    <TestesEditor
                                        codigo={req.testScript ?? ''}
                                        aoMudar={(testScript) => mudar({ testScript })}
                                    />
                                )}
                            </div>
                        </>
                    )}
                </div>

                <div
                    className="resizer"
                    role="separator"
                    aria-orientation="vertical"
                    onMouseDown={() => {
                        redimensionando.current = true;
                        document.body.classList.add('redimensionando');
                    }}
                />

                <RespostaPainel nomeRequisicao={req.name} aba={abaResp} aoTrocarAba={setAbaResp} soConsole={ehWs} />
            </div>

            {!ehWs && <SnippetModal req={req} aberto={snippetAberto} aoFechar={() => setSnippetAberto(false)} />}

            {sobreposicao && (
                <div className="requisicao-tela__sobreposicao">
                    <Globe className="requisicao-tela__girando" size={48} />
                    <div className="requisicao-tela__processando">Processando...</div>
                    <div className="requisicao-tela__aguardando">Aguardando resposta do servidor</div>
                    <button className="btn btn-danger" onClick={cancelar}>
                        Cancelar
                    </button>
                </div>
            )}
        </>
    );
};
// #endregion
