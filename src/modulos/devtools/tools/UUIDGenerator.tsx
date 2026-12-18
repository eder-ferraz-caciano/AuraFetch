import React, { useState } from 'react';
import { Copy, Trash2, Key, RefreshCw } from 'lucide-react';
import { v1 as uuidv1, v4 as uuidv4 } from 'uuid';
import './UUIDGenerator.css';

interface UUIDGeneratorProps {
    onBack?: () => void;
}

type UUIDVersion = 'v1' | 'v4' | 'v7';

const VERSIONS: { id: UUIDVersion; label: string; hint: string }[] = [
    { id: 'v1', label: 'v1', hint: 'Time-based (MAC + timestamp)' },
    { id: 'v4', label: 'v4', hint: 'Random (criptograficamente seguro)' },
    { id: 'v7', label: 'v7', hint: 'Time-sorted (timestamp ms + random)' },
];

function generateUUIDv7(): string {
    const now = Date.now();
    const tsHex = now.toString(16).padStart(12, '0');
    const rand = () =>
        Math.floor(Math.random() * 0x10000)
            .toString(16)
            .padStart(4, '0');
    return `${tsHex.slice(0, 8)}-${tsHex.slice(8, 12)}-7${rand().slice(1)}-${((Math.random() * 0x3fff + 0x8000) | 0).toString(16)}-${rand()}${rand()}${rand().slice(0, 4)}`;
}

export const UUIDGenerator: React.FC<UUIDGeneratorProps> = () => {
    const [version, setVersion] = useState<UUIDVersion>('v4');
    const [quantity, setQuantity] = useState(5);
    const [uuids, setUuids] = useState<string[]>([]);
    const [copySuccess, setCopySuccess] = useState<number | null>(null);
    const [copyAllSuccess, setCopyAllSuccess] = useState(false);

    const makeUUID = () => {
        if (version === 'v1') return uuidv1();
        if (version === 'v7') return generateUUIDv7();
        return uuidv4();
    };

    const handleGenerate = () => {
        const newUuids = Array.from({ length: quantity }, makeUUID);
        setUuids((prev) => [...newUuids, ...prev]);
        setCopySuccess(null);
        setCopyAllSuccess(false);
    };

    const handleCopySingle = async (uuid: string, idx: number) => {
        try {
            await navigator.clipboard.writeText(uuid);
            setCopySuccess(idx);
            setTimeout(() => setCopySuccess(null), 2000);
        } catch {
            /* ignore */
        }
    };

    const handleCopyAll = async () => {
        if (!uuids.length) return;
        try {
            await navigator.clipboard.writeText(uuids.join('\n'));
            setCopyAllSuccess(true);
            setTimeout(() => setCopyAllSuccess(false), 2000);
        } catch {
            /* ignore */
        }
    };

    const handleClear = () => {
        setUuids([]);
        setCopySuccess(null);
        setCopyAllSuccess(false);
    };

    const activeVersion = VERSIONS.find((v) => v.id === version)!;

    return (
        <div className="uuid-generator">
            {/* ── Header: Version pills + Quantity ── */}
            <div className="uuid-generator__barra">
                <span className="uuid-generator__rotulo">Versao</span>
                {VERSIONS.map((v) => (
                    <button
                        key={v.id}
                        className={`uuid-generator__versao${version === v.id ? ' uuid-generator__versao--ativa' : ''}`}
                        onClick={() => setVersion(v.id)}
                    >
                        {v.label}
                    </button>
                ))}

                <div className="uuid-generator__divisor" />

                {/* Quantity */}
                <div className="uuid-generator__quantidade">
                    <span className="uuid-generator__rotulo">Qtd</span>
                    <input
                        type="range"
                        min="1"
                        max="100"
                        value={quantity}
                        onChange={(e) => setQuantity(Number(e.target.value))}
                        className="uuid-generator__quantidade-controle"
                    />
                    <span className="uuid-generator__quantidade-valor">{quantity}</span>
                </div>
            </div>

            {/* ── Version hint ── */}
            <div className="uuid-generator__dica">
                <span className="uuid-generator__dica-texto">
                    UUID {activeVersion.label}: {activeVersion.hint}
                </span>
            </div>

            {/* ── Generate button ── */}
            <div className="uuid-generator__acoes">
                <button onClick={handleGenerate} className="uuid-generator__botao-gerar">
                    <RefreshCw size={12} />
                    Gerar {quantity} UUID{quantity !== 1 ? 's' : ''}
                </button>
                {uuids.length > 0 && (
                    <>
                        <button
                            onClick={handleCopyAll}
                            className={`uuid-generator__botao${copyAllSuccess ? ' uuid-generator__botao--sucesso' : ''}`}
                        >
                            <Copy size={12} /> {copyAllSuccess ? 'Copiado' : 'Tudo'}
                        </button>
                        <button onClick={handleClear} className="uuid-generator__botao">
                            <Trash2 size={12} />
                        </button>
                    </>
                )}
            </div>

            {/* ── Results ── */}
            {uuids.length > 0 && (
                <>
                    <div className="uuid-generator__resultados-cabecalho">
                        <span className="uuid-generator__rotulo">Resultados</span>
                        <span className="uuid-generator__total">
                            {uuids.length} gerado{uuids.length !== 1 ? 's' : ''}
                        </span>
                    </div>
                    <div className="uuid-generator__lista">
                        {uuids.map((uuid, idx) => (
                            <div key={idx} className="uuid-generator__item">
                                <span className="uuid-generator__item-versao">{version}</span>
                                <code className="uuid-generator__item-valor">{uuid}</code>
                                <button
                                    onClick={() => handleCopySingle(uuid, idx)}
                                    className={`uuid-generator__botao-copiar${copySuccess === idx ? ' uuid-generator__botao-copiar--copiado' : ''}`}
                                    title="Copiar"
                                >
                                    <Copy size={12} />
                                </button>
                            </div>
                        ))}
                    </div>
                </>
            )}

            {/* ── Empty state ── */}
            {uuids.length === 0 && (
                <div className="uuid-generator__vazio">
                    <div className="uuid-generator__vazio-icone">
                        <Key size={20} className="uuid-generator__vazio-simbolo" />
                    </div>
                    <div className="uuid-generator__vazio-titulo">Gerador de UUID</div>
                    <div>Escolha a versao e quantidade, clique em Gerar</div>
                </div>
            )}
        </div>
    );
};
