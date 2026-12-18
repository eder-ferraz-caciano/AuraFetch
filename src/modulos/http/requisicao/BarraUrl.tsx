import { Clock, Globe, Play, Send, Square, Terminal } from 'lucide-react';
import { METODOS_HTTP, type HttpMethod, type RequestModel } from '../http.tipos';
import './BarraUrl.css';

// #region Barra de URL
interface PropsBarraUrl {
    req: RequestModel;
    aoMudar: (mudancas: Partial<RequestModel>) => void;
    carregando: boolean;
    aoEnviar: () => void;
    aoCancelar: () => void;
    aoAbrirSnippet: () => void;
    repetindo: boolean;
    intervaloMs: number;
    aoMudarIntervalo: (ms: number) => void;
    aoAlternarRepeticao: () => void;
    ws: { conectado: boolean; conectando: boolean };
}

// Método, URL, enviar/cancelar, snippet e disparo repetido (ou conectar, no WebSocket).
export const BarraUrl = (p: PropsBarraUrl) => {
    const ehWs = p.req.method === 'WS';
    return (
        <div className="workspace-header barra-url">
            <div className="url-bar-container barra-url__campo">
                {ehWs ? (
                    <div className="barra-url__ws">
                        <Globe size={16} /> WS
                    </div>
                ) : (
                    <>
                        <select
                            value={p.req.method}
                            onChange={(e) => p.aoMudar({ method: e.target.value as HttpMethod })}
                            className={`method-select method-${p.req.method} barra-url__metodo`}
                            aria-label="Método HTTP"
                        >
                            {METODOS_HTTP.map((m) => (
                                <option key={m} value={m} className={`method-${m}`}>
                                    {m}
                                </option>
                            ))}
                        </select>
                        <div className="barra-url__divisor" />
                    </>
                )}
                <input
                    type="text"
                    className="barra-url__url"
                    value={p.req.url}
                    onChange={(e) => p.aoMudar({ url: e.target.value })}
                    placeholder={ehWs ? 'wss://echo.websocket.org...' : '{{base_url}}/api/...'}
                    aria-label="URL"
                    onKeyDown={(e) => e.key === 'Enter' && !e.nativeEvent.isComposing && p.aoEnviar()}
                />
            </div>

            {ehWs ? (
                <button
                    className={`btn ${p.ws.conectado ? 'btn-danger' : 'btn-primary'} btn-send`}
                    onClick={p.aoEnviar}
                    disabled={p.ws.conectando}
                >
                    <Globe size={16} />{' '}
                    {p.ws.conectado ? 'Desconectar' : p.ws.conectando ? 'Conectando...' : 'Conectar WS'}
                </button>
            ) : (
                <>
                    <button className="btn btn-secondary" onClick={p.aoAbrirSnippet} title="Gerar snippet">
                        <Terminal size={16} />
                    </button>
                    {p.carregando && !p.repetindo ? (
                        <button className="btn btn-danger btn-send" onClick={p.aoCancelar} title="Cancelar">
                            <Square size={16} fill="currentColor" /> Cancelar
                        </button>
                    ) : (
                        <button
                            className="btn btn-primary btn-send"
                            onClick={p.aoEnviar}
                            disabled={p.repetindo}
                            title="Enviar (Ctrl+Enter)"
                        >
                            <Send size={16} /> Enviar
                        </button>
                    )}
                    <div className="loop-controls">
                        <span title="Disparo agendado / loop automático">
                            <Clock size={16} className="text-muted" />
                        </span>
                        <input
                            type="number"
                            min={100}
                            value={p.intervaloMs}
                            onChange={(e) => p.aoMudarIntervalo(Math.max(100, Number(e.target.value)))}
                            className="interval-input"
                            title="Intervalo em milissegundos"
                            disabled={p.repetindo}
                        />
                        <button
                            className={`btn ${p.repetindo ? 'btn-danger' : 'btn-secondary'} barra-url__repetir`}
                            onClick={p.aoAlternarRepeticao}
                            title={p.repetindo ? 'Parar loop' : 'Iniciar loop automático'}
                        >
                            {p.repetindo ? (
                                <Square size={16} fill="currentColor" />
                            ) : (
                                <Play size={16} fill="currentColor" />
                            )}
                        </button>
                    </div>
                </>
            )}
        </div>
    );
};
// #endregion
