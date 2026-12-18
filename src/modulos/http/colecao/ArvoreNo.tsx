import { useState } from 'react';
import {
    ChevronDown,
    ChevronRight,
    CopyPlus,
    Database,
    Edit2,
    FilePlus,
    Folder,
    Globe,
    MoreHorizontal,
    Trash2,
} from 'lucide-react';
import type { CollectionNode } from '../http.tipos';

// #region Tipos
export type PosicaoSoltar = 'antes' | 'depois' | 'dentro';

// Ações que um nó da árvore dispara.
export interface AcoesDoNo {
    selecionar: (id: string) => void;
    alternar: (id: string) => void;
    renomear: (id: string, nome: string) => void;
    pedirExclusao: (no: CollectionNode) => void;
    duplicar: (id: string) => void;
    novaRequisicao: (id: string) => void;
    novoWebSocket: (id: string) => void;
    novaPasta: (id: string) => void;
    soltar: (alvoId: string, posicao: PosicaoSoltar) => void;
    arrastar: (id: string | null) => void;
}

interface PropsNo {
    no: CollectionNode;
    profundidade: number;
    ativoId: string | null;
    arrastandoId: string | null;
    menuAbertoId: string | null;
    aoAbrirMenu: (id: string | null) => void;
    acoes: AcoesDoNo;
}
// #endregion

// #region Auxiliares
// Posição do cursor sobre o item: terço de cima, meio (só pastas) ou terço de baixo.
const posicaoNoItem = (e: React.DragEvent<HTMLDivElement>, aceitaDentro: boolean): PosicaoSoltar => {
    const caixa = e.currentTarget.getBoundingClientRect();
    const y = e.clientY - caixa.top;
    if (y < caixa.height / 3) return 'antes';
    if (aceitaDentro && y < (caixa.height * 2) / 3) return 'dentro';
    return 'depois';
};

// Classe de destaque durante o arrasto (mantém as classes antigas de CSS).
const CLASSE_SOLTAR: Record<PosicaoSoltar, string> = {
    antes: 'drag-over-top',
    depois: 'drag-over-bottom',
    dentro: 'drag-over-inside',
};
// #endregion

