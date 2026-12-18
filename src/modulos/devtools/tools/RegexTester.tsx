import React, { useState, useMemo } from 'react';
import { Copy, FileText, Trash2 } from 'lucide-react';
import './RegexTester.css';

interface RegexTesterProps {
    onBack?: () => void;
}

interface RegexMatch {
    text: string;
    index: number;
    groups: (string | undefined)[];
}

interface Flags {
    g: boolean;
    i: boolean;
    m: boolean;
}

const PRESETS = [
    { name: 'Email', pattern: '^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\\.[a-zA-Z]{2,}$' },
    { name: 'URL', pattern: 'https?:\\/\\/[^\\s]+' },
    { name: 'Numeros', pattern: '\\d+' },
    { name: 'Telefone BR', pattern: '\\(\\d{2}\\) \\d{4,5}-\\d{4}' },
    { name: 'Data BR', pattern: '\\d{2}\\/\\d{2}\\/\\d{4}' },
    { name: 'CEP', pattern: '\\d{5}-?\\d{3}' },
    { name: 'IPv4', pattern: '\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}' },
    { name: 'Hex Color', pattern: '#[0-9a-fA-F]{3,8}' },
];

const FLAG_INFO: { key: keyof Flags; label: string; desc: string }[] = [
    { key: 'g', label: 'g', desc: 'global' },
    { key: 'i', label: 'i', desc: 'case-insensitive' },
    { key: 'm', label: 'm', desc: 'multiline' },
];

