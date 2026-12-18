import React, { useState, useMemo } from 'react';
import { Copy, CreditCard, RefreshCw, Trash2 } from 'lucide-react';
import './CPFCNPJValidator.css';

interface CPFCNPJValidatorProps {
    onBack?: () => void;
}

type DocType = 'CPF' | 'CNPJ' | 'unknown';

// ─── Validation ──────────────────────────

function validateCPF(cpf: string): boolean {
    const d = cpf.replace(/\D/g, '');
    if (d.length !== 11 || /^(\d)\1{10}$/.test(d)) return false;
    let sum = 0;
    for (let i = 0; i < 9; i++) sum += parseInt(d[i], 10) * (10 - i);
    let r = sum % 11;
    const d1 = r < 2 ? 0 : 11 - r;
    sum = 0;
    for (let i = 0; i < 10; i++) sum += parseInt(d[i], 10) * (11 - i);
    r = sum % 11;
    const d2 = r < 2 ? 0 : 11 - r;
    return parseInt(d[9], 10) === d1 && parseInt(d[10], 10) === d2;
}

function validateCNPJ(cnpj: string): boolean {
    const d = cnpj.replace(/\D/g, '');
    if (d.length !== 14 || /^(\d)\1{13}$/.test(d)) return false;
    const m1 = [5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let sum = 0;
    for (let i = 0; i < 12; i++) sum += parseInt(d[i], 10) * m1[i];
    let r = sum % 11;
    const d1 = r < 2 ? 0 : 11 - r;
    const m2 = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    sum = 0;
    for (let i = 0; i < 13; i++) sum += parseInt(d[i], 10) * m2[i];
    r = sum % 11;
    const d2 = r < 2 ? 0 : 11 - r;
    return parseInt(d[12], 10) === d1 && parseInt(d[13], 10) === d2;
}

function formatCPF(s: string): string {
    const d = s.replace(/\D/g, '');
    if (d.length !== 11) return s;
    return `${d.slice(0, 3)}.${d.slice(3, 6)}.${d.slice(6, 9)}-${d.slice(9)}`;
}

function formatCNPJ(s: string): string {
    const d = s.replace(/\D/g, '');
    if (d.length !== 14) return s;
    return `${d.slice(0, 2)}.${d.slice(2, 5)}.${d.slice(5, 8)}/${d.slice(8, 12)}-${d.slice(12)}`;
}

function detectType(input: string): DocType {
    const d = input.replace(/\D/g, '');
    if (d.length === 11) return 'CPF';
    if (d.length === 14) return 'CNPJ';
    return 'unknown';
}

function generateCPF(): string {
    const rnd = () => Math.floor(Math.random() * 10);
    const n = Array.from({ length: 9 }, rnd);
    let sum = n.reduce((a, v, i) => a + v * (10 - i), 0);
    let r = sum % 11;
    n.push(r < 2 ? 0 : 11 - r);
    sum = n.reduce((a, v, i) => a + v * (11 - i), 0);
    r = sum % 11;
    n.push(r < 2 ? 0 : 11 - r);
    const s = n.join('');
    return `${s.slice(0, 3)}.${s.slice(3, 6)}.${s.slice(6, 9)}-${s.slice(9)}`;
}

function generateCNPJ(): string {
    const rnd = () => Math.floor(Math.random() * 10);
    const n = [...Array.from({ length: 8 }, rnd), 0, 0, 0, 1];
    const m1 = [5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let sum = n.reduce((a, v, i) => a + v * m1[i], 0);
    let r = sum % 11;
    n.push(r < 2 ? 0 : 11 - r);
    const m2 = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    sum = n.reduce((a, v, i) => a + v * m2[i], 0);
    r = sum % 11;
    n.push(r < 2 ? 0 : 11 - r);
    const s = n.join('');
    return `${s.slice(0, 2)}.${s.slice(2, 5)}.${s.slice(5, 8)}/${s.slice(8, 12)}-${s.slice(12)}`;
}

// ─── Component ───────────────────────────

export const CPFCNPJValidator: React.FC<CPFCNPJValidatorProps> = () => {
    const [input, setInput] = useState('');
    const [copySuccess, setCopySuccess] = useState<string | null>(null);

    // Deriva tipo, validade, formatacao e erro do documento digitado
    const { docType, isValid, formatted, error } = useMemo<{
        docType: DocType;
        isValid: boolean | null;
        formatted: string;
        error: string | null;
    }>(() => {
        if (!input.trim()) return { docType: 'unknown', isValid: null, formatted: '', error: null };
        const type = detectType(input);
        if (type === 'unknown') {
            const digits = input.replace(/\D/g, '').length;
            return {
                docType: type,
                isValid: null,
                formatted: '',
                error: digits < 11 ? `${digits}/11 digitos (CPF) ou ${digits}/14 (CNPJ)` : 'Formato nao reconhecido',
            };
        }
        if (type === 'CPF')
            return { docType: type, isValid: validateCPF(input), formatted: formatCPF(input), error: null };
        return { docType: type, isValid: validateCNPJ(input), formatted: formatCNPJ(input), error: null };
    }, [input]);

    const handleCopy = async (text: string, key: string) => {
        try {
            await navigator.clipboard.writeText(text);
            setCopySuccess(key);
            setTimeout(() => setCopySuccess(null), 2000);
        } catch {
            /* ignore */
        }
    };

    const digits = input.replace(/\D/g, '');

    const classeCopiar = (key: string, base: string) => `${base}${copySuccess === key ? ` ${base}--copiado` : ''}`;

    return (
        <div className="cpf-cnpj">
            {/* ── Header: Generate buttons ── */}
            <div className="cpf-cnpj__barra">
                <span className="cpf-cnpj__rotulo">Gerar</span>
                <button onClick={() => setInput(generateCPF())} className="cpf-cnpj__botao-gerar">
                    <RefreshCw size={10} /> CPF
                </button>
                <button onClick={() => setInput(generateCNPJ())} className="cpf-cnpj__botao-gerar">
                    <RefreshCw size={10} /> CNPJ
                </button>

                <div className="cpf-cnpj__espacador" />

                {input && (
                    <button onClick={() => setInput('')} className="cpf-cnpj__botao-limpar">
                        <Trash2 size={11} />
                    </button>
                )}
            </div>

            {/* ── Input ── */}
            <div className="cpf-cnpj__painel">
                <div className="cpf-cnpj__painel-cabecalho">
                    <span className="cpf-cnpj__painel-rotulo">Documento</span>
                    <div className="cpf-cnpj__painel-acoes">
                        {docType !== 'unknown' && <span className="cpf-cnpj__tipo">{docType}</span>}
                        {digits.length > 0 && docType === 'unknown' && (
                            <span className="cpf-cnpj__contador">{digits.length} digitos</span>
                        )}
                    </div>
                </div>
                <input
                    type="text"
                    value={input}
                    onChange={(e) => setInput(e.target.value)}
                    placeholder="CPF ou CNPJ (com ou sem mascara)..."
                    spellCheck={false}
                    className="cpf-cnpj__documento"
                />
            </div>

            {/* ── Digit progress (when typing) ── */}
            {digits.length > 0 && docType === 'unknown' && (
                <div className="cpf-cnpj__progresso">
                    <div className="cpf-cnpj__progresso-trilha">
                        <div
                            className="cpf-cnpj__progresso-barra"
                            style={{ width: `${Math.min((digits.length / 14) * 100, 100)}%` }}
                        />
                    </div>
                    <span className="cpf-cnpj__progresso-texto">{error}</span>
                </div>
            )}

            {/* ── Validation result ── */}
            {!error && isValid !== null && (
                <div className="cpf-cnpj__resultado">
                    {/* Status badge */}
                    <div className={`cpf-cnpj__status${isValid ? '' : ' cpf-cnpj__status--invalido'}`}>
                        <span className={`cpf-cnpj__selo${isValid ? '' : ' cpf-cnpj__selo--invalido'}`}>
                            {isValid ? 'VALIDO' : 'INVALIDO'}
                        </span>
                        <span className="cpf-cnpj__status-tipo">{docType}</span>
                        {isValid && <span className="cpf-cnpj__formatado">{formatted}</span>}
                        {isValid && formatted && (
                            <div className="cpf-cnpj__copias">
                                <button
                                    onClick={() => handleCopy(formatted, 'fmt')}
                                    title="Copiar formatado"
                                    className={classeCopiar('fmt', 'cpf-cnpj__botao-copiar')}
                                >
                                    <Copy size={12} />
                                </button>
                                <button
                                    onClick={() => handleCopy(digits, 'raw')}
                                    title="Copiar so digitos"
                                    className={classeCopiar('raw', 'cpf-cnpj__botao-digitos')}
                                >
                                    {copySuccess === 'raw' ? 'OK' : 'RAW'}
                                </button>
                            </div>
                        )}
                    </div>

                    {/* Digit breakdown (visual) */}
                    {isValid && (
                        <div className="cpf-cnpj__digitos">
                            {digits.split('').map((d, i) => {
                                const isCheckDigit = docType === 'CPF' ? i >= 9 : i >= 12;
                                return (
                                    <span
                                        key={i}
                                        className={`cpf-cnpj__digito${isCheckDigit ? ' cpf-cnpj__digito--verificador' : ''}`}
                                    >
                                        {d}
                                    </span>
                                );
                            })}
                        </div>
                    )}
                    {isValid && <div className="cpf-cnpj__legenda">Digitos verificadores em destaque</div>}
                </div>
            )}

            {/* ── Empty state ── */}
            {!input && isValid === null && (
                <div className="cpf-cnpj__vazio">
                    <div className="cpf-cnpj__vazio-icone">
                        <CreditCard size={20} className="cpf-cnpj__vazio-simbolo" />
                    </div>
                    <div className="cpf-cnpj__vazio-titulo">Validador CPF/CNPJ</div>
                    <div>Digite ou gere um documento para validar</div>
                </div>
            )}
        </div>
    );
};
