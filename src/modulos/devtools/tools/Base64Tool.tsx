import React, { useState, useMemo } from 'react';
import { Copy, ArrowRightLeft, Hash, Trash2 } from 'lucide-react';
import './Base64Tool.css';

interface Base64ToolProps {
    onBack?: () => void;
}

type Mode = 'encode' | 'decode';

export const Base64Tool: React.FC<Base64ToolProps> = () => {
    const [mode, setMode] = useState<Mode>('encode');
    const [input, setInput] = useState('');
    const [copySuccess, setCopySuccess] = useState(false);

    // Deriva saida e erro do texto e do modo
    const { output, error } = useMemo<{ output: string; error: string | null }>(() => {
        if (!input.trim()) return { output: '', error: null };
        try {
            if (mode === 'encode') return { output: btoa(unescape(encodeURIComponent(input))), error: null };
            return { output: decodeURIComponent(escape(atob(input))), error: null };
        } catch {
            return { output: '', error: mode === 'decode' ? 'Base64 invalido' : 'Erro ao codificar' };
        }
    }, [input, mode]);

    const handleCopy = async () => {
        if (!output) return;
        try {
            await navigator.clipboard.writeText(output);
            setCopySuccess(true);
            setTimeout(() => setCopySuccess(false), 2000);
        } catch {
            /* ignore */
        }
    };

    const handleSwap = () => {
        if (!output) return;
        const newInput = output;
        setMode(mode === 'encode' ? 'decode' : 'encode');
        setInput(newInput);
    };

    return (
        <div className="base64-tool">
            {/* ── Header: Mode pills ── */}
            <div className="base64-tool__barra">
                <button
                    className={`base64-tool__modo${mode === 'encode' ? ' base64-tool__modo--ativo' : ''}`}
                    onClick={() => setMode('encode')}
                >
                    Codificar
                </button>
                <button
                    className={`base64-tool__modo${mode === 'decode' ? ' base64-tool__modo--ativo' : ''}`}
                    onClick={() => setMode('decode')}
                >
                    Decodificar
                </button>

                <div className="base64-tool__espacador" />

                {/* Swap */}
                {output && (
                    <button onClick={handleSwap} className="base64-tool__botao-inverter" title="Inverter entrada/saida">
                        <ArrowRightLeft size={11} /> Inverter
                    </button>
                )}

                {input && (
                    <button onClick={() => setInput('')} className="base64-tool__botao-limpar" title="Limpar">
                        <Trash2 size={11} />
                    </button>
                )}
            </div>

            {/* ── Side-by-side panels ── */}
            <div className="base64-tool__paineis">
                {/* Input panel */}
                <div className="base64-tool__painel">
                    <div className="base64-tool__painel-cabecalho">
                        <span className="base64-tool__painel-rotulo">{mode === 'encode' ? 'Texto' : 'Base64'}</span>
                        {input && <span className="base64-tool__contador">{input.length} chars</span>}
                    </div>
                    <textarea
                        value={input}
                        onChange={(e) => setInput(e.target.value)}
                        placeholder={mode === 'encode' ? 'Texto para codificar...' : 'Base64 para decodificar...'}
                        spellCheck={false}
                        className="base64-tool__texto"
                    />
                </div>

                {/* Output panel */}
                <div className="base64-tool__painel">
                    <div className="base64-tool__painel-cabecalho">
                        <span className="base64-tool__painel-rotulo">{mode === 'encode' ? 'Base64' : 'Texto'}</span>
                        <div className="base64-tool__painel-acoes">
                            {output && <span className="base64-tool__contador">{output.length} chars</span>}
                            {output && (
                                <button
                                    onClick={handleCopy}
                                    className={`base64-tool__botao-copiar${copySuccess ? ' base64-tool__botao-copiar--copiado' : ''}`}
                                    title={copySuccess ? 'Copiado!' : 'Copiar'}
                                >
                                    <Copy size={12} />
                                </button>
                            )}
                        </div>
                    </div>
                    {error ? (
                        <div className="base64-tool__erro">{error}</div>
                    ) : (
                        <textarea
                            value={output}
                            readOnly
                            placeholder="Resultado aparece aqui..."
                            className={`base64-tool__resultado${output ? '' : ' base64-tool__resultado--vazio'}`}
                        />
                    )}
                </div>
            </div>

            {/* ── Stats row ── */}
            {output && (
                <div className="base64-tool__estatisticas">
                    <span className="base64-tool__estatistica">
                        {mode === 'encode' ? 'Texto' : 'Base64'}: <strong>{input.length}</strong> chars
                    </span>
                    <span className="base64-tool__estatistica">→</span>
                    <span className="base64-tool__estatistica">
                        {mode === 'encode' ? 'Base64' : 'Texto'}: <strong>{output.length}</strong> chars
                    </span>
                    {mode === 'encode' && (
                        <span className="base64-tool__aumento">
                            +{Math.round(((output.length - input.length) / Math.max(input.length, 1)) * 100)}%
                        </span>
                    )}
                </div>
            )}

            {/* ── Empty state ── */}
            {!input && !output && (
                <div className="base64-tool__vazio">
                    <div className="base64-tool__vazio-icone">
                        <Hash size={20} className="base64-tool__vazio-simbolo" />
                    </div>
                    <div className="base64-tool__vazio-titulo">Base64</div>
                    <div>Converte automaticamente ao digitar</div>
                </div>
            )}
        </div>
    );
};
