import React, { useState, useEffect, useMemo } from 'react';
import { Copy, Shield, X, Plus, Trash2 } from 'lucide-react';
import './JWTTool.css';

interface JWTToolProps {
    onBack?: () => void;
}

type Mode = 'decode' | 'generate';

interface DecodedToken {
    header: Record<string, unknown> | null;
    payload: Record<string, unknown> | null;
    signature: string;
    error: string | null;
}

// ─── Helpers ─────────────────────────────

function decodeBase64Url(str: string): string {
    const padded = str.replace(/-/g, '+').replace(/_/g, '/');
    const binary = atob(padded);
    return decodeURIComponent(
        Array.from(binary)
            .map((c) => '%' + ('00' + c.charCodeAt(0).toString(16)).slice(-2))
            .join(''),
    );
}

function base64urlEncode(str: string): string {
    return btoa(str).replace(/\+/g, '-').replace(/\//g, '_').replace(/=/g, '');
}

function formatJson(obj: Record<string, unknown> | null): string {
    if (!obj) return '';
    return JSON.stringify(obj, null, 2);
}

function formatTimestamp(ts: number): string {
    try {
        return new Date(ts * 1000).toLocaleString('pt-BR');
    } catch {
        return String(ts);
    }
}

// ─── Component ───────────────────────────

export const JWTTool: React.FC<JWTToolProps> = () => {
    const [mode, setMode] = useState<Mode>('decode');

    // ── Decode state ──
    const [token, setToken] = useState('');

    // ── Generate state ──
    const [claims, setClaims] = useState<Record<string, string>>(() => ({
        sub: '1234567890',
        name: 'John Doe',
        iat: Math.floor(Date.now() / 1000).toString(),
    }));
    const [agora, setAgora] = useState(() => Math.floor(Date.now() / 1000));
    const [secret, setSecret] = useState('sua-chave-secreta');
    const [newKey, setNewKey] = useState('');
    const [newValue, setNewValue] = useState('');

    // ── Shared ──
    const [copySuccess, setCopySuccess] = useState<string | null>(null);

    // ── Decode logic ──
    // Decodifica o token digitado
    const decoded = useMemo<DecodedToken>(() => {
        if (!token.trim()) return { header: null, payload: null, signature: '', error: null };
        const parts = token.trim().split('.');
        if (parts.length !== 3) {
            return {
                header: null,
                payload: null,
                signature: '',
                error: 'JWT invalido: deve ter 3 partes separadas por ponto (.)',
            };
        }
        try {
            const header = JSON.parse(decodeBase64Url(parts[0])) as Record<string, unknown>;
            const payload = JSON.parse(decodeBase64Url(parts[1])) as Record<string, unknown>;
            return { header, payload, signature: parts[2], error: null };
        } catch {
            return { header: null, payload: null, signature: '', error: 'Falha ao decodificar. Verifique o formato.' };
        }
    }, [token]);

    // Atualiza o relogio usado na checagem de expiracao
    useEffect(() => {
        const id = setInterval(() => setAgora(Math.floor(Date.now() / 1000)), 1000);
        return () => clearInterval(id);
    }, []);

    // ── Generate logic ──
    const generatedToken = useMemo(() => {
        const header = base64urlEncode(JSON.stringify({ alg: 'HS256', typ: 'JWT' }));
        const payload = base64urlEncode(JSON.stringify(claims));
        const signature = base64urlEncode(`${header}.${payload}.${secret}`);
        return `${header}.${payload}.${signature}`;
    }, [claims, secret]);

    const handleAddClaim = () => {
        if (!newKey.trim()) return;
        setClaims((prev) => ({ ...prev, [newKey.trim()]: newValue.trim() }));
        setNewKey('');
        setNewValue('');
    };

    const handleCopy = async (text: string, key: string) => {
        try {
            await navigator.clipboard.writeText(text);
            setCopySuccess(key);
            setTimeout(() => setCopySuccess(null), 2000);
        } catch {
            /* ignore */
        }
    };

    // Classe do botão de copiar conforme o estado de cópia
    const classeCopiar = (key: string) => `jwt-tool__copiar${copySuccess === key ? ' jwt-tool__copiar--copiado' : ''}`;

    // ─── Expiration check ──
    const expInfo =
        decoded.payload && typeof decoded.payload.exp === 'number'
            ? { expired: (decoded.payload.exp as number) < agora, ts: decoded.payload.exp as number }
            : null;

    return (
        <div className="jwt-tool">
            {/* ── Header: Mode pills ── */}
            <div className="jwt-tool__modos">
                <button
                    className={`jwt-tool__modo${mode === 'decode' ? ' jwt-tool__modo--ativo' : ''}`}
                    onClick={() => setMode('decode')}
                >
                    Decodificar
                </button>
                <button
                    className={`jwt-tool__modo${mode === 'generate' ? ' jwt-tool__modo--ativo' : ''}`}
                    onClick={() => setMode('generate')}
                >
                    Gerar
                </button>
            </div>

            {/* ═══════════════════════════════════════ */}
            {/* ── DECODE MODE ── */}
            {/* ═══════════════════════════════════════ */}
            {mode === 'decode' && (
                <>
                    {/* Token input */}
                    <div className="jwt-tool__secao">
                        <div className="jwt-tool__secao-cabecalho">
                            <span className="jwt-tool__secao-titulo">Token JWT</span>
                            {token && (
                                <button onClick={() => setToken('')} className="jwt-tool__limpar">
                                    <Trash2 size={11} />
                                </button>
                            )}
                        </div>
                        <textarea
                            value={token}
                            onChange={(e) => setToken(e.target.value)}
                            placeholder="Cole seu token JWT aqui..."
                            spellCheck={false}
                            className="jwt-tool__token-entrada"
                        />
                    </div>

                    {/* Error */}
                    {decoded.error && <div className="jwt-tool__erro">{decoded.error}</div>}

                    {/* Decoded sections */}
                    {!decoded.error && decoded.header && decoded.payload && (
                        <div className="jwt-tool__decodificado">
                            {/* Expiration badge */}
                            {expInfo && (
                                <div
                                    className={`jwt-tool__expiracao jwt-tool__expiracao--${expInfo.expired ? 'expirado' : 'valido'}`}
                                >
                                    <span className="jwt-tool__expiracao-selo">
                                        {expInfo.expired ? 'EXPIRADO' : 'VALIDO'}
                                    </span>
                                    <span className="jwt-tool__expiracao-data">exp: {formatTimestamp(expInfo.ts)}</span>
                                </div>
                            )}

                            {/* Header + Payload side by side */}
                            <div className="jwt-tool__partes">
                                {/* Header */}
                                <div className="jwt-tool__secao">
                                    <div className="jwt-tool__secao-cabecalho">
                                        <span className="jwt-tool__secao-titulo">Header</span>
                                        <button
                                            onClick={() => handleCopy(formatJson(decoded.header), 'header')}
                                            className={classeCopiar('header')}
                                            title="Copiar"
                                        >
                                            <Copy size={11} />
                                        </button>
                                    </div>
                                    <pre className="jwt-tool__json">{formatJson(decoded.header)}</pre>
                                </div>

                                {/* Payload */}
                                <div className="jwt-tool__secao">
                                    <div className="jwt-tool__secao-cabecalho">
                                        <span className="jwt-tool__secao-titulo">Payload</span>
                                        <button
                                            onClick={() => handleCopy(formatJson(decoded.payload), 'payload')}
                                            className={classeCopiar('payload')}
                                            title="Copiar"
                                        >
                                            <Copy size={11} />
                                        </button>
                                    </div>
                                    <pre className="jwt-tool__json">{formatJson(decoded.payload)}</pre>
                                </div>
                            </div>

                            {/* Signature */}
                            <div className="jwt-tool__secao">
                                <div className="jwt-tool__secao-cabecalho">
                                    <span className="jwt-tool__secao-titulo">Assinatura</span>
                                    <button
                                        onClick={() => handleCopy(decoded.signature, 'sig')}
                                        className={classeCopiar('sig')}
                                        title="Copiar"
                                    >
                                        <Copy size={11} />
                                    </button>
                                </div>
                                <code className="jwt-tool__assinatura">{decoded.signature}</code>
                            </div>

                            {/* Payload claims table */}
                            {decoded.payload && Object.keys(decoded.payload).length > 0 && (
                                <div className="jwt-tool__secao">
                                    <div className="jwt-tool__secao-cabecalho">
                                        <span className="jwt-tool__secao-titulo">
                                            Claims ({Object.keys(decoded.payload).length})
                                        </span>
                                    </div>
                                    <div className="jwt-tool__claims-tabela">
                                        {Object.entries(decoded.payload).map(([key, value]) => {
                                            const isTimestamp =
                                                (key === 'exp' || key === 'iat' || key === 'nbf') &&
                                                typeof value === 'number';
                                            return (
                                                <div key={key} className="jwt-tool__claim-linha">
                                                    <span className="jwt-tool__claim-chave">{key}</span>
                                                    <span className="jwt-tool__claim-valor">
                                                        {typeof value === 'object'
                                                            ? JSON.stringify(value)
                                                            : String(value)}
                                                    </span>
                                                    {isTimestamp && (
                                                        <span className="jwt-tool__claim-data">
                                                            {formatTimestamp(value as number)}
                                                        </span>
                                                    )}
                                                </div>
                                            );
                                        })}
                                    </div>
                                </div>
                            )}
                        </div>
                    )}

                    {/* Empty state */}
                    {!token && !decoded.error && (
                        <div className="jwt-tool__vazio">
                            <div className="jwt-tool__vazio-icone">
                                <Shield size={20} className="jwt-tool__vazio-escudo" />
                            </div>
                            <div className="jwt-tool__vazio-titulo">Decodificador JWT</div>
                            <div>Cole um token para ver header, payload e claims</div>
                        </div>
                    )}
                </>
            )}

            {/* ═══════════════════════════════════════ */}
            {/* ── GENERATE MODE ── */}
            {/* ═══════════════════════════════════════ */}
            {mode === 'generate' && (
                <>
                    {/* Secret */}
                    <div className="jwt-tool__secao">
                        <div className="jwt-tool__secao-cabecalho">
                            <span className="jwt-tool__secao-titulo">Chave Secreta</span>
                        </div>
                        <input
                            type="text"
                            value={secret}
                            onChange={(e) => setSecret(e.target.value)}
                            placeholder="Chave para assinatura..."
                            className="jwt-tool__segredo"
                        />
                    </div>

                    {/* Claims editor */}
                    <div className="jwt-tool__secao">
                        <div className="jwt-tool__secao-cabecalho">
                            <span className="jwt-tool__secao-titulo">Claims ({Object.keys(claims).length})</span>
                        </div>
                        <div className="jwt-tool__editor">
                            {Object.entries(claims).map(([key, value]) => (
                                <div key={key} className="jwt-tool__editor-linha">
                                    <span className="jwt-tool__editor-chave">{key}</span>
                                    <input
                                        type="text"
                                        value={value}
                                        onChange={(e) => setClaims((prev) => ({ ...prev, [key]: e.target.value }))}
                                        className="jwt-tool__editor-valor"
                                    />
                                    <button
                                        onClick={() => {
                                            const updated = { ...claims };
                                            delete updated[key];
                                            setClaims(updated);
                                        }}
                                        className="jwt-tool__remover"
                                    >
                                        <X size={12} />
                                    </button>
                                </div>
                            ))}

                            {/* Add claim row */}
                            <div className="jwt-tool__novo-claim">
                                <input
                                    type="text"
                                    value={newKey}
                                    onChange={(e) => setNewKey(e.target.value)}
                                    onKeyDown={(e) => e.key === 'Enter' && handleAddClaim()}
                                    placeholder="chave"
                                    className="jwt-tool__novo-chave"
                                />
                                <input
                                    type="text"
                                    value={newValue}
                                    onChange={(e) => setNewValue(e.target.value)}
                                    onKeyDown={(e) => e.key === 'Enter' && handleAddClaim()}
                                    placeholder="valor"
                                    className="jwt-tool__novo-valor"
                                />
                                <button
                                    onClick={handleAddClaim}
                                    disabled={!newKey.trim()}
                                    className={`jwt-tool__adicionar${newKey.trim() ? ' jwt-tool__adicionar--ativo' : ''}`}
                                >
                                    <Plus size={12} />
                                </button>
                            </div>
                        </div>
                        <div className="jwt-tool__editor-rodape" />
                    </div>

                    {/* Generated token */}
                    <div className="jwt-tool__secao">
                        <div className="jwt-tool__secao-cabecalho">
                            <span className="jwt-tool__secao-titulo">Token Gerado</span>
                            <button
                                onClick={() => handleCopy(generatedToken, 'token')}
                                className={classeCopiar('token')}
                                title="Copiar token"
                            >
                                <Copy size={11} />
                            </button>
                        </div>
                        <div className="jwt-tool__token-gerado">{generatedToken}</div>
                    </div>

                    {/* Copy button */}
                    <button
                        onClick={() => handleCopy(generatedToken, 'token-btn')}
                        className={`jwt-tool__copiar-token${copySuccess === 'token-btn' ? ' jwt-tool__copiar-token--copiado' : ''}`}
                    >
                        <Copy size={12} />
                        {copySuccess === 'token-btn' ? 'Copiado!' : 'Copiar Token'}
                    </button>

                    {/* Warning */}
                    <div className="jwt-tool__aviso">
                        Assinatura simplificada para demonstracao. Em producao use HMAC-SHA256.
                    </div>
                </>
            )}
        </div>
    );
};
