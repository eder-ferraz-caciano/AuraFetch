import React, { useState, useCallback } from 'react';
import { Activity, Globe, Search, Copy, RotateCw } from 'lucide-react';
import { isTauri, invoke } from '@tauri-apps/api/core';
import { safeFetch } from '../../../compartilhado/rede';
import './NetworkTool.css';

// ─── Types ──────────────────────────────────────────────────

type Tab = 'ping' | 'ipinfo' | 'dns';

interface PingResult {
    seq: number;
    time: number;
    success: boolean;
    error?: string;
}

interface IpInfoData {
    query: string;
    city: string;
    regionName: string;
    country: string;
    countryCode: string;
    timezone: string;
    isp: string;
    org: string;
    lat: number;
    lon: number;
    status: string;
}

interface DnsRecord {
    type: string;
    data: string[];
    error?: string;
}

interface NetworkToolProps {
    onBack?: () => void;
}

// ─── Ping Logic ─────────────────────────────────────────────

const pingBrowser = async (hostname: string): Promise<PingResult> => {
    const start = performance.now();
    try {
        const controller = new AbortController();
        const timer = setTimeout(() => controller.abort(), 5000);
        const target = hostname.includes('://') ? hostname : `https://${hostname}`;
        await safeFetch(target, { method: 'HEAD', signal: controller.signal });
        clearTimeout(timer);
        return { seq: 0, time: Math.round(performance.now() - start), success: true };
    } catch (err) {
        const elapsed = performance.now() - start;
        const msg = err instanceof Error ? err.message : 'Erro';
        if (msg.includes('abort') || elapsed >= 4900) {
            return { seq: 0, time: 0, success: false, error: 'Timeout' };
        }
        return { seq: 0, time: Math.round(elapsed), success: true };
    }
};

const pingTauri = async (hostname: string): Promise<PingResult> => {
    try {
        const ms = await invoke<number>('ping_host', { host: hostname });
        return { seq: 0, time: ms, success: true };
    } catch (err) {
        return { seq: 0, time: 0, success: false, error: err instanceof Error ? err.message : String(err) };
    }
};

const DNS_TYPES = ['A', 'AAAA', 'MX', 'NS', 'TXT'] as const;

// ─── Component ──────────────────────────────────────────────