// #region Nó da árvore
// Item da árvore com expandir, renomear, menu de ações e arrastar e soltar.
export const ArvoreNo = ({ no, profundidade, ativoId, arrastandoId, menuAbertoId, aoAbrirMenu, acoes }: PropsNo) => {
    const [renomeando, setRenomeando] = useState(false);
    const [nome, setNome] = useState(no.name);
    const [alvoSoltar, setAlvoSoltar] = useState<PosicaoSoltar | null>(null);
    const ehAgrupador = no.type !== 'request';
    const activeEnv = no.workspaceConfig?.environments.find((e) => e.id === no.workspaceConfig?.activeEnvironmentId);

    // Entra no modo de renomear com o nome atual.
    const comecarRenomear = () => {
        setNome(no.name);
        setRenomeando(true);
        aoAbrirMenu(null);
    };

    // Confirma o novo nome.
    const confirmarNome = () => {
        setRenomeando(false);
        if (nome.trim() && nome !== no.name) acoes.renomear(no.id, nome);
    };

    // Executa uma ação do menu e fecha o menu.
    const doMenu = (acao: () => void) => () => {
        acao();
        aoAbrirMenu(null);
    };

    return (
        <>
            <div
                className={[
                    'tree-item',
                    'arvore-no',
                    no.type === 'workspace' ? 'workspace-node' : '',
                    ativoId === no.id ? 'active-node' : '',
                    arrastandoId === no.id ? 'arvore-no--arrastando' : '',
                    alvoSoltar ? CLASSE_SOLTAR[alvoSoltar] : '',
                ].join(' ')}
                style={{ paddingLeft: profundidade * 14 + 8 }}
                draggable={!renomeando}
                onDragStart={(e) => {
                    e.dataTransfer.effectAllowed = 'move';
                    e.dataTransfer.setData('text/plain', no.id);
                    acoes.arrastar(no.id);
                }}
                onDragEnd={() => {
                    setAlvoSoltar(null);
                    acoes.arrastar(null);
                }}
                onDragOver={(e) => {
                    if (!arrastandoId || arrastandoId === no.id) return;
                    e.preventDefault();
                    e.stopPropagation();
                    setAlvoSoltar(posicaoNoItem(e, ehAgrupador));
                }}
                onDragLeave={() => setAlvoSoltar(null)}
                onDrop={(e) => {
                    e.preventDefault();
                    e.stopPropagation();
                    setAlvoSoltar(null);
                    acoes.soltar(no.id, posicaoNoItem(e, ehAgrupador));
                }}
                onClick={() => {
                    acoes.selecionar(no.id);
                    aoAbrirMenu(null);
                }}
            >
                <div className="tree-item-content">
                    {ehAgrupador && (
                        <span
                            className="expander-icon"
                            role="button"
                            aria-label={no.expanded ? 'Recolher' : 'Expandir'}
                            onClick={(e) => {
                                e.stopPropagation();
                                acoes.alternar(no.id);
                            }}
                        >
                            {no.expanded ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
                        </span>
                    )}

                    {no.type === 'workspace' && <Database size={14} className="text-accent arvore-no__icone" />}
                    {no.type === 'folder' && <Folder size={14} className="text-accent arvore-no__icone" />}
                    {no.type === 'request' && (
                        <span className={`method-tag method-${no.request?.method}`}>{no.request?.method}</span>
                    )}

                    {no.type === 'workspace' && (
                        <span className={`workspace-env-badge ${activeEnv ? '' : 'no-env'}`}>
                            <span className="env-dot" />
                            {activeEnv ? activeEnv.name : 'Sem Amb.'}
                        </span>
                    )}

                    {renomeando ? (
                        <input
                            autoFocus
                            className="rename-input"
                            value={nome}
                            aria-label="Novo nome"
                            onClick={(e) => e.stopPropagation()}
                            onChange={(e) => setNome(e.target.value)}
                            onKeyDown={(e) => {
                                if (e.key === 'Enter') confirmarNome();
                                if (e.key === 'Escape') setRenomeando(false);
                            }}
                            onBlur={confirmarNome}
                        />
                    ) : (
                        <span
                            className={`node-name ${no.type === 'folder' ? 'folder-label' : ''}`}
                            title={no.name}
                            onDoubleClick={(e) => {
                                e.stopPropagation();
                                comecarRenomear();
                            }}
                        >
                            {no.name}
                        </span>
                    )}
                </div>

                <div className="tree-item-menu-trigger">
                    <button
                        className="icon-btn"
                        title="Opções"
                        onClick={(e) => {
                            e.stopPropagation();
                            aoAbrirMenu(menuAbertoId === no.id ? null : no.id);
                        }}
                    >
                        <MoreHorizontal size={14} />
                    </button>
                </div>

                {menuAbertoId === no.id && (
                    <div className="tree-dropdown-menu" onClick={(e) => e.stopPropagation()}>
                        {ehAgrupador && (
                            <>
                                <button onClick={doMenu(() => acoes.novaRequisicao(no.id))}>
                                    <FilePlus size={13} /> Nova Requisição
                                </button>
                                <button onClick={doMenu(() => acoes.novoWebSocket(no.id))}>
                                    <Globe size={13} /> Nova Conexão WS
                                </button>
                                <button onClick={doMenu(() => acoes.novaPasta(no.id))}>
                                    <Folder size={13} /> Nova Pasta
                                </button>
                            </>
                        )}
                        {no.type === 'request' && (
                            <button onClick={doMenu(() => acoes.duplicar(no.id))}>
                                <CopyPlus size={13} /> Duplicar
                            </button>
                        )}
                        <button onClick={comecarRenomear}>
                            <Edit2 size={12} /> Renomear
                        </button>
                        <button className="danger" onClick={doMenu(() => acoes.pedirExclusao(no))}>
                            <Trash2 size={13} /> Excluir
                        </button>
                    </div>
                )}
            </div>

            {ehAgrupador && no.expanded && no.children && (
                <div className="tree-children-container">
                    {no.children.map((filho) => (
                        <ArvoreNo
                            key={filho.id}
                            no={filho}
                            profundidade={profundidade + 1}
                            ativoId={ativoId}
                            arrastandoId={arrastandoId}
                            menuAbertoId={menuAbertoId}
                            aoAbrirMenu={aoAbrirMenu}
                            acoes={acoes}
                        />
                    ))}
                </div>
            )}
        </>
    );
};
// #endregion
