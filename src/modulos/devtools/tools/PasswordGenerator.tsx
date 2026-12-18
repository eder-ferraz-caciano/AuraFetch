import React, { useState } from 'react';
import { Copy, Key, RefreshCw, Trash2 } from 'lucide-react';
import './PasswordGenerator.css';

interface PasswordGeneratorProps {
    onBack?: () => void;
}

const CHAR_SETS = [
    { id: 'upper' as const, label: 'A-Z', chars: 'ABCDEFGHIJKLMNOPQRSTUVWXYZ', size: 26 },
    { id: 'lower' as const, label: 'a-z', chars: 'abcdefghijklmnopqrstuvwxyz', size: 26 },
    { id: 'digits' as const, label: '0-9', chars: '0123456789', size: 10 },
    { id: 'special' as const, label: '!@#', chars: '!@#$%^&*()_+-=[]{}|;:,.<>?', size: 26 },
];

type CharSetId = 'upper' | 'lower' | 'digits' | 'special';

// Classe de cor de cada caractere conforme o tipo
function getCharClass(ch: string): string {
    if (/[A-Z]/.test(ch)) return 'password-generator__caractere--maiuscula';
    if (/[a-z]/.test(ch)) return 'password-generator__caractere--minuscula';
    if (/[0-9]/.test(ch)) return 'password-generator__caractere--digito';
    return 'password-generator__caractere--especial';
}

function calcEntropy(length: number, charsetSize: number): number {
    if (charsetSize <= 0 || length <= 0) return 0;
    return Math.floor(length * Math.log2(charsetSize));
}

function getStrength(entropy: number): { label: string; color: string; bars: number } {
    if (entropy < 28) return { label: 'FRACA', color: 'rgb(239,68,68)', bars: 1 };
    if (entropy < 50) return { label: 'MEDIA', color: 'rgb(234,179,8)', bars: 2 };
    if (entropy < 80) return { label: 'FORTE', color: 'rgb(59,130,246)', bars: 3 };
    return { label: 'MUITO FORTE', color: 'rgb(34,197,94)', bars: 4 };
}

const SENHA_PADRAO: Record<CharSetId, boolean> = { upper: true, lower: true, digits: true, special: true };

// Gera senhas aleatorias com os conjuntos de caracteres habilitados
function gerarSenhas(enabled: Record<CharSetId, boolean>, length: number, quantity: number): string[] {
    let chars = '';
    for (const s of CHAR_SETS) {
        if (enabled[s.id]) chars += s.chars;
    }
    if (!chars) return [];
    const arr = new Uint32Array(length * quantity);
    crypto.getRandomValues(arr);
    const results: string[] = [];
    for (let q = 0; q < quantity; q++) {
        let pwd = '';
        for (let i = 0; i < length; i++) {
            pwd += chars[arr[q * length + i] % chars.length];
        }
        results.push(pwd);
    }
    return results;
}

