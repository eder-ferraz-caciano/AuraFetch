import React, { useState, useMemo } from 'react';
import { Copy, Trash2, Columns2, AlignLeft, BookOpen } from 'lucide-react';
import './TextDiffTool.css';

interface TextDiffToolProps {
    onBack?: () => void;
}

type ViewMode = 'unified' | 'side';
type DiffType = 'equal' | 'add' | 'remove';

interface DiffLine {
    type: DiffType;
    oldNum?: number;
    newNum?: number;
    text: string;
}

function computeDiff(oldLines: string[], newLines: string[]): DiffLine[] {
    const m = oldLines.length;
    const n = newLines.length;

    if (m === 0 && n === 0) return [];
    if (m === 0) return newLines.map((t, i) => ({ type: 'add' as DiffType, newNum: i + 1, text: t }));
    if (n === 0) return oldLines.map((t, i) => ({ type: 'remove' as DiffType, oldNum: i + 1, text: t }));

    const dp: number[][] = Array.from({ length: m + 1 }, () => new Array(n + 1).fill(0));
    for (let i = 1; i <= m; i++) {
        for (let j = 1; j <= n; j++) {
            dp[i][j] =
                oldLines[i - 1] === newLines[j - 1] ? dp[i - 1][j - 1] + 1 : Math.max(dp[i - 1][j], dp[i][j - 1]);
        }
    }

    const result: DiffLine[] = [];
    let i = m,
        j = n;
    while (i > 0 || j > 0) {
        if (i > 0 && j > 0 && oldLines[i - 1] === newLines[j - 1]) {
            result.push({ type: 'equal', oldNum: i, newNum: j, text: oldLines[i - 1] });
            i--;
            j--;
        } else if (j > 0 && (i === 0 || dp[i][j - 1] >= dp[i - 1][j])) {
            result.push({ type: 'add', newNum: j, text: newLines[j - 1] });
            j--;
        } else {
            result.push({ type: 'remove', oldNum: i, text: oldLines[i - 1] });
            i--;
        }
    }
    return result.reverse();
}

const EXAMPLE_OLD = `{
  "nome": "AuraFetch",
  "versao": "1.2.0",
  "descricao": "Cliente HTTP desktop",
  "autor": "Eder Ferraz",
  "licenca": "MIT",
  "dependencias": {
    "react": "^18.2.0",
    "tauri": "^1.5.0"
  }
}`;

const EXAMPLE_NEW = `{
  "nome": "AuraFetch",
  "versao": "1.3.2",
  "descricao": "Cliente HTTP desktop com DevTools",
  "autor": "Eder Ferraz",
  "licenca": "MIT",
  "homepage": "https://github.com/ederferraz/aurafetch",
  "dependencias": {
    "react": "^19.2.0",
    "tauri": "^2.0.0",
    "lucide-react": "^0.575.0"
  }
}`;