export const RegexTester: React.FC<RegexTesterProps> = () => {
    const [pattern, setPattern] = useState('');
    const [text, setText] = useState('');
    const [flags, setFlags] = useState<Flags>({ g: true, i: false, m: false });
    const [copySuccess, setCopySuccess] = useState<string | null>(null);

    // Executa o regex sobre o texto e coleta as correspondencias
    const { matches, error } = useMemo<{ matches: RegexMatch[]; error: string | null }>(() => {
        if (!pattern.trim() || !text.trim()) {
            return { matches: [], error: null };
        }
        try {
            const flagStr = (flags.g ? 'g' : '') + (flags.i ? 'i' : '') + (flags.m ? 'm' : '');
            const regex = new RegExp(pattern, flagStr);
            const found: RegexMatch[] = [];

            if (flags.g) {
                let match: RegExpExecArray | null;
                while ((match = regex.exec(text)) !== null) {
                    found.push({ text: match[0], index: match.index, groups: match.slice(1) });
                }
            } else {
                const match = regex.exec(text);
                if (match) {
                    found.push({ text: match[0], index: match.index, groups: match.slice(1) });
                }
            }
            return { matches: found, error: null };
        } catch {
            return { matches: [], error: 'Padrao invalido' };
        }
    }, [pattern, text, flags]);

    const handleCopy = async (val: string, key: string) => {
        try {
            await navigator.clipboard.writeText(val);
            setCopySuccess(key);
            setTimeout(() => setCopySuccess(null), 2000);
        } catch {
            /* ignore */
        }
    };

    // Build highlighted text
    const buildHighlightedText = (): React.ReactNode => {
        if (!matches.length || !text) return null;
        const parts: React.ReactNode[] = [];
        let lastEnd = 0;
        matches.forEach((m, i) => {
            if (m.index > lastEnd) {
                parts.push(<span key={`t${i}`}>{text.slice(lastEnd, m.index)}</span>);
            }
            parts.push(
                <span key={`m${i}`} className="regex-tester__destaque">
                    {m.text}
                </span>,
            );
            lastEnd = m.index + m.text.length;
        });
        if (lastEnd < text.length) {
            parts.push(<span key="tail">{text.slice(lastEnd)}</span>);
        }
        return parts;
    };

    const copiarClasse = (key: string) =>
        `regex-tester__copiar${copySuccess === key ? ' regex-tester__copiar--copiado' : ''}`;

    const highlighted = buildHighlightedText();

    return (
        <div className="regex-tester">
            {/* ── Presets ── */}
            <div className="regex-tester__presets">
                {PRESETS.map((p, i) => (
                    <button
                        key={i}
                        onClick={() => setPattern(p.pattern)}
                        className={`regex-tester__preset${pattern === p.pattern ? ' regex-tester__preset--ativo' : ''}`}
                    >
                        {p.name}
                    </button>
                ))}
            </div>

            {/* ── Pattern input + flags ── */}
            <div className="regex-tester__painel">
                <div className="regex-tester__painel-cabecalho">
                    <span className="regex-tester__painel-titulo">Padrao Regex</span>
                    <div className="regex-tester__painel-acoes">
                        {/* Flags */}
                        {FLAG_INFO.map((f) => (
                            <button
                                key={f.key}
                                onClick={() => setFlags((prev) => ({ ...prev, [f.key]: !prev[f.key] }))}
                                title={f.desc}
                                className={`regex-tester__flag${flags[f.key] ? ' regex-tester__flag--ativa' : ''}`}
                            >
                                {f.label}
                            </button>
                        ))}

                        {pattern && (
                            <>
                                <div className="regex-tester__divisor" />
                                <button
                                    onClick={() => handleCopy(pattern, 'pattern')}
                                    className={copiarClasse('pattern')}
                                    title="Copiar padrao"
                                >
                                    <Copy size={11} />
                                </button>
                                <button onClick={() => setPattern('')} className="regex-tester__limpar">
                                    <Trash2 size={11} />
                                </button>
                            </>
                        )}
                    </div>
                </div>
                <div className="regex-tester__campo">
                    <span className="regex-tester__delimitador">/</span>
                    <input
                        type="text"
                        value={pattern}
                        onChange={(e) => setPattern(e.target.value)}
                        placeholder="padrao regex..."
                        spellCheck={false}
                        className="regex-tester__entrada"
                    />
                    <span className="regex-tester__delimitador">
                        /{(flags.g ? 'g' : '') + (flags.i ? 'i' : '') + (flags.m ? 'm' : '')}
                    </span>
                </div>
            </div>

            {/* ── Error ── */}
            {error && <div className="regex-tester__erro">{error}</div>}

            {/* ── Test text ── */}
            <div className="regex-tester__painel">
                <div className="regex-tester__painel-cabecalho">
                    <span className="regex-tester__painel-titulo">Texto de Teste</span>
                    {text && <span className="regex-tester__contagem">{text.length} chars</span>}
                </div>
                <textarea
                    value={text}
                    onChange={(e) => setText(e.target.value)}
                    placeholder="Texto para testar o padrao..."
                    spellCheck={false}
                    className="regex-tester__texto"
                />
            </div>

            {/* ── Highlighted preview ── */}
            {highlighted && (
                <div className="regex-tester__painel">
                    <div className="regex-tester__painel-cabecalho">
                        <span className="regex-tester__painel-titulo">Resultado</span>
                        <span
                            className={`regex-tester__total${matches.length > 0 ? ' regex-tester__total--encontrado' : ''}`}
                        >
                            {matches.length} match{matches.length !== 1 ? 'es' : ''}
                        </span>
                    </div>
                    <div className="regex-tester__previa">{highlighted}</div>
                </div>
            )}

            {/* ── Match details ── */}
            {!error && matches.length > 0 && (
                <div className="regex-tester__painel">
                    <div className="regex-tester__painel-cabecalho">
                        <span className="regex-tester__painel-titulo">Matches ({matches.length})</span>
                    </div>
                    <div className="regex-tester__lista">
                        {matches.map((match, idx) => (
                            <div key={idx} className="regex-tester__match">
                                <span className="regex-tester__match-numero">{idx + 1}</span>
                                <div className="regex-tester__match-corpo">
                                    <div className="regex-tester__match-texto">{match.text}</div>
                                    <div className="regex-tester__match-detalhes">
                                        <span className="regex-tester__match-detalhe">idx:{match.index}</span>
                                        {match.groups.length > 0 &&
                                            match.groups.map((g, gi) => (
                                                <span
                                                    key={gi}
                                                    className={`regex-tester__match-detalhe${
                                                        g !== undefined ? ' regex-tester__match-detalhe--grupo' : ''
                                                    }`}
                                                >
                                                    ${gi + 1}:{g !== undefined ? g : 'undef'}
                                                </span>
                                            ))}
                                    </div>
                                </div>
                                <button
                                    onClick={() => handleCopy(match.text, `m${idx}`)}
                                    className={copiarClasse(`m${idx}`)}
                                    title="Copiar"
                                >
                                    <Copy size={11} />
                                </button>
                            </div>
                        ))}
                    </div>
                </div>
            )}

            {/* ── No matches ── */}
            {!error && pattern.trim() && text.trim() && matches.length === 0 && (
                <div className="regex-tester__sem-match">Nenhuma correspondencia encontrada</div>
            )}

            {/* ── Empty state ── */}
            {!pattern && !text && (
                <div className="regex-tester__vazio">
                    <div className="regex-tester__vazio-icone">
                        <FileText size={20} className="regex-tester__vazio-svg" />
                    </div>
                    <div className="regex-tester__vazio-titulo">Validador Regex</div>
                    <div>Escolha um preset ou digite um padrao e texto para testar</div>
                </div>
            )}
        </div>
    );
};