export const NetworkTool: React.FC<NetworkToolProps> = () => {
    const [activeTab, setActiveTab] = useState<Tab>('ping');
    const [host, setHost] = useState('');

    // Ping
    const [pingCount, setPingCount] = useState(5);
    const [pingResults, setPingResults] = useState<PingResult[]>([]);
    const [pingLoading, setPingLoading] = useState(false);
    const [pingError, setPingError] = useState<string | null>(null);

    // IP Info
    const [ipData, setIpData] = useState<IpInfoData | null>(null);
    const [ipLoading, setIpLoading] = useState(false);
    const [ipError, setIpError] = useState<string | null>(null);
    const [ipFetched, setIpFetched] = useState(false);

    // DNS
    const [dnsResults, setDnsResults] = useState<Record<string, DnsRecord>>({});
    const [dnsLoading, setDnsLoading] = useState(false);
    const [dnsError, setDnsError] = useState<string | null>(null);

    // Shared
    const [copySuccess, setCopySuccess] = useState<string | null>(null);

    // ─── Ping Handlers ──────────────────────

    const handlePing = useCallback(async () => {
        const target = host.trim();
        if (!target) {
            setPingError('Digite um hostname ou IP');
            return;
        }
        setPingLoading(true);
        setPingError(null);
        setPingResults([]);

        const isInTauri = isTauri();
        const all: PingResult[] = [];

        for (let i = 0; i < pingCount; i++) {
            const result = isInTauri ? await pingTauri(target) : await pingBrowser(target);
            result.seq = i + 1;
            all.push(result);
            setPingResults([...all]);
            if (i < pingCount - 1) await new Promise((r) => setTimeout(r, 300));
        }
        setPingLoading(false);
    }, [host, pingCount]);

    // ─── IP Info Handlers ───────────────────

    const fetchIpInfo = useCallback(async () => {
        setIpLoading(true);
        setIpError(null);
        try {
            const res = await fetch(
                'https://ip-api.com/json/?fields=status,message,country,countryCode,regionName,city,lat,lon,timezone,isp,org,query',
            );
            if (!res.ok) throw new Error('Falha ao buscar');
            const data = await res.json();
            if (data.status === 'fail') throw new Error(data.message);
            setIpData(data);
        } catch (err) {
            setIpError(err instanceof Error ? err.message : 'Erro desconhecido');
        } finally {
            setIpLoading(false);
            setIpFetched(true);
        }
    }, []);

    // Troca a aba e busca as infos de IP na primeira abertura
    const trocarAba = (id: Tab) => {
        setActiveTab(id);
        if (id === 'ipinfo' && !ipFetched && !ipLoading) fetchIpInfo();
    };

    // ─── DNS Handlers ───────────────────────

    const handleDnsLookup = useCallback(async () => {
        const domain = host.trim();
        if (!domain) {
            setDnsError('Digite um dominio');
            return;
        }
        setDnsLoading(true);
        setDnsError(null);
        setDnsResults({});

        const results: Record<string, DnsRecord> = {};
        for (const type of DNS_TYPES) {
            try {
                const res = await fetch(
                    `https://cloudflare-dns.com/dns-query?name=${encodeURIComponent(domain)}&type=${type}`,
                    { headers: { Accept: 'application/json' } },
                );
                if (!res.ok) throw new Error(`HTTP ${res.status}`);
                const data = await res.json();
                results[type] = {
                    type,
                    data: data.Answer ? data.Answer.map((r: { data: string }) => r.data) : [],
                };
            } catch (err) {
                results[type] = { type, data: [], error: err instanceof Error ? err.message : 'Erro' };
            }
        }
        setDnsResults(results);
        setDnsLoading(false);
    }, [host]);

    // ─── Shared Helpers ─────────────────────

    const handleCopy = (text: string) => {
        navigator.clipboard.writeText(text).then(() => {
            setCopySuccess(text);
            setTimeout(() => setCopySuccess(null), 2000);
        });
    };

    const handleGo = () => {
        if (activeTab === 'ping') handlePing();
        else if (activeTab === 'dns') handleDnsLookup();
        else fetchIpInfo();
    };

    const handleFormSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        handleGo();
    };

    const isLoading = activeTab === 'ping' ? pingLoading : activeTab === 'dns' ? dnsLoading : ipLoading;

    // Ping stats
    const successCount = pingResults.filter((r) => r.success).length;
    const times = pingResults.filter((r) => r.success).map((r) => r.time);
    const avgTime = times.length > 0 ? Math.round(times.reduce((a, b) => a + b, 0) / times.length) : 0;
    const minTime = times.length > 0 ? Math.min(...times) : 0;
    const maxTime = times.length > 0 ? Math.max(...times) : 0;
    const lossPercent = pingResults.length > 0 ? Math.round((1 - successCount / pingResults.length) * 100) : 0;

    // ─── Render ─────────────────────────────

    return (
        <div className="network-tool">
            {/* ── Tab bar + Input ── */}
            <form onSubmit={handleFormSubmit} className="network-tool__barra">
                <div className="network-tool__barra-linha">
                    {/* Tabs */}
                    {[
                        { id: 'ping' as Tab, label: 'PING', icon: <Activity size={12} /> },
                        { id: 'ipinfo' as Tab, label: 'IP INFO', icon: <Globe size={12} /> },
                        { id: 'dns' as Tab, label: 'DNS', icon: <Search size={12} /> },
                    ].map((t) => (
                        <button
                            key={t.id}
                            type="button"
                            onClick={() => trocarAba(t.id)}
                            className={`network-tool__aba${activeTab === t.id ? ' network-tool__aba--ativa' : ''}`}
                        >
                            {t.icon} {t.label}
                        </button>
                    ))}

                    <div className="network-tool__espacador" />

                    {/* Input area */}
                    {activeTab !== 'ipinfo' ? (
                        <div className="network-tool__entrada">
                            <input
                                type="text"
                                value={host}
                                onChange={(e) => setHost(e.target.value)}
                                placeholder={activeTab === 'ping' ? '192.168.1.1 ou google.com' : 'exemplo.com.br'}
                                className="network-tool__host"
                            />
                            {activeTab === 'ping' && (
                                <select
                                    value={pingCount}
                                    onChange={(e) => setPingCount(parseInt(e.target.value))}
                                    className="network-tool__contagem"
                                >
                                    {[1, 3, 5, 10].map((n) => (
                                        <option key={n} value={n}>
                                            {n}x
                                        </option>
                                    ))}
                                </select>
                            )}
                            <button
                                type="submit"
                                disabled={isLoading || !host.trim()}
                                className={`network-tool__executar${isLoading || !host.trim() ? ' network-tool__executar--inativo' : ''}`}
                            >
                                <Activity size={11} />
                                {isLoading ? '...' : activeTab === 'ping' ? 'Ping' : 'Buscar'}
                            </button>
                        </div>
                    ) : (
                        <div className="network-tool__entrada">
                            <span className="network-tool__auto-detectado">Auto-detectado</span>
                            <button
                                type="button"
                                onClick={fetchIpInfo}
                                disabled={ipLoading}
                                className="network-tool__atualizar"
                            >
                                <RotateCw size={11} className={ipLoading ? 'network-tool__icone-girando' : undefined} />
                                {ipLoading ? '...' : 'Atualizar'}
                            </button>
                        </div>
                    )}
                </div>

                {/* Browser warning for Ping */}
                {activeTab === 'ping' && !isTauri() && (
                    <div className="network-tool__aviso-browser">
                        Modo browser: usa HTTP HEAD (nao e ICMP real). Use o app desktop para ping nativo.
                    </div>
                )}
            </form>

            {/* ── Tab Content ── */}

            {/* ── PING TAB ── */}
            {activeTab === 'ping' && (
                <div className="network-tool__painel">
                    {pingError && <div className="network-tool__erro">{pingError}</div>}

                    {/* Stats grid */}
                    {pingResults.length > 0 && (
                        <div className="network-tool__estatisticas">
                            {[
                                { label: 'Enviados', value: `${pingResults.length}`, variante: '' },
                                {
                                    label: 'Sucesso',
                                    value: `${successCount}`,
                                    variante: successCount > 0 ? ' network-tool__estatistica-valor--sucesso' : '',
                                },
                                {
                                    label: 'Perda',
                                    value: `${lossPercent}%`,
                                    variante: lossPercent > 0 ? ' network-tool__estatistica-valor--perda' : '',
                                },
                                { label: 'Min', value: times.length ? `${minTime}ms` : '-', variante: '' },
                                { label: 'Max', value: times.length ? `${maxTime}ms` : '-', variante: '' },
                            ].map((s) => (
                                <div key={s.label} className="network-tool__estatistica">
                                    <div className="network-tool__estatistica-rotulo">{s.label}</div>
                                    <div className={`network-tool__estatistica-valor${s.variante}`}>{s.value}</div>
                                </div>
                            ))}
                        </div>
                    )}

                    {/* Average */}
                    {times.length > 0 && (
                        <div className="network-tool__media">
                            <span className="network-tool__media-rotulo">Media:</span>
                            <span className="network-tool__media-valor">{avgTime}ms</span>
                        </div>
                    )}

                    {/* Results list */}
                    {pingResults.length > 0 && (
                        <div className="network-tool__resultados">
                            {pingResults.map((r) => (
                                <div
                                    key={r.seq}
                                    className={`network-tool__resultado network-tool__resultado--${r.success ? 'sucesso' : 'falha'}`}
                                >
                                    <span className="network-tool__resultado-seq">{r.seq}</span>
                                    <span className="network-tool__resultado-host">{host}</span>
                                    <span className="network-tool__resultado-tempo">
                                        {r.success ? `${r.time}ms` : r.error}
                                    </span>
                                </div>
                            ))}
                        </div>
                    )}

                    {/* Empty state */}
                    {pingResults.length === 0 && !pingError && !pingLoading && (
                        <div className="network-tool__vazio">
                            <Activity size={28} className="network-tool__vazio-icone" />
                            Digite um IP ou hostname e clique em Ping
                        </div>
                    )}
                </div>
            )}

            {/* ── IP INFO TAB ── */}
            {activeTab === 'ipinfo' && (
                <div className="network-tool__painel">
                    {ipLoading && (
                        <div className="network-tool__carregando">
                            <RotateCw
                                size={18}
                                className="network-tool__carregando-icone network-tool__icone-girando"
                            />
                            Consultando...
                        </div>
                    )}

                    {ipError && <div className="network-tool__erro">{ipError}</div>}

                    {ipData && !ipLoading && (
                        <div className="network-tool__ip-grade">
                            {[
                                { label: 'Meu IP', value: ipData.query, mono: true, copyable: true },
                                { label: 'Pais', value: `${ipData.country} (${ipData.countryCode})`, mono: false },
                                { label: 'Cidade', value: ipData.city || '-', mono: false },
                                { label: 'Regiao', value: ipData.regionName || '-', mono: false },
                                { label: 'ISP', value: ipData.isp, mono: false },
                                { label: 'Timezone', value: ipData.timezone, mono: true },
                                { label: 'Latitude', value: ipData.lat.toFixed(4), mono: true },
                                { label: 'Longitude', value: ipData.lon.toFixed(4), mono: true },
                            ].map((item) => (
                                <div key={item.label} className="network-tool__ip-cartao">
                                    <div className="network-tool__ip-rotulo">{item.label}</div>
                                    <div className="network-tool__ip-conteudo">
                                        <span
                                            className={`network-tool__ip-valor${item.mono ? ' network-tool__ip-valor--mono' : ''}${item.label === 'Meu IP' ? ' network-tool__ip-valor--destaque' : ''}`}
                                        >
                                            {item.value}
                                        </span>
                                        {item.copyable && (
                                            <button
                                                onClick={() => handleCopy(ipData.query)}
                                                className="network-tool__copiar"
                                            >
                                                {copySuccess === ipData.query ? (
                                                    <span className="network-tool__copiado">OK</span>
                                                ) : (
                                                    <Copy size={10} />
                                                )}
                                            </button>
                                        )}
                                    </div>
                                </div>
                            ))}
                        </div>
                    )}

                    {!ipData && !ipLoading && !ipError && (
                        <div className="network-tool__vazio">
                            <Globe size={28} className="network-tool__vazio-icone" />
                            Clique em Atualizar para consultar
                        </div>
                    )}
                </div>
            )}

            {/* ── DNS TAB ── */}
            {activeTab === 'dns' && (
                <div className="network-tool__painel">
                    {dnsError && <div className="network-tool__erro">{dnsError}</div>}

                    {dnsLoading && (
                        <div className="network-tool__carregando">
                            <Search
                                size={18}
                                className="network-tool__carregando-icone network-tool__carregando-icone--dns"
                            />
                            Consultando registros DNS...
                        </div>
                    )}

                    {Object.keys(dnsResults).length > 0 && (
                        <div className="network-tool__dns-lista">
                            {DNS_TYPES.map((type) => {
                                const record = dnsResults[type];
                                if (!record) return null;
                                const hasData = record.data.length > 0 && !record.error;
                                return (
                                    <div key={type} className="network-tool__dns-registro">
                                        <div
                                            className={`network-tool__dns-cabecalho${hasData ? ' network-tool__dns-cabecalho--com-dados' : ''}`}
                                        >
                                            <span
                                                className={`network-tool__dns-tipo${hasData ? ' network-tool__dns-tipo--com-dados' : ''}`}
                                            >
                                                {type}
                                            </span>
                                            <span
                                                className={`network-tool__dns-total${hasData ? ' network-tool__dns-total--com-dados' : ''}`}
                                            >
                                                {record.error ? 'erro' : `${record.data.length}`}
                                            </span>
                                        </div>
                                        {record.error && <div className="network-tool__dns-erro">{record.error}</div>}
                                        {hasData &&
                                            record.data.map((d, i) => (
                                                <div key={i} className="network-tool__dns-linha">
                                                    <span className="network-tool__dns-valor">{d}</span>
                                                    <button
                                                        onClick={() => handleCopy(d)}
                                                        className="network-tool__copiar"
                                                    >
                                                        {copySuccess === d ? (
                                                            <span className="network-tool__copiado network-tool__copiado--dns">
                                                                OK
                                                            </span>
                                                        ) : (
                                                            <Copy size={10} />
                                                        )}
                                                    </button>
                                                </div>
                                            ))}
                                        {!record.error && record.data.length === 0 && (
                                            <div className="network-tool__dns-sem-registros">Sem registros</div>
                                        )}
                                    </div>
                                );
                            })}
                        </div>
                    )}

                    {Object.keys(dnsResults).length === 0 && !dnsLoading && !dnsError && (
                        <div className="network-tool__vazio">
                            <Search size={28} className="network-tool__vazio-icone" />
                            Digite um dominio e clique em Buscar
                        </div>
                    )}
                </div>
            )}
        </div>
    );
};
