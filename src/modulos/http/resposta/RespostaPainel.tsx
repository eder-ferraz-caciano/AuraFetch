import { useState } from 'react';
import { Check, Copy, Download, Network, Send, Terminal, Trash2 } from 'lucide-react';
import { Abas } from '../../../componentes/Abas';
import { Console } from '../../../componentes/Console';
import { EstadoVazio } from '../../../componentes/EstadoVazio';
import { useHttp } from '../http.estado';
import { VisualizadorResposta } from './VisualizadorResposta';
import { ResultadosTestes } from './ResultadosTestes';
import { baixarResposta, respostaComoTexto } from './baixarResposta';
import { mensagemDeErro } from '../../../compartilhado/erro';
import type { SavedResponse } from '../http.tipos';
import './RespostaPainel.css';

// #region Auxiliares
export type AbaResposta = 'response' | 'headers' | 'tests' | 'console';

// Classe de cor do status (2xx verde, 0 amarelo, resto vermelho).
const classeDoStatus = (status: number) =>
    status >= 200 && status < 300 ? 'success' : status === 0 ? 'warning' : 'error';

// Tamanho legível (B, KB, MB).
const tamanhoLegivel = (bytes: number | undefined) => {
    if (bytes === undefined) return '';
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
};
// #endregion

interface PropsRespostaPainel {
    nomeRequisicao: string;
    aba: AbaResposta;
    aoTrocarAba: (aba: AbaResposta) => void;
    soConsole?: boolean;
}

// #region Painel
// Painel inferior/direito: resposta, headers, testes e console.
export const RespostaPainel = ({ nomeRequisicao, aba, aoTrocarAba, soConsole = false }: PropsRespostaPainel) => {
    const { resposta, setResposta, logs, setLogs, addLog } = useHttp();
    const [copiado, setCopiado] = useState(false);

    // Copia o corpo e mostra o ✓ por 2 segundos.
    const copiar = (r: SavedResponse) => {
        void navigator.clipboard.writeText(respostaComoTexto(r));
        setCopiado(true);
        setTimeout(() => setCopiado(false), 2000);
    };

    // Salva o corpo em arquivo.
    const baixar = async (r: SavedResponse) => {
        try {
            const destino = await baixarResposta(r, nomeRequisicao);
            if (destino === 'download') addLog('success', 'Download iniciado.');
            else if (destino) addLog('success', `Arquivo salvo em: ${destino}`);
        } catch (erro) {
            addLog('error', `Falha ao salvar arquivo: ${mensagemDeErro(erro)}`);
        }
    };

    const testes = resposta?.tests;
    const falhas = testes?.filter((t) => !t.passou).length ?? 0;
    const abaAtiva: AbaResposta = soConsole ? 'console' : aba;

    return (
        <div className="bottom-panel-wrapper">
            <Abas
                className="bottom-tabs"
                ativa={abaAtiva}
                aoEscolher={aoTrocarAba}
                abas={[
                    ...(soConsole
                        ? []
                        : [
                              {
                                  chave: 'response' as const,
                                  rotulo: (
                                      <>
                                          Resposta{' '}
                                          {resposta && (
                                              <span
                                                  className={`status-dot dot-${classeDoStatus(resposta.status) === 'warning' ? 'warn' : classeDoStatus(resposta.status)}`}
                                              />
                                          )}
                                      </>
                                  ),
                              },
                              {
                                  chave: 'headers' as const,
                                  rotulo: 'Headers',
                                  contador: resposta?.headers ? Object.keys(resposta.headers).length : undefined,
                              },
                              ...(testes?.length
                                  ? [
                                        {
                                            chave: 'tests' as const,
                                            rotulo: (
                                                <span
                                                    className={
                                                        falhas
                                                            ? 'resposta-painel__testes--falha'
                                                            : 'resposta-painel__testes--ok'
                                                    }
                                                >
                                                    Testes
                                                </span>
                                            ),
                                            contador: `${testes.length - falhas}/${testes.length}`,
                                        },
                                    ]
                                  : []),
                          ]),
                    {
                        chave: 'console',
                        rotulo: (
                            <>
                                <Terminal size={14} /> Console
                            </>
                        ),
                        contador: logs.length || undefined,
                    },
                ]}
            />

            {abaAtiva === 'console' && (
                <div className="console-panel body-content">
                    <Console
                        linhas={logs}
                        aoLimpar={() => setLogs([])}
                        aoCopiar={() => addLog('success', 'Logs copiados para a área de transferência!')}
                    />
                </div>
            )}

            {abaAtiva === 'response' && (
                <div className="response-panel body-content">
                    {resposta ? (
                        <>
                            <div className="response-header resposta-painel__cabecalho">
                                <div className="resposta-painel__metricas">
                                    <span className={`status-badge status-${classeDoStatus(resposta.status)}`}>
                                        {resposta.status === 0
                                            ? 'ERR/000'
                                            : `${resposta.status} ${resposta.statusText}`}
                                    </span>
                                    <span
                                        className="resposta-painel__metrica resposta-painel__metrica--tempo"
                                        title="Tempo total"
                                    >
                                        {resposta.time}ms
                                    </span>
                                    {resposta.size !== undefined && (
                                        <span className="resposta-painel__metrica" title="Tamanho do corpo">
                                            {tamanhoLegivel(resposta.size)}
                                        </span>
                                    )}
                                </div>
                                <div className="resposta-painel__acoes">
                                    <button
                                        className="btn btn-secondary resposta-painel__botao resposta-painel__botao--perigo"
                                        onClick={() => {
                                            setResposta(null);
                                            setLogs([]);
                                        }}
                                        title="Limpar"
                                    >
                                        <Trash2 size={13} />
                                    </button>
                                    <button
                                        className="btn btn-secondary resposta-painel__botao"
                                        onClick={() => copiar(resposta)}
                                        title="Copiar"
                                    >
                                        {copiado ? <Check size={13} className="text-success" /> : <Copy size={13} />}
                                    </button>
                                    <button
                                        className="btn btn-secondary resposta-painel__botao"
                                        onClick={() => void baixar(resposta)}
                                        title="Download"
                                    >
                                        <Download size={13} />
                                    </button>
                                </div>
                            </div>
                            <div className="resposta-painel__corpo">
                                <VisualizadorResposta resposta={resposta} aoBaixar={() => void baixar(resposta)} />
                            </div>
                        </>
                    ) : (
                        <EstadoVazio icone={<Send size={22} />} texto="Envie uma requisição para ver a resposta" />
                    )}
                </div>
            )}

            {abaAtiva === 'headers' && (
                <div className="response-panel body-content resposta-painel__headers">
                    {resposta?.headers ? (
                        <div className="glass-panel resposta-painel__tabela">
                            <div className="headers-grid header-row-title resposta-painel__linha resposta-painel__linha--titulo">
                                <div>Chave</div>
                                <div>Valor</div>
                            </div>
                            <div className="resposta-painel__linhas">
                                {Object.entries(resposta.headers).map(([chave, valor]) => (
                                    <div key={chave} className="headers-grid resposta-painel__linha">
                                        <div className="resposta-painel__chave">{chave}</div>
                                        <div className="resposta-painel__valor">{valor}</div>
                                    </div>
                                ))}
                            </div>
                        </div>
                    ) : (
                        <EstadoVazio icone={<Network size={22} />} texto="Headers aparecem após enviar a requisição" />
                    )}
                </div>
            )}

            {abaAtiva === 'tests' && (
                <div className="response-panel body-content">
                    <ResultadosTestes testes={testes} />
                </div>
            )}
        </div>
    );
};
// #endregion
