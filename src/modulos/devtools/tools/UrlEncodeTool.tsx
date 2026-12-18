import React, { useState, useMemo } from 'react';
import { Copy, ArrowRightLeft, Trash2, Globe } from 'lucide-react';
import './UrlEncodeTool.css';

interface UrlEncodeToolProps {
    onBack?: () => void;
}

type Mode = 'encode' | 'decode';

const EXAMPLES: { label: string; value: string }[] = [
    { label: 'URL com query', value: 'https://api.exemplo.com/busca?q=café com leite&lang=pt-BR' },
    { label: 'Path com espaços', value: 'https://site.com/path/arquivo com espaços.pdf' },
    { label: 'Query string', value: 'nome=João da Silva&cidade=São Paulo&email=joao@email.com' },
    { label: 'Encoded', value: 'https%3A%2F%2Fapi.exemplo.com%2Fbusca%3Fq%3Dcaf%C3%A9%20com%20leite%26lang%3Dpt-BR' },
];

export const UrlEncodeTool: React.FC<UrlEncodeToolProps> = () => {
    const [mode, setMode] = useState<Mode>('encode');
    const [input, setInput] = useState('');
    const [copySuccess, setCopySuccess] = useState<string | null>(null);

    // Codifica ou decodifica a entrada conforme o modo
    const { output, error } = useMemo<{ output: string; error: string | null }>(() => {
        if (!input) return { output: '', error: null };
        try {
            return { output: mode === 'encode' ? encodeURIComponent(input) : decodeURIComponent(input), error: null };
        } catch (err) {
            return { output: '', error: err instanceof Error ? err.message : 'Erro desconhecido' };
        }
    }, [input, mode]);

    const handleSwap = () => {
        if (!output) return;
        setInput(output);
        setMode(mode === 'encode' ? 'decode' : 'encode');
    };

    const handleExample = (ex: (typeof EXAMPLES)[number]) => {
        const looksEncoded = /%[0-9A-Fa-f]{2}/.test(ex.value);
        setMode(looksEncoded ? 'decode' : 'encode');
        setInput(ex.value);
    };

    const handleCopy = async (val: string, key: string) => {
        try {
            await navigator.clipboard.writeText(val);
            setCopySuccess(key);
            setTimeout(() => setCopySuccess(null), 2000);
        } catch {
            /* ignore */
        }
    };

    const inputLen = input.length;
    const outputLen = output.length;
    const inputBytes = input ? new TextEncoder().encode(input).length : 0;
    const outputBytes = output ? new TextEncoder().encode(output).length : 0;

    const encodedChars = mode === 'encode' && output ? (output.match(/%[0-9A-Fa-f]{2}/g) || []).length : 0;

    const classeCopiar = (key: string) =>
        `url-encode__botao-copiar${copySuccess === key ? ' url-encode__botao-copiar--copiado' : ''}`;

    return (
        <div className="url-encode">
            {/* ── Header: mode pills + swap + clear ── */}
            <div className="url-encode__barra">
                {(['encode', 'decode'] as Mode[]).map((m) => (
                    <button
                        key={m}
                        onClick={() => setMode(m)}
                        className={`url-encode__modo${mode === m ? ' url-encode__modo--ativo' : ''}`}
                    >
                        {m === 'encode' ? 'Codificar' : 'Decodificar'}
                    </button>
                ))}

                <div className="url-encode__espacador" />

                {output && (
                    <button onClick={handleSwap} className="url-encode__botao-redondo" title="Inverter entrada/saida">
                        <ArrowRightLeft size={11} />
                    </button>
                )}

                {input && (
                    <button
                        onClick={() => setInput('')}
                        className="url-encode__botao-redondo url-encode__botao-redondo--perigo"
                    >
                        <Trash2 size={11} />
                    </button>
                )}
            </div>

            {/* ── Example presets ── */}
            <div className="url-encode__exemplos">
                <span className="url-encode__exemplos-rotulo">Exemplos</span>
                {EXAMPLES.map((ex, i) => (
                    <button key={i} onClick={() => handleExample(ex)} className="url-encode__exemplo">
                        {ex.label}
                    </button>
                ))}
            </div>

            {/* ── Side-by-side panels ── */}
            <div className="url-encode__paineis">
                {/* Input panel */}
                <div className="url-encode__painel">
                    <div className="url-encode__painel-cabecalho">
                        <div className="url-encode__painel-titulo">
                            <span className="url-encode__painel-rotulo">Entrada</span>
                            <span className="url-encode__formato">{mode === 'encode' ? 'TEXTO' : 'ENCODED'}</span>
                        </div>
                        <div className="url-encode__painel-acoes">
                            {input && (
                                <>
                                    <span className="url-encode__contador">{inputLen}ch</span>
                                    <span className="url-encode__contador">{inputBytes}B</span>
                                    <button
                                        onClick={() => handleCopy(input, 'input')}
                                        className={classeCopiar('input')}
                                        title="Copiar entrada"
                                    >
                                        <Copy size={11} />
                                    </button>
                                </>
                            )}
                        </div>
                    </div>
                    <textarea
                        value={input}
                        onChange={(e) => setInput(e.target.value)}
                        placeholder={
                            mode === 'encode'
                                ? 'https://exemplo.com/busca?q=café com leite'
                                : 'https%3A%2F%2Fexemplo.com%2Fbusca%3Fq%3Dcaf%C3%A9'
                        }
                        spellCheck={false}
                        className="url-encode__texto"
                    />
                </div>

                {/* Output panel */}
                <div className="url-encode__painel">
                    <div className="url-encode__painel-cabecalho">
                        <div className="url-encode__painel-titulo">
                            <span className="url-encode__painel-rotulo">Saida</span>
                            <span className="url-encode__formato">{mode === 'encode' ? 'ENCODED' : 'TEXTO'}</span>
                        </div>
                        <div className="url-encode__painel-acoes">
                            {output && (
                                <>
                                    <span className="url-encode__contador">{outputLen}ch</span>
                                    <span className="url-encode__contador">{outputBytes}B</span>
                                    <button
                                        onClick={() => handleCopy(output, 'output')}
                                        className={classeCopiar('output')}
                                        title="Copiar saida"
                                    >
                                        <Copy size={11} />
                                    </button>
                                </>
                            )}
                        </div>
                    </div>
                    {error ? (
                        <div className="url-encode__erro">{error}</div>
                    ) : (
                        <textarea
                            value={output}
                            readOnly
                            placeholder={
                                mode === 'encode'
                                    ? 'https%3A%2F%2Fexemplo.com%2Fbusca%3Fq%3Dcaf%C3%A9'
                                    : 'https://exemplo.com/busca?q=café com leite'
                            }
                            spellCheck={false}
                            className={`url-encode__resultado${output ? '' : ' url-encode__resultado--vazio'}`}
                        />
                    )}
                </div>
            </div>

            {/* ── Stats row ── */}
            {output && (
                <div className="url-encode__estatisticas">
                    <span className="url-encode__estatistica">
                        {inputLen}ch → {outputLen}ch
                    </span>
                    <span
                        className={`url-encode__variacao${outputBytes > inputBytes ? ' url-encode__variacao--maior' : ''}`}
                    >
                        {outputBytes >= inputBytes ? '+' : ''}
                        {outputBytes - inputBytes}B ({outputBytes >= inputBytes ? '+' : ''}
                        {inputBytes > 0 ? Math.round(((outputBytes - inputBytes) / inputBytes) * 100) : 0}%)
                    </span>
                    {mode === 'encode' && encodedChars > 0 && (
                        <span className="url-encode__codificados">{encodedChars} encoded</span>
                    )}
                </div>
            )}

            {/* ── Empty state ── */}
            {!input && !error && (
                <div className="url-encode__vazio">
                    <div className="url-encode__vazio-icone">
                        <Globe size={20} className="url-encode__vazio-simbolo" />
                    </div>
                    <div className="url-encode__vazio-titulo">URL Encode / Decode</div>
                    <div>Cole uma URL ou texto para codificar/decodificar, ou use um exemplo acima</div>
                </div>
            )}
        </div>
    );
};