export const TextDiffTool: React.FC<TextDiffToolProps> = () => {
    const [oldText, setOldText] = useState('');
    const [newText, setNewText] = useState('');
    const [viewMode, setViewMode] = useState<ViewMode>('side');
    const [ignoreWhitespace, setIgnoreWhitespace] = useState(false);
    const [copySuccess, setCopySuccess] = useState<string | null>(null);

    const diff = useMemo(() => {
        if (!oldText && !newText) return [];
        const normalize = (s: string) => (ignoreWhitespace ? s.trimEnd() : s);
        const oldLines = oldText.split('\n').map(normalize);
        const newLines = newText.split('\n').map(normalize);
        return computeDiff(oldLines, newLines);
    }, [oldText, newText, ignoreWhitespace]);

    const stats = useMemo(() => {
        let added = 0,
            removed = 0,
            unchanged = 0;
        for (const d of diff) {
            if (d.type === 'add') added++;
            else if (d.type === 'remove') removed++;
            else unchanged++;
        }
        return { added, removed, unchanged, total: diff.length };
    }, [diff]);

    const handleCopy = async (val: string, key: string) => {
        try {
            await navigator.clipboard.writeText(val);
            setCopySuccess(key);
            setTimeout(() => setCopySuccess(null), 2000);
        } catch {
            /* ignore */
        }
    };

    const handleLoadExample = () => {
        setOldText(EXAMPLE_OLD);
        setNewText(EXAMPLE_NEW);
    };

    const handleClear = () => {
        setOldText('');
        setNewText('');
    };

    const unifiedText = diff
        .map((d) => {
            const prefix = d.type === 'add' ? '+' : d.type === 'remove' ? '-' : ' ';
            return `${prefix} ${d.text}`;
        })
        .join('\n');

    const hasDiff = diff.length > 0;
    const hasInput = oldText || newText;

    const tipoClasse = (type: DiffType) => (type === 'add' ? 'adicionada' : type === 'remove' ? 'removida' : '');

    const mod = (base: string, variante: string) => (variante ? `${base} ${base}--${variante}` : base);

    const copiarClasse = (key: string) => mod('text-diff__copiar', copySuccess === key ? 'copiado' : '');

    return (
        <div className="text-diff">
            {/* ── Header: view mode + options ── */}
            <div className="text-diff__barra">
                {[
                    { id: 'side' as ViewMode, label: 'Lado a Lado', icon: <Columns2 size={10} /> },
                    { id: 'unified' as ViewMode, label: 'Unificado', icon: <AlignLeft size={10} /> },
                ].map((m) => (
                    <button
                        key={m.id}
                        onClick={() => setViewMode(m.id)}
                        className={mod('text-diff__modo', viewMode === m.id ? 'ativo' : '')}
                    >
                        {m.icon} {m.label}
                    </button>
                ))}

                <button
                    onClick={() => setIgnoreWhitespace(!ignoreWhitespace)}
                    className={mod('text-diff__opcao', ignoreWhitespace ? 'ativa' : '')}
                >
                    Ignorar Espacos
                </button>

                <div className="text-diff__espaco" />

                <button onClick={handleLoadExample} className="text-diff__acao" title="Carregar exemplo">
                    <BookOpen size={11} />
                </button>

                {hasInput && (
                    <button onClick={handleClear} className="text-diff__acao text-diff__acao--perigo">
                        <Trash2 size={11} />
                    </button>
                )}
            </div>

            {/* ── Input panels ── */}
            <div className="text-diff__entradas">
                <div className="text-diff__painel">
                    <div className="text-diff__painel-cabecalho">
                        <span className="text-diff__painel-titulo">Original</span>
                        {oldText && (
                            <div className="text-diff__painel-acoes">
                                <span className="text-diff__contagem-linhas">{oldText.split('\n').length}ln</span>
                                <button
                                    onClick={() => handleCopy(oldText, 'old')}
                                    className={copiarClasse('old')}
                                    title="Copiar original"
                                >
                                    <Copy size={11} />
                                </button>
                            </div>
                        )}
                    </div>
                    <textarea
                        value={oldText}
                        onChange={(e) => setOldText(e.target.value)}
                        placeholder="Cole o texto original aqui..."
                        spellCheck={false}
                        className="text-diff__texto"
                    />
                </div>

                <div className="text-diff__painel">
                    <div className="text-diff__painel-cabecalho">
                        <span className="text-diff__painel-titulo">Modificado</span>
                        {newText && (
                            <div className="text-diff__painel-acoes">
                                <span className="text-diff__contagem-linhas">{newText.split('\n').length}ln</span>
                                <button
                                    onClick={() => handleCopy(newText, 'new')}
                                    className={copiarClasse('new')}
                                    title="Copiar modificado"
                                >
                                    <Copy size={11} />
                                </button>
                            </div>
                        )}
                    </div>
                    <textarea
                        value={newText}
                        onChange={(e) => setNewText(e.target.value)}
                        placeholder="Cole o texto modificado aqui..."
                        spellCheck={false}
                        className="text-diff__texto"
                    />
                </div>
            </div>

            {/* ── Stats row ── */}
            {hasDiff && (
                <div className="text-diff__estatisticas">
                    <span className="text-diff__estatistica">{stats.total} linhas</span>
                    {stats.added > 0 && (
                        <span className="text-diff__estatistica text-diff__estatistica--adicionada">
                            +{stats.added}
                        </span>
                    )}
                    {stats.removed > 0 && (
                        <span className="text-diff__estatistica text-diff__estatistica--removida">
                            -{stats.removed}
                        </span>
                    )}
                    {stats.unchanged > 0 && <span className="text-diff__estatistica">={stats.unchanged}</span>}
                </div>
            )}

            {/* ── Diff output ── */}
            {hasDiff && (
                <div className="text-diff__painel">
                    <div className="text-diff__painel-cabecalho">
                        <span className="text-diff__painel-titulo">Diferencias</span>
                        <div className="text-diff__painel-acoes">
                            <button
                                onClick={() => handleCopy(unifiedText, 'diff')}
                                className={copiarClasse('diff')}
                                title="Copiar diff"
                            >
                                <Copy size={11} />
                            </button>
                        </div>
                    </div>

                    {viewMode === 'unified' ? (
                        <div className="text-diff__resultado">
                            {diff.map((d, idx) => (
                                <div key={idx} className={mod('text-diff__linha', tipoClasse(d.type))}>
                                    <span className="text-diff__numero">{d.oldNum || ''}</span>
                                    <span className="text-diff__numero text-diff__numero--novo">{d.newNum || ''}</span>
                                    <span className={mod('text-diff__prefixo', tipoClasse(d.type))}>
                                        {d.type === 'add' ? '+' : d.type === 'remove' ? '-' : ' '}
                                    </span>
                                    <span className="text-diff__conteudo">{d.text || ' '}</span>
                                </div>
                            ))}
                        </div>
                    ) : (
                        <div className="text-diff__resultado">
                            {diff.map((d, idx) => (
                                <div key={idx} className="text-diff__linha-dupla">
                                    {/* Left (old) */}
                                    <div
                                        className={`text-diff__lado text-diff__lado--original${
                                            d.type === 'remove'
                                                ? ' text-diff__lado--removida'
                                                : d.type === 'add'
                                                  ? ' text-diff__lado--ausente'
                                                  : ''
                                        }`}
                                    >
                                        <span className="text-diff__numero">{d.oldNum || ''}</span>
                                        <span
                                            className={mod(
                                                'text-diff__conteudo',
                                                d.type === 'remove' ? 'removida' : '',
                                            )}
                                        >
                                            {d.type !== 'add' ? d.text || ' ' : ''}
                                        </span>
                                    </div>

                                    {/* Right (new) */}
                                    <div
                                        className={mod(
                                            'text-diff__lado',
                                            d.type === 'add' ? 'adicionada' : d.type === 'remove' ? 'ausente' : '',
                                        )}
                                    >
                                        <span className="text-diff__numero">{d.newNum || ''}</span>
                                        <span
                                            className={mod('text-diff__conteudo', d.type === 'add' ? 'adicionada' : '')}
                                        >
                                            {d.type !== 'remove' ? d.text || ' ' : ''}
                                        </span>
                                    </div>
                                </div>
                            ))}
                        </div>
                    )}
                </div>
            )}

            {/* ── Empty state ── */}
            {!hasInput && (
                <div className="text-diff__vazio">
                    <div className="text-diff__vazio-icone">
                        <Columns2 size={20} className="text-diff__vazio-svg" />
                    </div>
                    <div className="text-diff__vazio-titulo">Text Diff</div>
                    <div>Cole os textos original e modificado para comparar as diferencas</div>
                </div>
            )}
        </div>
    );
};
