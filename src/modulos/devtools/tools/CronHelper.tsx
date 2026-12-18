import React, { useState, useEffect } from 'react';
import { Copy, Clock, Trash2 } from 'lucide-react';
import cronstrue from 'cronstrue';
import './CronHelper.css';

interface CronHelperProps {
    onBack?: () => void;
}

const CRON_PRESETS: { label: string; expr: string }[] = [
    { label: 'Cada minuto', expr: '* * * * *' },
    { label: 'A cada 5 min', expr: '*/5 * * * *' },
    { label: 'A cada hora', expr: '0 * * * *' },
    { label: 'Diario 9h', expr: '0 9 * * *' },
    { label: 'Seg-Sex 9h', expr: '0 9 * * 1-5' },
    { label: '1o do mes', expr: '0 0 1 * *' },
    { label: 'Domingo 0h', expr: '0 0 * * 0' },
    { label: 'A cada 30 min', expr: '*/30 * * * *' },
];

const FIELD_LABELS = ['Minuto', 'Hora', 'Dia', 'Mes', 'DiaSem'];
const FIELD_RANGES = ['0-59', '0-23', '1-31', '1-12', '0-6'];

function getNextExecutions(cronExpr: string, count = 5): Date[] {
    const parts = cronExpr.trim().split(/\s+/);
    if (parts.length < 5) return [];

    const parseField = (field: string, min: number, max: number): number[] => {
        if (field === '*') return Array.from({ length: max - min + 1 }, (_, i) => i + min);
        if (field.includes(','))
            return field
                .split(',')
                .map(Number)
                .filter((n) => n >= min && n <= max);
        if (field.includes('/')) {
            const [base, step] = field.split('/');
            const start = base === '*' ? min : Number(base);
            const s = Number(step);
            const result = [];
            for (let i = start; i <= max; i += s) result.push(i);
            return result;
        }
        if (field.includes('-')) {
            const [start, end] = field.split('-').map(Number);
            return Array.from({ length: end - start + 1 }, (_, i) => i + start);
        }
        const n = Number(field);
        return n >= min && n <= max ? [n] : [];
    };

    try {
        const minutes = parseField(parts[0], 0, 59);
        const hours = parseField(parts[1], 0, 23);
        const days = parseField(parts[2], 1, 31);
        const months = parseField(parts[3], 1, 12);
        const dows = parseField(parts[4], 0, 6);

        const results: Date[] = [];
        let current = new Date();
        current.setSeconds(0, 0);
        current = new Date(current.getTime() + 60000);

        for (let i = 0; i < 100000 && results.length < count; i++) {
            if (
                minutes.includes(current.getMinutes()) &&
                hours.includes(current.getHours()) &&
                days.includes(current.getDate()) &&
                months.includes(current.getMonth() + 1) &&
                dows.includes(current.getDay())
            ) {
                results.push(new Date(current));
            }
            current = new Date(current.getTime() + 60000);
        }
        return results;
    } catch {
        return [];
    }
}

