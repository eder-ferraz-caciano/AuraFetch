import React, { useState, useMemo } from 'react';
import { Copy, ArrowRightLeft, Trash2, FileText } from 'lucide-react';
import YAML from 'js-yaml';
import './JsonYamlTool.css';

interface JsonYamlToolProps {
    onBack?: () => void;
}

type Mode = 'json2yaml' | 'yaml2json';

const MODES: { id: Mode; from: string; to: string }[] = [
    { id: 'json2yaml', from: 'JSON', to: 'YAML' },
    { id: 'yaml2json', from: 'YAML', to: 'JSON' },
];

export const JsonYamlTool: React.FC<JsonYamlToolProps> = () => {
    const [mode, setMode] = useState<Mode>('json2yaml');
    const [input, setInput] = useState('');
    const [copySuccess, setCopySuccess] = useState<string | null>(null);

    const currentMode = MODES.find((m) => m.id === mode)!;

    // Converte a entrada conforme o modo
    const { output, error } = useMemo<{ output: string; error: string | null }>(() => {
        if (!input.trim()) return { output: '', error: null };
        try {
            if (mode === 'json2yaml') return { output: YAML.dump(JSON.parse(input), { lineWidth: -1 }), error: null };
            return { output: JSON.stringify(YAML.load(input), null, 2), error: null };
        } catch (err) {
            return { output: '', error: err instanceof Error ? err.message : 'Erro desconhecido' };
        }
    }, [input, mode]);

    const handleSwap = () => {
        if (!output) return;
        setInput(output);
        setMode(mode === 'json2yaml' ? 'yaml2json' : 'json2yaml');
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

    const inputLines = input ? input.split('\n').length : 0;
    const outputLines = output ? output.split('\n').length : 0;
    const inputBytes = input ? new TextEncoder().encode(input).length : 0;
    const outputBytes = output ? new TextEncoder().encode(output).length : 0;

    const classeCopiar = (key: string) =>
        `json-yaml__botao-copiar${copySuccess === key ? ' json-yaml__botao-copiar--copiado' : ''}`;

    return (
        <div className="json-yaml">
            {/* ── Header: mode pills + swap + clear ── */}
            <div className="json-yaml__barra">
                {MODES.map((m) => (
                    <button
                        key={m.id}
                        onClick={() => setMode(m.id)}
                        className={`json-yaml__modo${mode === m.id ? ' json-yaml__modo--ativo' : ''}`}
                    >
                        {m.from} → {m.to}
                    </button>
                ))}

                <div className="json-yaml__espacador" />

                {output && (
                    <button onClick={handleSwap} className="json-yaml__botao-redondo" title="Inverter entrada/saida">
                        <ArrowRightLeft size={11} />
                    </button>
                )}

                {input && (
                    <button
                        onClick={() => setInput('')}
                        className="json-yaml__botao-redondo json-yaml__botao-redondo--perigo"
                    >
                        <Trash2 size={11} />
                    </button>
                )}
            </div>

            {/* ── Side-by-side panels ── */}
            <div className="json-yaml__paineis">
                {/* Input panel */}
                <div className="json-yaml__painel">
                    <div className="json-yaml__painel-cabecalho">
                        <div className="json-yaml__painel-titulo">
                            <span className="json-yaml__painel-rotulo">Entrada</span>
                            <span className="json-yaml__formato">{currentMode.from}</span>
                        </div>
                        <div className="json-yaml__painel-acoes">
                            {input && (
                                <>
                                    <span className="json-yaml__contador">{inputLines}ln</span>
                                    <span className="json-yaml__contador">{inputBytes}B</span>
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
                            mode === 'json2yaml'
                                ? '{\n  "nome": "AuraFetch",\n  "versao": "1.3.2"\n}'
                                : 'nome: AuraFetch\nversao: "1.3.2"'
                        }
                        spellCheck={false}
                        className="json-yaml__texto"
                    />
                </div>

                {/* Output panel */}
                <div className="json-yaml__painel">
                    <div className="json-yaml__painel-cabecalho">
                        <div className="json-yaml__painel-titulo">
                            <span className="json-yaml__painel-rotulo">Saida</span>
                            <span className="json-yaml__formato">{currentMode.to}</span>
                        </div>
                        <div className="json-yaml__painel-acoes">
                            {output && (
                                <>
                                    <span className="json-yaml__contador">{outputLines}ln</span>
                                    <span className="json-yaml__contador">{outputBytes}B</span>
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
                        <div className="json-yaml__erro">{error}</div>
                    ) : (
                        <textarea
                            value={output}
                            readOnly
                            placeholder={
                                mode === 'json2yaml'
                                    ? 'nome: AuraFetch\nversao: "1.3.2"'
                                    : '{\n  "nome": "AuraFetch",\n  "versao": "1.3.2"\n}'
                            }
                            spellCheck={false}
                            className={`json-yaml__resultado${output ? '' : ' json-yaml__resultado--vazio'}`}
                        />
                    )}
                </div>
            </div>

            {/* ── Stats row ── */}
            {output && (
                <div className="json-yaml__estatisticas">
                    <span className="json-yaml__estatistica">
                        {inputBytes}B → {outputBytes}B
                    </span>
                    <span
                        className={`json-yaml__variacao${outputBytes > inputBytes ? ' json-yaml__variacao--maior' : ''}`}
                    >
                        {outputBytes >= inputBytes ? '+' : ''}
                        {outputBytes - inputBytes}B ({outputBytes >= inputBytes ? '+' : ''}
                        {inputBytes > 0 ? Math.round(((outputBytes - inputBytes) / inputBytes) * 100) : 0}%)
                    </span>
                </div>
            )}

            {/* ── Empty state ── */}
            {!input && !error && (
                <div className="json-yaml__vazio">
                    <div className="json-yaml__vazio-icone">
                        <FileText size={20} className="json-yaml__vazio-simbolo" />
                    </div>
                    <div className="json-yaml__vazio-titulo">JSON ↔ YAML</div>
                    <div>Cole JSON ou YAML na entrada para converter automaticamente</div>
                </div>
            )}
        </div>
    );
};
