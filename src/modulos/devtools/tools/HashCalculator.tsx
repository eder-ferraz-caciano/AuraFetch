import React, { useState, useEffect, useMemo } from 'react';
import { Copy, Zap, Trash2 } from 'lucide-react';
import SparkMD5 from 'spark-md5';
import './HashCalculator.css';

interface HashCalculatorProps {
    onBack?: () => void;
}

type Algo = 'md5' | 'sha1' | 'sha256' | 'sha512';

const ALGOS: { id: Algo; label: string; bits: number }[] = [
    { id: 'md5', label: 'MD5', bits: 128 },
    { id: 'sha1', label: 'SHA-1', bits: 160 },
    { id: 'sha256', label: 'SHA-256', bits: 256 },
    { id: 'sha512', label: 'SHA-512', bits: 512 },
];

export const HashCalculator: React.FC<HashCalculatorProps> = () => {
    const [text, setText] = useState('');
    const [useSalt, setUseSalt] = useState(false);
    const [salt, setSalt] = useState('');
    const [assinc, setAssinc] = useState<{ chave: string; hashes: Record<string, string>; error: string | null }>({
        chave: '',
        hashes: {},
        error: null,
    });
    const [copySuccess, setCopySuccess] = useState<string | null>(null);

    const entrada = useSalt ? text + salt : text;

    // Calcula o MD5 de forma sincrona
    const md5 = useMemo(() => {
        if (!text) return '';
        try {
            return SparkMD5.hash(entrada);
        } catch {
            return 'Erro';
        }
    }, [text, entrada]);

    // Calcula os SHA via WebCrypto e guarda o resultado associado a entrada
    useEffect(() => {
        if (!text) return;
        let ativo = true;
        const compute = async () => {
            try {
                const data = new TextEncoder().encode(entrada);
                const [s1, s256, s512] = await Promise.all([
                    crypto.subtle.digest('SHA-1', data),
                    crypto.subtle.digest('SHA-256', data),
                    crypto.subtle.digest('SHA-512', data),
                ]);
                const hex = (buf: ArrayBuffer) =>
                    Array.from(new Uint8Array(buf))
                        .map((b) => b.toString(16).padStart(2, '0'))
                        .join('');
                if (ativo)
                    setAssinc({
                        chave: entrada,
                        hashes: { sha1: hex(s1), sha256: hex(s256), sha512: hex(s512) },
                        error: null,
                    });
            } catch (err) {
                if (ativo)
                    setAssinc({
                        chave: entrada,
                        hashes: {},
                        error: err instanceof Error ? err.message : 'Erro ao calcular',
                    });
            }
        };
        compute();
        return () => {
            ativo = false;
        };
    }, [text, entrada]);

    const atual = text && assinc.chave === entrada ? assinc : null;
    const hashes: Record<string, string> = text ? { md5, ...(atual?.hashes ?? {}) } : {};
    const error = atual?.error ?? null;

    const handleCopy = async (val: string, key: string) => {
        try {
            await navigator.clipboard.writeText(val);
            setCopySuccess(key);
            setTimeout(() => setCopySuccess(null), 2000);
        } catch {
            /* ignore */
        }
    };

    const charCount = text.length;
    const byteCount = text ? new TextEncoder().encode(text).length : 0;

    return (
        <div className="hash-calculator">
            {/* ── Header: Salt toggle ── */}
            <div className="hash-calculator__barra">
                <button
                    onClick={() => setUseSalt(!useSalt)}
                    className={`hash-calculator__botao-salt${useSalt ? ' hash-calculator__botao-salt--ativo' : ''}`}
                >
                    Salt
                </button>

                {useSalt && (
                    <input
                        type="text"
                        value={salt}
                        onChange={(e) => setSalt(e.target.value)}
                        placeholder="valor do salt..."
                        className="hash-calculator__salt"
                    />
                )}

                <div
                    className={`hash-calculator__espacador${useSalt ? ' hash-calculator__espacador--recolhido' : ''}`}
                />

                {text && (
                    <button
                        onClick={() => {
                            setText('');
                            setSalt('');
                        }}
                        className="hash-calculator__botao-limpar"
                    >
                        <Trash2 size={11} />
                    </button>
                )}
            </div>

            {/* ── Input ── */}
            <div className="hash-calculator__painel">
                <div className="hash-calculator__painel-cabecalho">
                    <span className="hash-calculator__painel-rotulo">Texto</span>
                    {text && (
                        <div className="hash-calculator__contadores">
                            <span className="hash-calculator__contador">{charCount} chars</span>
                            <span className="hash-calculator__contador">{byteCount} bytes</span>
                        </div>
                    )}
                </div>
                <textarea
                    value={text}
                    onChange={(e) => setText(e.target.value)}
                    placeholder="Texto para gerar hashes..."
                    spellCheck={false}
                    className="hash-calculator__texto"
                />
            </div>

            {/* ── Error ── */}
            {error && <div className="hash-calculator__erro">{error}</div>}

            {/* ── All hashes ── */}
            {Object.keys(hashes).length > 0 && (
                <div className="hash-calculator__painel">
                    <div className="hash-calculator__painel-cabecalho">
                        <span className="hash-calculator__painel-rotulo">Hashes</span>
                        {useSalt && salt && <span className="hash-calculator__selo-salt">+salt</span>}
                    </div>
                    <div className="hash-calculator__lista">
                        {ALGOS.map((algo, idx) => {
                            const hash = hashes[algo.id] || '';
                            if (!hash) return null;
                            const classeLinha = [
                                'hash-calculator__item',
                                idx % 2 === 0 ? '' : 'hash-calculator__item--alternado',
                                idx > 0 ? 'hash-calculator__item--separado' : '',
                            ]
                                .filter(Boolean)
                                .join(' ');
                            return (
                                <div key={algo.id} className={classeLinha}>
                                    <div className="hash-calculator__item-cabecalho">
                                        <span className="hash-calculator__item-algoritmo">{algo.label}</span>
                                        <span className="hash-calculator__item-selo">{algo.bits}bit</span>
                                        <span className="hash-calculator__item-selo">{hash.length}hex</span>
                                        <div className="hash-calculator__espacador" />
                                        <button
                                            onClick={() => handleCopy(hash, algo.id)}
                                            className={`hash-calculator__botao-copiar${copySuccess === algo.id ? ' hash-calculator__botao-copiar--copiado' : ''}`}
                                            title="Copiar"
                                        >
                                            <Copy size={11} />
                                        </button>
                                    </div>
                                    <code className="hash-calculator__item-valor">{hash}</code>
                                </div>
                            );
                        })}
                    </div>
                </div>
            )}

            {/* ── Empty state ── */}
            {!text && Object.keys(hashes).length === 0 && (
                <div className="hash-calculator__vazio">
                    <div className="hash-calculator__vazio-icone">
                        <Zap size={20} className="hash-calculator__vazio-simbolo" />
                    </div>
                    <div className="hash-calculator__vazio-titulo">Gerador de Hash</div>
                    <div>Digite qualquer texto para gerar MD5, SHA-1, SHA-256 e SHA-512</div>
                </div>
            )}
        </div>
    );
};