export const CronHelper: React.FC<CronHelperProps> = () => {
    const [expression, setExpression] = useState('');
    const [description, setDescription] = useState<string | null>(null);
    const [error, setError] = useState<string | null>(null);
    const [nextExecutions, setNextExecutions] = useState<Date[]>([]);
    const [copySuccess, setCopySuccess] = useState<string | null>(null);
    const [agora, setAgora] = useState(() => Date.now());

    // Atualiza o relogio usado no tempo relativo das execucoes
    useEffect(() => {
        const id = setInterval(() => setAgora(Date.now()), 30000);
        return () => clearInterval(id);
    }, []);

    useEffect(() => {
        const timer = setTimeout(() => {
            if (!expression.trim()) {
                setDescription(null);
                setError(null);
                setNextExecutions([]);
                return;
            }
            try {
                setDescription(cronstrue.toString(expression, { locale: 'pt_BR' }));
                setNextExecutions(getNextExecutions(expression));
                setError(null);
            } catch {
                setError('Expressao cron invalida');
                setDescription(null);
                setNextExecutions([]);
            }
        }, 300);
        return () => clearTimeout(timer);
    }, [expression]);

    const handleCopy = async (text: string, key: string) => {
        try {
            await navigator.clipboard.writeText(text);
            setCopySuccess(key);
            setTimeout(() => setCopySuccess(null), 2000);
        } catch {
            /* ignore */
        }
    };

    const fields = expression.trim().split(/\s+/);
    const hasValidFields = fields.length === 5;

    const classeCopiar = (key: string) =>
        `cron-helper__botao-copiar${copySuccess === key ? ' cron-helper__botao-copiar--copiado' : ''}`;

    return (
        <div className="cron-helper">
            {/* ── Presets ── */}
            <div className="cron-helper__presets">
                {CRON_PRESETS.map((p, i) => (
                    <button
                        key={i}
                        onClick={() => setExpression(p.expr)}
                        className={`cron-helper__preset${expression === p.expr ? ' cron-helper__preset--ativo' : ''}`}
                    >
                        {p.label}
                    </button>
                ))}
            </div>

            {/* ── Expression input ── */}
            <div className="cron-helper__painel">
                <div className="cron-helper__painel-cabecalho">
                    <span className="cron-helper__painel-rotulo">Expressao Cron</span>
                    <div className="cron-helper__painel-acoes">
                        {expression && (
                            <button
                                onClick={() => handleCopy(expression, 'expr')}
                                className={classeCopiar('expr')}
                                title="Copiar"
                            >
                                <Copy size={11} />
                            </button>
                        )}
                        {expression && (
                            <button onClick={() => setExpression('')} className="cron-helper__botao-limpar">
                                <Trash2 size={11} />
                            </button>
                        )}
                    </div>
                </div>
                <input
                    type="text"
                    value={expression}
                    onChange={(e) => setExpression(e.target.value)}
                    placeholder="* * * * *"
                    spellCheck={false}
                    className="cron-helper__expressao"
                />
            </div>

            {/* ── Field breakdown ── */}
            {hasValidFields && (
                <div className="cron-helper__campos">
                    {fields.map((field, i) => (
                        <div key={i} className="cron-helper__campo">
                            <span className="cron-helper__campo-valor">{field}</span>
                            <span className="cron-helper__campo-nome">{FIELD_LABELS[i]}</span>
                            <span className="cron-helper__campo-faixa">{FIELD_RANGES[i]}</span>
                        </div>
                    ))}
                </div>
            )}

            {/* ── Error ── */}
            {error && <div className="cron-helper__erro">{error}</div>}

            {/* ── Description ── */}
            {!error && description && <div className="cron-helper__descricao">{description}</div>}

            {/* ── Next executions ── */}
            {!error && nextExecutions.length > 0 && (
                <div className="cron-helper__painel">
                    <div className="cron-helper__painel-cabecalho">
                        <span className="cron-helper__painel-rotulo">Proximas Execucoes</span>
                        <span className="cron-helper__contador">{nextExecutions.length}</span>
                    </div>
                    <div className="cron-helper__execucoes">
                        {nextExecutions.map((date, idx) => {
                            const diffMs = date.getTime() - agora;
                            const diffMin = Math.floor(diffMs / 60000);
                            const diffH = Math.floor(diffMin / 60);
                            const diffD = Math.floor(diffH / 24);
                            let relative = '';
                            if (diffD > 0) relative = `em ${diffD}d ${diffH % 24}h`;
                            else if (diffH > 0) relative = `em ${diffH}h ${diffMin % 60}min`;
                            else relative = `em ${diffMin}min`;

                            return (
                                <div
                                    key={idx}
                                    className={`cron-helper__execucao${idx % 2 === 0 ? '' : ' cron-helper__execucao--alternada'}`}
                                >
                                    <span className="cron-helper__execucao-numero">{idx + 1}</span>
                                    <span className="cron-helper__execucao-data">{date.toLocaleString('pt-BR')}</span>
                                    <span className="cron-helper__execucao-relativo">{relative}</span>
                                </div>
                            );
                        })}
                    </div>
                </div>
            )}

            {/* ── Empty state ── */}
            {!expression && !error && (
                <div className="cron-helper__vazio">
                    <div className="cron-helper__vazio-icone">
                        <Clock size={20} className="cron-helper__vazio-simbolo" />
                    </div>
                    <div className="cron-helper__vazio-titulo">Expressao Cron</div>
                    <div>Escolha um preset ou digite uma expressao para decodificar</div>
                </div>
            )}
        </div>
    );
};
