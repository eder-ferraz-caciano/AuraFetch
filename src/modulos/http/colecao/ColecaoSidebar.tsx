import { useEffect, useMemo, useState } from 'react';
import { AlertTriangle, Database, Download, Upload } from 'lucide-react';
import { Modal } from '../../../componentes/Modal';
import { useHttp } from '../http.estado';
import { useColecao } from './useColecao';
import { ArvoreNo, type AcoesDoNo } from './ArvoreNo';
import { HistoricoLista } from '../historico/HistoricoLista';
import { acharWorkspace, contarRequisicoes } from './arvore';
import type { CollectionNode } from '../http.tipos';
import './ColecaoSidebar.css';

// #region Filtro
// Mantém só os nós cujo nome (ou de algum descendente) contém o texto; abre os caminhos achados.
const filtrarArvore = (nos: CollectionNode[], busca: string): CollectionNode[] =>
    nos.flatMap((no) => {
        const filhos = no.children ? filtrarArvore(no.children, busca) : [];
        if (no.name.toLowerCase().includes(busca) || filhos.length) {
            return [
                { ...no, children: filhos.length ? filhos : no.children, expanded: filhos.length ? true : no.expanded },
            ];
        }
        return [];
    });
// #endregion

// #region Sidebar da coleção
// Busca, abas Coleções/Histórico, ações de workspace e a árvore.
export const ColecaoSidebar = () => {
    const { colecao, globais, noAtivoId, selecionarNo } = useHttp();
    const colecaoAcoes = useColecao();
    const [aba, setAba] = useState<'collection' | 'history'>('collection');
    const [busca, setBusca] = useState('');
    const [menuAbertoId, setMenuAbertoId] = useState<string | null>(null);
    const [arrastandoId, setArrastandoId] = useState<string | null>(null);
    const [excluindo, setExcluindo] = useState<CollectionNode | null>(null);
    const [criandoWorkspace, setCriandoWorkspace] = useState(false);
    const [nomeWorkspace, setNomeWorkspace] = useState('');

    const arvoreVisivel = useMemo(
        () => (busca.trim() ? filtrarArvore(colecao, busca.trim().toLowerCase()) : colecao),
        [colecao, busca],
    );
    const workspaceAtivo =
        (noAtivoId ? acharWorkspace(colecao, noAtivoId) : null) ?? colecao.find((n) => n.type === 'workspace') ?? null;
    const historico = workspaceAtivo?.workspaceConfig?.history ?? [];

    // Fecha o menu "..." ao clicar fora ou apertar Esc.
    useEffect(() => {
        if (!menuAbertoId) return;
        const fechar = () => setMenuAbertoId(null);
        const aoTeclar = (e: KeyboardEvent) => e.key === 'Escape' && fechar();
        document.addEventListener('click', fechar);
        document.addEventListener('keydown', aoTeclar);
        return () => {
            document.removeEventListener('click', fechar);
            document.removeEventListener('keydown', aoTeclar);
        };
    }, [menuAbertoId]);

    // Ações repassadas para cada nó.
    const acoes: AcoesDoNo = {
        selecionar: selecionarNo,
        alternar: colecaoAcoes.alternarExpansao,
        renomear: colecaoAcoes.renomear,
        pedirExclusao: setExcluindo,
        duplicar: colecaoAcoes.duplicar,
        novaRequisicao: colecaoAcoes.adicionarRequisicao,
        novoWebSocket: colecaoAcoes.adicionarWebSocket,
        novaPasta: colecaoAcoes.adicionarPasta,
        arrastar: setArrastandoId,
        soltar: (alvoId, posicao) => {
            if (arrastandoId) colecaoAcoes.mover(arrastandoId, alvoId, posicao);
            setArrastandoId(null);
        },
    };

    // Cria o workspace digitado.
    const criarWorkspace = () => {
        if (!nomeWorkspace.trim()) return;
        colecaoAcoes.adicionarWorkspace(nomeWorkspace);
        setNomeWorkspace('');
        setCriandoWorkspace(false);
    };

    return (
        <div className="colecao-sidebar">
            <div className="colecao-sidebar__topo">
                <h2 className="app-title colecao-sidebar__logo" onClick={() => selecionarNo(null)}>
                    <span className="highlight">Aura</span>Fetch
                </h2>
                <label className="colecao-sidebar__rotulo-busca">
                    Pesquisar
                    <input
                        type="text"
                        value={busca}
                        onChange={(e) => setBusca(e.target.value)}
                        placeholder="Buscar requisição, pasta..."
                        className="text-input colecao-sidebar__busca"
                    />
                </label>
            </div>

            <div className="colecao-sidebar__abas" role="tablist">
                {(
                    [
                        { chave: 'collection', rotulo: 'Coleções', contador: contarRequisicoes(colecao) },
                        { chave: 'history', rotulo: 'Histórico', contador: historico.length },
                    ] as const
                ).map((a) => (
                    <button
                        key={a.chave}
                        role="tab"
                        aria-selected={aba === a.chave}
                        className={`colecao-sidebar__aba ${aba === a.chave ? 'colecao-sidebar__aba--ativa' : ''}`}
                        onClick={() => setAba(a.chave)}
                    >
                        {a.rotulo}
                        {a.contador > 0 && <span className="colecao-sidebar__contador">{a.contador}</span>}
                    </button>
                ))}
            </div>

            {aba === 'collection' ? (
                <>
                    <div className="colecao-sidebar__acoes">
                        <div className="sidebar-actions">
                            <button
                                className="btn-icon colecao-sidebar__acao"
                                onClick={() => setCriandoWorkspace(true)}
                                title="Novo Workspace"
                            >
                                <Database size={14} />
                            </button>
                            <button
                                className="btn-icon colecao-sidebar__acao"
                                onClick={() => void colecaoAcoes.exportar(globais)}
                                title="Exportar"
                            >
                                <Download size={14} />
                            </button>
                            <label className="btn-icon colecao-sidebar__acao" title="Importar">
                                <Upload size={14} />
                                <input
                                    type="file"
                                    accept=".json,application/json"
                                    hidden
                                    onChange={(e) => {
                                        const arquivo = e.target.files?.[0];
                                        if (arquivo) void colecaoAcoes.importar(arquivo);
                                        e.target.value = '';
                                    }}
                                />
                            </label>
                        </div>
                    </div>

                    {criandoWorkspace && (
                        <div className="colecao-sidebar__novo-workspace">
                            <input
                                className="text-input colecao-sidebar__nome-workspace"
                                placeholder="Nome do workspace..."
                                value={nomeWorkspace}
                                autoFocus
                                onChange={(e) => setNomeWorkspace(e.target.value)}
                                onKeyDown={(e) => {
                                    if (e.key === 'Enter') criarWorkspace();
                                    if (e.key === 'Escape') {
                                        setCriandoWorkspace(false);
                                        setNomeWorkspace('');
                                    }
                                }}
                            />
                            <button className="btn btn-primary colecao-sidebar__ok" onClick={criarWorkspace}>
                                OK
                            </button>
                        </div>
                    )}

                    <div
                        className="sidebar-tree-container colecao-sidebar__arvore"
                        onDragOver={(e) => arrastandoId && e.preventDefault()}
                        onDrop={(e) => {
                            e.preventDefault();
                            if (arrastandoId) colecaoAcoes.mover(arrastandoId, null, 'depois');
                            setArrastandoId(null);
                        }}
                    >
                        {arvoreVisivel.map((no) => (
                            <ArvoreNo
                                key={no.id}
                                no={no}
                                profundidade={0}
                                ativoId={noAtivoId}
                                arrastandoId={arrastandoId}
                                menuAbertoId={menuAbertoId}
                                aoAbrirMenu={setMenuAbertoId}
                                acoes={acoes}
                            />
                        ))}
                        {busca.trim() && arvoreVisivel.length === 0 && (
                            <div className="colecao-sidebar__sem-resultado">Nenhum resultado encontrado.</div>
                        )}
                        <div className="colecao-sidebar__folga" />
                    </div>
                </>
            ) : (
                <HistoricoLista workspace={workspaceAtivo} historico={historico} aoAbrir={selecionarNo} />
            )}

            <Modal aberto={!!excluindo} aoFechar={() => setExcluindo(null)}>
                <div className="colecao-sidebar__alerta">
                    <AlertTriangle size={28} />
                    <h3>Confirmar exclusão</h3>
                </div>
                <p className="colecao-sidebar__texto-alerta">
                    O item <strong>"{excluindo?.name}"</strong> será excluído permanentemente. Pastas e itens aninhados
                    também serão removidos.
                </p>
                <div className="colecao-sidebar__botoes-alerta">
                    <button className="btn btn-secondary" onClick={() => setExcluindo(null)}>
                        Cancelar
                    </button>
                    <button
                        className="btn btn-danger"
                        onClick={() => {
                            if (excluindo) colecaoAcoes.excluir(excluindo.id);
                            setExcluindo(null);
                        }}
                    >
                        Excluir
                    </button>
                </div>
            </Modal>
        </div>
    );
};
// #endregion
