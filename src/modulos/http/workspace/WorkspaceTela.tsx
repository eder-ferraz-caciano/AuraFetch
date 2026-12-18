import { useState } from 'react';
import { BarChart3, Check, Database, Folder, Globe, Layers, ListChecks, Plus, Settings, Trash2 } from 'lucide-react';
import { Abas } from '../../../componentes/Abas';
import { EstadoVazio } from '../../../componentes/EstadoVazio';
import { TabelaChaveValor } from '../../../componentes/TabelaChaveValor';
import { useHttp } from '../http.estado';
import { useColecao } from '../colecao/useColecao';
import { useAmbientes } from '../ambiente/useAmbientes';
import { RunnerModal } from '../runner/RunnerModal';
import type { CollectionNode } from '../http.tipos';
import './WorkspaceTela.css';

type AbaWorkspace = 'environments' | 'globals' | 'summary';

// #region Tela do workspace
// Ambientes, variáveis globais, resumo e configurações do workspace.
export const WorkspaceTela = ({ workspace }: { workspace: CollectionNode }) => {
    const { globais, setGlobais, timeoutMs, setTimeoutMs } = useHttp();
    const { adicionarRequisicao, adicionarWebSocket, adicionarPasta } = useColecao();
    const { ativarAmbiente, criarAmbiente, excluirAmbiente, alterarAmbiente } = useAmbientes();
    const [aba, setAba] = useState<AbaWorkspace>('environments');
    const [editandoId, setEditandoId] = useState<string | null>(null);
    const [runnerAberto, setRunnerAberto] = useState(false);

    const config = workspace.workspaceConfig;
    const ambientes = config?.environments ?? [];
    const editando = ambientes.find((e) => e.id === editandoId);

    return (
        <div className="workspace-tela fade-in">
            <div className="workspace-tela__cabecalho">
                <h1 className="workspace-tela__titulo">
                    <Database size={22} className="text-accent" /> {workspace.name}
                </h1>
                <div className="workspace-tela__acoes">
                    <button
                        className="btn btn-secondary workspace-tela__botao"
                        onClick={() => adicionarRequisicao(workspace.id)}
                    >
                        <Plus size={14} /> HTTP
                    </button>
                    <button
                        className="btn btn-secondary workspace-tela__botao"
                        onClick={() => adicionarWebSocket(workspace.id)}
                    >
                        <Globe size={14} /> WS
                    </button>
                    <button
                        className="btn btn-secondary workspace-tela__botao"
                        onClick={() => adicionarPasta(workspace.id)}
                    >
                        <Folder size={14} /> Pasta
                    </button>
                    <button
                        className="btn btn-primary workspace-tela__botao"
                        onClick={() => setRunnerAberto(true)}
                        title="Executar todas as requisições do workspace"
                    >
                        <ListChecks size={14} /> Runner
                    </button>
                </div>
            </div>

            <Abas
                estilo="config"
                ativa={aba}
                aoEscolher={setAba}
                abas={[
                    {
                        chave: 'environments',
                        rotulo: (
                            <>
                                <Layers size={14} /> Ambientes
                            </>
                        ),
                        contador: ambientes.length || '0',
                    },
                    {
                        chave: 'globals',
                        rotulo: (
                            <>
                                <Globe size={14} /> Variáveis Globais
                            </>
                        ),
                        contador: globais.length || '0',
                    },
                    {
                        chave: 'summary',
                        rotulo: (
                            <>
                                <Database size={14} /> Resumo
                            </>
                        ),
                    },
                ]}
            />

            <div className="workspace-tela__conteudo">
                {aba === 'environments' && (
                    <div className="ws-env-layout fade-in">
                        <div className="ws-env-sidebar">
                            <div className="ws-env-sidebar-header">
                                <span>Ambientes</span>
                                <button
                                    className="btn-icon workspace-tela__mini"
                                    onClick={() => setEditandoId(criarAmbiente(workspace.id))}
                                    title="Novo Ambiente"
                                >
                                    <Plus size={14} />
                                </button>
                            </div>
                            {ambientes.map((env) => {
                                const ativo = env.id === config?.activeEnvironmentId;
                                return (
                                    <div
                                        key={env.id}
                                        className={`ws-env-item ${editandoId === env.id ? 'active' : ''}`}
                                        onClick={() => setEditandoId(env.id)}
                                    >
                                        <button
                                            className={`env-active-dot workspace-tela__ponto ${ativo ? 'workspace-tela__ponto--ativo' : ''}`}
                                            title={ativo ? 'Ambiente ativo (clique p/ desativar)' : 'Clique p/ ativar'}
                                            onClick={(e) => {
                                                e.stopPropagation();
                                                ativarAmbiente(workspace.id, ativo ? null : env.id);
                                            }}
                                        />
                                        <span className="workspace-tela__nome-ambiente">{env.name}</span>
                                        {ativo && <Check size={12} className="text-success" />}
                                    </div>
                                );
                            })}
                            {ambientes.length === 0 && (
                                <EstadoVazio
                                    tamanho="pequeno"
                                    icone={<Layers size={16} />}
                                    texto="Nenhum ambiente criado."
                                />
                            )}
                        </div>

                        <div className="ws-env-editor">
                            {!editando ? (
                                <EstadoVazio
                                    icone={<Layers size={20} />}
                                    texto="Selecione um ambiente para editar variáveis."
                                />
                            ) : (
                                <div className="fade-in">
                                    <div className="ws-env-editor-header">
                                        <input
                                            className="text-input"
                                            value={editando.name}
                                            aria-label="Nome do ambiente"
                                            onChange={(e) =>
                                                alterarAmbiente(workspace.id, editando.id, { name: e.target.value })
                                            }
                                        />
                                        <button
                                            className={`btn ${editando.id === config?.activeEnvironmentId ? 'btn-primary' : 'btn-secondary'} workspace-tela__botao`}
                                            onClick={() =>
                                                ativarAmbiente(
                                                    workspace.id,
                                                    editando.id === config?.activeEnvironmentId ? null : editando.id,
                                                )
                                            }
                                        >
                                            {editando.id === config?.activeEnvironmentId ? (
                                                <>
                                                    <Check size={13} /> Ativo
                                                </>
                                            ) : (
                                                'Ativar'
                                            )}
                                        </button>
                                        <button
                                            className="btn-icon danger"
                                            title="Excluir este ambiente"
                                            onClick={() => {
                                                excluirAmbiente(workspace.id, editando.id);
                                                setEditandoId(null);
                                            }}
                                        >
                                            <Trash2 size={16} />
                                        </button>
                                    </div>
                                    <TabelaChaveValor
                                        titulo="Variáveis do Ambiente"
                                        linhas={editando.variables}
                                        aoMudar={(variables) =>
                                            alterarAmbiente(workspace.id, editando.id, { variables })
                                        }
                                        limparChave={(c) => c.replace(/[{}]/g, '')}
                                    />
                                    <p className="workspace-tela__nota">
                                        Use <code>{'{{chave}}'}</code> nas URLs, headers e body para referenciar
                                        variáveis.
                                        <br />
                                        Variáveis do ambiente sobrescrevem as globais.
                                    </p>
                                </div>
                            )}
                        </div>
                    </div>
                )}

                {aba === 'globals' && (
                    <div className="workspace-tela__globais fade-in">
                        <h3 className="workspace-tela__subtitulo">
                            <Globe size={16} className="text-accent" /> Variáveis Globais{' '}
                            <span className="badge">G</span>
                        </h3>
                        <p className="workspace-tela__descricao">
                            Variáveis globais são acessíveis em todos os workspaces e ambientes. Ambientes específicos
                            podem sobrescrever estas chaves.
                        </p>
                        <TabelaChaveValor
                            linhas={globais}
                            aoMudar={setGlobais}
                            limparChave={(c) => c.replace(/[{}]/g, '')}
                        />
                    </div>
                )}

                {aba === 'summary' && (
                    <div className="workspace-tela__resumo fade-in">
                        <div className="glass-panel workspace-tela__cartao">
                            <h3 className="workspace-tela__subtitulo">
                                <BarChart3 size={16} className="text-accent" /> Resumo do Workspace
                            </h3>
                            <div className="workspace-tela__numeros">
                                {[
                                    { valor: workspace.children?.length ?? 0, rotulo: 'Itens na Raiz', cor: 'acento' },
                                    { valor: ambientes.length, rotulo: 'Ambientes', cor: 'sucesso' },
                                    { valor: config?.history.length ?? 0, rotulo: 'No Histórico', cor: 'neutro' },
                                ].map((n) => (
                                    <div key={n.rotulo} className="workspace-tela__numero">
                                        <div className="workspace-tela__numero-rotulo">{n.rotulo}</div>
                                        <div
                                            className={`workspace-tela__numero-valor workspace-tela__numero-valor--${n.cor}`}
                                        >
                                            {n.valor}
                                        </div>
                                    </div>
                                ))}
                            </div>
                        </div>
                        <div className="glass-panel workspace-tela__cartao workspace-tela__config">
                            <Settings size={14} className="text-accent" />
                            <span className="workspace-tela__config-rotulo">Timeout de requisições</span>
                            <input
                                type="number"
                                min={1}
                                className="text-input workspace-tela__timeout"
                                value={timeoutMs / 1000}
                                aria-label="Timeout em segundos"
                                onChange={(e) => setTimeoutMs(Math.max(1, Number(e.target.value)) * 1000)}
                            />
                            <span className="workspace-tela__unidade">seg</span>
                        </div>
                    </div>
                )}
            </div>

            {runnerAberto && <RunnerModal raiz={workspace} aoFechar={() => setRunnerAberto(false)} />}
        </div>
    );
};
// #endregion