export const PasswordGenerator: React.FC<PasswordGeneratorProps> = () => {
    const [enabled, setEnabled] = useState<Record<CharSetId, boolean>>(SENHA_PADRAO);
    const [length, setLength] = useState(20);
    const [quantity, setQuantity] = useState(1);
    const [passwords, setPasswords] = useState<string[]>(() => gerarSenhas(SENHA_PADRAO, 20, 1));
    const [copySuccess, setCopySuccess] = useState<string | null>(null);

    const charsetSize = CHAR_SETS.reduce((sum, s) => sum + (enabled[s.id] ? s.size : 0), 0);
    const entropy = calcEntropy(length, charsetSize);
    const strength = getStrength(entropy);

    // Gera novas senhas com a configuracao atual
    const generate = () => setPasswords(gerarSenhas(enabled, length, quantity));

    const handleCopy = async (val: string, key: string) => {
        try {
            await navigator.clipboard.writeText(val);
            setCopySuccess(key);
            setTimeout(() => setCopySuccess(null), 2000);
        } catch {
            /* ignore */
        }
    };

    const toggleSet = (id: CharSetId) => {
        const next = { ...enabled, [id]: !enabled[id] };
        if (!Object.values(next).some(Boolean)) return;
        setEnabled(next);
        setPasswords(gerarSenhas(next, length, quantity));
    };

    // Classe do botão de copiar conforme o estado de cópia
    const classeCopiar = (key: string) =>
        `password-generator__copiar${copySuccess === key ? ' password-generator__copiar--copiado' : ''}`;

    return (
        <div className="password-generator">
            {/* ── Header: charset pills + actions ── */}
            <div className="password-generator__barra">
                {CHAR_SETS.map((s) => (
                    <button
                        key={s.id}
                        onClick={() => toggleSet(s.id)}
                        className={`password-generator__conjunto${enabled[s.id] ? ' password-generator__conjunto--ativo' : ''}`}
                    >
                        {s.label}
                    </button>
                ))}

                <div className="password-generator__espacador" />

                <button onClick={generate} className="password-generator__acao" title="Regenerar">
                    <RefreshCw size={11} />
                </button>

                {passwords.length > 0 && (
                    <button
                        onClick={() => setPasswords([])}
                        className="password-generator__acao password-generator__acao--perigo"
                    >
                        <Trash2 size={11} />
                    </button>
                )}
            </div>

            {/* ── Controls: Length + Quantity ── */}
            <div className="password-generator__controles">
                <div className="password-generator__controle">
                    <div className="password-generator__controle-topo">
                        <span className="password-generator__rotulo">Comprimento</span>
                        <span className="password-generator__controle-valor">{length}</span>
                    </div>
                    <input
                        type="range"
                        min="4"
                        max="128"
                        value={length}
                        onChange={(e) => {
                            const v = Number(e.target.value);
                            setLength(v);
                            setPasswords(gerarSenhas(enabled, v, quantity));
                        }}
                        className="password-generator__slider"
                    />
                    <div className="password-generator__limites">
                        <span className="password-generator__limite">4</span>
                        <span className="password-generator__limite">128</span>
                    </div>
                </div>

                <div className="password-generator__controle">
                    <div className="password-generator__controle-topo">
                        <span className="password-generator__rotulo">Quantidade</span>
                        <span className="password-generator__controle-valor">{quantity}</span>
                    </div>
                    <input
                        type="range"
                        min="1"
                        max="20"
                        value={quantity}
                        onChange={(e) => {
                            const v = Number(e.target.value);
                            setQuantity(v);
                            setPasswords(gerarSenhas(enabled, length, v));
                        }}
                        className="password-generator__slider"
                    />
                    <div className="password-generator__limites">
                        <span className="password-generator__limite">1</span>
                        <span className="password-generator__limite">20</span>
                    </div>
                </div>
            </div>

            {/* ── Strength / Entropy ── */}
            {passwords.length > 0 && (
                <div className={`password-generator__forca password-generator__forca--nivel-${strength.bars}`}>
                    <span className="password-generator__forca-rotulo">Forca</span>
                    <div className="password-generator__forca-barras">
                        {[1, 2, 3, 4].map((i) => (
                            <div
                                key={i}
                                className={`password-generator__forca-barra${i <= strength.bars ? ' password-generator__forca-barra--cheia' : ''}`}
                            />
                        ))}
                    </div>
                    <span className="password-generator__forca-nivel">{strength.label}</span>
                    <span className="password-generator__selo">{entropy}bit</span>
                    <span className="password-generator__selo">{charsetSize}chars</span>
                </div>
            )}

            {/* ── Password list ── */}
            {passwords.length > 0 && (
                <div className="password-generator__secao">
                    <div className="password-generator__secao-cabecalho">
                        <span className="password-generator__rotulo">Senhas</span>
                        <div className="password-generator__secao-acoes">
                            <span className="password-generator__total">{passwords.length}</span>
                            {passwords.length > 1 && (
                                <button
                                    onClick={() => handleCopy(passwords.join('\n'), 'all')}
                                    className={classeCopiar('all')}
                                    title="Copiar todas"
                                >
                                    <Copy size={11} />
                                </button>
                            )}
                        </div>
                    </div>
                    <div className="password-generator__lista">
                        {passwords.map((pwd, idx) => (
                            <div key={idx} className="password-generator__senha">
                                {passwords.length > 1 && (
                                    <span className="password-generator__senha-indice">{idx + 1}</span>
                                )}
                                <code className="password-generator__senha-texto">
                                    {pwd.split('').map((ch, ci) => (
                                        <span key={ci} className={getCharClass(ch)}>
                                            {ch}
                                        </span>
                                    ))}
                                </code>
                                <button
                                    onClick={() => handleCopy(pwd, `pwd-${idx}`)}
                                    className={classeCopiar(`pwd-${idx}`)}
                                    title="Copiar"
                                >
                                    <Copy size={11} />
                                </button>
                            </div>
                        ))}
                    </div>
                </div>
            )}

            {/* ── Empty state ── */}
            {passwords.length === 0 && (
                <div className="password-generator__vazio">
                    <div className="password-generator__vazio-icone">
                        <Key size={20} className="password-generator__vazio-chave" />
                    </div>
                    <div className="password-generator__vazio-titulo">Gerador de Senha</div>
                    <div>Selecione os tipos de caracteres para gerar senhas seguras</div>
                </div>
            )}
        </div>
    );
};
