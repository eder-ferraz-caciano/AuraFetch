import { useState } from 'react';
import { CheckCircle2, Download, ListChecks, Loader2, Play, Square, X, XCircle } from 'lucide-react';
import { Modal } from '../../../componentes/Modal';
import { EstadoVazio } from '../../../componentes/EstadoVazio';
import { useHttp } from '../http.estado';
import { useRunner } from './useRunner';
import { OPCOES_PADRAO, linhaFalhou, resumir, type OpcoesRunner } from './runner';
import { salvarArquivo } from '../../../compartilhado/salvarArquivo';
import { mensagemDeErro } from '../../../compartilhado/erro';
import type { CollectionNode } from '../http.tipos';
import './RunnerModal.css';

// #region Runner
// Executa em sequência as requisições de uma pasta/workspace e mostra o relatório.
export const RunnerModal = ({ raiz, aoFechar }: { raiz: CollectionNode; aoFechar: () => void }) => {
    const { addLog } = useHttp();
    const { requisicoes, linhas, rodando, atual, iniciar, parar } = useRunner(raiz);
    const [opcoes, setOpcoes] = useState<OpcoesRunner>(OPCOES_PADRAO);
    const resumo = resumir(linhas);

    // Altera uma opção.
    const mudar = (mudancas: Partial<OpcoesRunner>) => setOpcoes((o) => ({ ...o, ...mudancas }));

    // Fecha, parando antes se estiver rodando.
    const fechar = () => {
        parar();
        aoFechar();
    };

    // Exporta o relatório em JSON.
    const exportar = async () => {
        try {
            const conteudo = JSON.stringify(
                { origem: raiz.name, data: new Date().toISOString(), opcoes, resumo, linhas },
                null,
                2,
            );
            const destino = await salvarArquivo(
                conteudo,
                `runner_${raiz.name.replace(/[^a-z0-9]/gi, '_').toLowerCase()}.json`,
                'application/json',
                {
                    nome: 'Relatório do Runner',
                    extensao: 'json',
                },
            );
            if (destino) addLog('success', 'Relatório do runner exportado.');
        } catch (erro) {
            addLog('error', `Falha ao exportar relatório: ${mensagemDeErro(erro)}`);
        }
    };

    return (
        <Modal aberto aoFechar={fechar} largura="grande">
            <div className="runner__cabecalho">
                <h3 className="runner__titulo">
                    <ListChecks size={18} className="text-accent" /> Executar: {raiz.name}
                </h3>
                <button className="btn-icon" onClick={fechar} title="Fechar">
                    <X size={16} />
                </button>
            </div>

            <div className="runner__opcoes">
                <label className="runner__opcao">
                    Iterações
                    <input
                        type="number"
                        min={1}
                        max={100}
                        className="text-input runner__numero"
                        value={opcoes.iteracoes}
                        disabled={rodando}
                        onChange={(e) => mudar({ iteracoes: Math.min(100, Math.max(1, Number(e.target.value))) })}
                    />
                </label>
                <label className="runner__opcao">
                    Atraso (ms)
                    <input
                        type="number"
                        min={0}
                        className="text-input runner__numero"
                        value={opcoes.atrasoMs}
                        disabled={rodando}
                        onChange={(e) => mudar({ atrasoMs: Math.max(0, Number(e.target.value)) })}
                    />
                </label>
                <label className="runner__opcao runner__opcao--caixa">
                    <input
                        type="checkbox"
                        checked={opcoes.rodarScriptsDasPastas}
                        disabled={rodando}
                        onChange={(e) => mudar({ rodarScriptsDasPastas: e.target.checked })}
                    />
                    Rodar scripts das pastas antes
                </label>
                <label className="runner__opcao runner__opcao--caixa">
                    <input
                        type="checkbox"
                        checked={opcoes.pararNaFalha}
                        disabled={rodando}
                        onChange={(e) => mudar({ pararNaFalha: e.target.checked })}
                    />
                    Parar na primeira falha
                </label>
                <div className="runner__botoes">
                    {rodando ? (
                        <button className="btn btn-danger" onClick={parar}>
                            <Square size={14} fill="currentColor" /> Parar
                        </button>
                    ) : (
                        <button
                            className="btn btn-primary"
                            onClick={() => void iniciar(opcoes)}
                            disabled={requisicoes.length === 0}
                        >
                            <Play size={14} fill="currentColor" /> Iniciar ({requisicoes.length})
                        </button>
                    )}
                    <button
                        className="btn btn-secondary"
                        onClick={() => void exportar()}
                        disabled={rodando || linhas.length === 0}
                        title="Exportar relatório"
                    >
                        <Download size={14} />
                    </button>
                </div>
            </div>

            {linhas.length > 0 && (
                <div className="runner__resumo" data-testid="runner-resumo">
                    <span className="runner__numero-resumo runner__numero-resumo--ok">{resumo.sucesso} ok</span>
                    <span className={`runner__numero-resumo ${resumo.falhas ? 'runner__numero-resumo--falha' : ''}`}>
                        {resumo.falhas} falhas
                    </span>
                    <span className="runner__numero-resumo">
                        Testes {resumo.testesPassaram}/{resumo.testesTotal}
                    </span>
                    <span className="runner__numero-resumo">Média {resumo.tempoMedioMs}ms</span>
                </div>
            )}

            <div className="runner__tabela">
                {requisicoes.length === 0 ? (
                    <EstadoVazio icone={<ListChecks size={22} />} texto="Nenhuma requisição HTTP aqui para executar." />
                ) : linhas.length === 0 && !rodando ? (
                    <ol className="runner__fila">
                        {requisicoes.map((r) => (
                            <li key={r.id} className="runner__fila-item">
                                <span className={`method-tag method-${r.request?.method}`}>{r.request?.method}</span>{' '}
                                {r.name}
                            </li>
                        ))}
                    </ol>
                ) : (
                    <table className="runner__resultados">
                        <thead>
                            <tr>
                                <th>#</th>
                                <th>Requisição</th>
                                <th>Status</th>
                                <th>Tempo</th>
                                <th>Testes</th>
                            </tr>
                        </thead>
                        <tbody>
                            {linhas.map((l, i) => (
                                <tr
                                    key={`${l.requisicaoId}-${l.iteracao}-${i}`}
                                    className={linhaFalhou(l) ? 'runner__linha--falha' : ''}
                                >
                                    <td className="runner__celula-icone">
                                        {linhaFalhou(l) ? <XCircle size={14} /> : <CheckCircle2 size={14} />}
                                    </td>
                                    <td>
                                        <span className={`method-tag method-${l.metodo}`}>{l.metodo}</span> {l.nome}
                                        {opcoes.iteracoes > 1 && (
                                            <span className="runner__iteracao">#{l.iteracao}</span>
                                        )}
                                        <div className="runner__url">{l.erro ?? l.url}</div>
                                        {l.testes
                                            .filter((t) => !t.passou)
                                            .map((t) => (
                                                <div key={t.nome} className="runner__teste-falho">
                                                    {t.nome}: {t.erro}
                                                </div>
                                            ))}
                                    </td>
                                    <td className="runner__status">{l.status || 'ERR'}</td>
                                    <td className="runner__tempo">{l.tempoMs}ms</td>
                                    <td>
                                        {l.testes.length
                                            ? `${l.testes.filter((t) => t.passou).length}/${l.testes.length}`
                                            : '—'}
                                    </td>
                                </tr>
                            ))}
                            {rodando && atual && (
                                <tr className="runner__linha--rodando">
                                    <td className="runner__celula-icone">
                                        <Loader2 size={14} className="runner__girando" />
                                    </td>
                                    <td colSpan={4}>{requisicoes.find((r) => r.id === atual)?.name}</td>
                                </tr>
                            )}
                        </tbody>
                    </table>
                )}
            </div>
        </Modal>
    );
};
// #endregion
