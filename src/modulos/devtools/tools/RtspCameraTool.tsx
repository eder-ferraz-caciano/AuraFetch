import React, { useState, useEffect, useRef, useCallback } from 'react';
import {
    Camera,
    Wifi,
    WifiOff,
    ZoomIn,
    ZoomOut,
    RefreshCw,
    AlertTriangle,
    Play,
    Square,
    Volume2,
    VolumeX,
    Maximize2,
    Download,
    Search,
    BookmarkPlus,
    Trash2,
    ChevronDown as ChevronDownIcon,
} from 'lucide-react';
import { safeFetch } from '../../../compartilhado/rede';
import { isTauri, invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import './RtspCameraTool.css';

type Protocol = 'onvif' | 'hikvision' | 'dahua' | 'generic';
type ConnStatus = 'idle' | 'testing' | 'ok' | 'fail';
type LiveMode = 'off' | 'mjpeg' | 'polling' | 'rtsp_stream';

interface ParsedRtsp {
    user: string;
    pass: string;
    ip: string;
    port: string;
    path: string;
}

interface RtspCameraToolProps {
    onBack?: () => void;
}

function parseRtspUrl(url: string): ParsedRtsp | null {
    const m = url.match(/^rtsp:\/\/(?:([^:@]+):([^@]*)@)?([^:/\s]+):?(\d+)?(\/.*)?\s*$/i);
    if (!m) return null;
    return {
        user: m[1] || '',
        pass: m[2] || '',
        ip: m[3],
        port: m[4] || '554',
        path: m[5] || '/',
    };
}

function basicAuthHeader(user: string, pass: string): string {
    return 'Basic ' + btoa(`${user}:${pass}`);
}

function getMjpegUrls(ip: string, protocol: Protocol): string[] {
    if (protocol === 'onvif') {
        return [`http://${ip}/video1.mjpeg`, `http://${ip}/video.mjpg`, `http://${ip}/mjpeg`];
    }
    if (protocol === 'hikvision') {
        return [`http://${ip}/Streaming/channels/101/httppreview`, `http://${ip}/video.cgi`];
    }
    if (protocol === 'dahua') {
        return [`http://${ip}/cgi-bin/mjpeg?channel=0&subtype=1`, `http://${ip}/cgi-bin/video.cgi`];
    }
    return [`http://${ip}/video.mjpg`, `http://${ip}/mjpeg`, `http://${ip}/video`, `http://${ip}/video1`];
}

function getSnapshotUrls(ip: string, protocol: Protocol): string[] {
    if (protocol === 'onvif') {
        return [
            `http://${ip}/onvif/snapshot`,
            `http://${ip}/snapshot`,
            `http://${ip}/cgi-bin/snapshot.cgi`,
            `http://${ip}/snap.jpg`,
            `http://${ip}/image.jpg`,
        ];
    }
    if (protocol === 'hikvision') {
        return [
            `http://${ip}/ISAPI/Streaming/channels/101/picture`,
            `http://${ip}/Streaming/channels/101/picture`,
            `http://${ip}/onvif/snapshot`,
        ];
    }
    if (protocol === 'dahua') {
        return [
            `http://${ip}/cgi-bin/snapshot.cgi`,
            `http://${ip}/cgi-bin/snapshot.cgi?channel=1`,
            `http://${ip}/onvif/snapshot`,
        ];
    }
    return [
        `http://${ip}/snapshot.jpg`,
        `http://${ip}/snap.jpg`,
        `http://${ip}/cgi-bin/snapshot.cgi`,
        `http://${ip}/image.jpg`,
        `http://${ip}/onvif/snapshot`,
    ];
}

// Descoberta dinâmica da URI de snapshot via ONVIF GetSnapshotUri (SOAP)
async function getOnvifSnapshotUri(ip: string, user: string, pass: string): Promise<string | null> {
    const mediaEndpoints = [
        `http://${ip}/onvif/media`,
        `http://${ip}/onvif/Media`,
        `http://${ip}/onvif/media_service`,
        `http://${ip}/onvif/media2`,
    ];
    const profileTokens = ['Profile_1', 'Profile_2', 'MainStream', '000', 'main', '1'];
    const authHeader = user ? basicAuthHeader(user, pass) : undefined;

    for (const endpoint of mediaEndpoints) {
        for (const token of profileTokens) {
            const soap = `<?xml version="1.0" encoding="utf-8"?>
<soap:Envelope xmlns:soap="http://www.w3.org/2003/05/soap-envelope" xmlns:wsdl="http://www.onvif.org/ver10/media/wsdl">
  <soap:Body>
    <wsdl:GetSnapshotUri>
      <wsdl:ProfileToken>${token}</wsdl:ProfileToken>
    </wsdl:GetSnapshotUri>
  </soap:Body>
</soap:Envelope>`;
            try {
                const res = await safeFetch(endpoint, {
                    method: 'POST',
                    headers: {
                        'Content-Type': 'application/soap+xml',
                        ...(authHeader ? { Authorization: authHeader } : {}),
                    },
                    body: soap,
                    signal: AbortSignal.timeout(5000),
                });
                const text = await res.text();
                // Extract URI from ONVIF response XML
                const m = text.match(/<(?:[^:>]+:)?Uri>([^<]+)<\/(?:[^:>]+:)?Uri>/);
                if (m?.[1]?.startsWith('http')) {
                    return m[1].trim();
                }
            } catch {
                // try next endpoint/token
            }
        }
    }
    return null;
}

// ---- ONVIF Port Discovery & WS-UsernameToken Auth ----

const ONVIF_CANDIDATE_PORTS = [5000, 8899, 80, 8080, 8000, 6688, 443, 554, 2020, 8081, 8181, 37777, 34567];

const ONVIF_PATHS = ['/onvif/device_service', '/onvif/devices', '/', '/onvif'];

const ONVIF_PROBE_BODY = `<?xml version="1.0" encoding="UTF-8"?>
<s:Envelope xmlns:s="http://www.w3.org/2003/05/soap-envelope">
  <s:Body>
    <GetSystemDateAndTime xmlns="http://www.onvif.org/ver10/device/wsdl"/>
  </s:Body>
</s:Envelope>`;

interface DiscoveryLog {
    port: number;
    path: string;
    result: string;
}

async function discoverOnvifPort(
    ip: string,
    onLog?: (log: DiscoveryLog) => void,
): Promise<{ port: number; path: string } | null> {
    for (const port of ONVIF_CANDIDATE_PORTS) {
        for (const path of ONVIF_PATHS) {
            const url = `http://${ip}:${port}${path}`;
            try {
                const res = await safeFetch(url, {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/soap+xml; charset=utf-8' },
                    body: ONVIF_PROBE_BODY,
                    signal: AbortSignal.timeout(2500),
                });
                const text = await res.text();
                const snippet = text.substring(0, 120);
                if (text.includes('Envelope') || text.includes('onvif') || text.includes('ONVIF')) {
                    onLog?.({ port, path, result: `OK (${res.status}) — ${snippet}` });
                    return { port, path };
                }
                // Got a response but not ONVIF — still log it
                onLog?.({ port, path, result: `HTTP ${res.status} — nao ONVIF: ${snippet}` });
            } catch (err) {
                const msg = String(err);
                if (msg.includes('refused') || msg.includes('ECONNREFUSED')) {
                    onLog?.({ port, path, result: 'Conexao recusada' });
                } else if (msg.includes('timeout') || msg.includes('Timeout') || msg.includes('aborted')) {
                    onLog?.({ port, path, result: 'Timeout' });
                } else {
                    onLog?.({ port, path, result: `Erro: ${msg.substring(0, 80)}` });
                }
            }
        }
    }
    return null;
}

const PTZ_DIRECTIONS: ReadonlyArray<{ label: string; action: string; row: number; col: number; isStop?: boolean }> = [
    { label: '↖', action: 'LeftUp', row: 0, col: 0 },
    { label: '↑', action: 'Up', row: 0, col: 1 },
    { label: '↗', action: 'RightUp', row: 0, col: 2 },
    { label: '←', action: 'Left', row: 1, col: 0 },
    { label: '⏹', action: 'Stop', row: 1, col: 1, isStop: true },
    { label: '→', action: 'Right', row: 1, col: 2 },
    { label: '↙', action: 'LeftDown', row: 2, col: 0 },
    { label: '↓', action: 'Down', row: 2, col: 1 },
    { label: '↘', action: 'RightDown', row: 2, col: 2 },
];

const DIRECTION_MAP: Record<string, { pan: number; tilt: number }> = {
    Up: { pan: 0, tilt: 1 },
    Down: { pan: 0, tilt: -1 },
    Left: { pan: -1, tilt: 0 },
    Right: { pan: 1, tilt: 0 },
    LeftUp: { pan: -1, tilt: 1 },
    RightUp: { pan: 1, tilt: 1 },
    LeftDown: { pan: -1, tilt: -1 },
    RightDown: { pan: 1, tilt: -1 },
    Stop: { pan: 0, tilt: 0 },
};

export const RtspCameraTool: React.FC<RtspCameraToolProps> = () => {
    const [url, setUrl] = useState('');
    const [parsed, setParsed] = useState<ParsedRtsp | null>(null);
    const [parseError, setParseError] = useState<string | null>(null);
    const [protocol, setProtocol] = useState<Protocol>('onvif');
    const [connStatus, setConnStatus] = useState<ConnStatus>('idle');
    const [connMessage, setConnMessage] = useState('');
    const [snapshotUrl, setSnapshotUrl] = useState<string | null>(null);
    const [snapshotLoading, setSnapshotLoading] = useState(false);
    const [snapshotError, setSnapshotError] = useState<string | null>(null);
    const [ptzStatus, setPtzStatus] = useState('');
    const [ptzSpeed, setPtzSpeed] = useState(0.5);
    const [isInTauri] = useState(() => isTauri());

    // Live view
    const [liveMode, setLiveMode] = useState<LiveMode>('off');
    const [liveInterval, setLiveInterval] = useState(2);
    const [mjpegSrc, setMjpegSrc] = useState<string | null>(null);
    const [pollingBlobUrl, setPollingBlobUrl] = useState<string | null>(null);
    const [liveRtspOnly, setLiveRtspOnly] = useState(false);
    const [audioEnabled, setAudioEnabled] = useState(false);
    const [liveViewHeight, setLiveViewHeight] = useState(600);
    const [onvifPort, setOnvifPort] = useState<number | null>(null);
    const [onvifDiscovering, setOnvifDiscovering] = useState(false);
    const [onvifStatus, setOnvifStatus] = useState<string | null>(null);
    const [discoveryLogs, setDiscoveryLogs] = useState<DiscoveryLog[]>([]);

    // Saved URLs list
    const STORAGE_KEY = 'aurafetch_rtsp_urls';
    const [savedUrls, setSavedUrls] = useState<string[]>(() => {
        try {
            return JSON.parse(localStorage.getItem(STORAGE_KEY) || '[]');
        } catch {
            return [];
        }
    });
    const [showSavedList, setShowSavedList] = useState(false);

    const persistUrls = (urls: string[]) => {
        setSavedUrls(urls);
        localStorage.setItem(STORAGE_KEY, JSON.stringify(urls));
    };

    const handleSaveUrl = () => {
        const trimmed = url.trim();
        if (!trimmed || savedUrls.includes(trimmed)) return;
        persistUrls([trimmed, ...savedUrls]);
    };

    const handleRemoveUrl = (target: string) => {
        persistUrls(savedUrls.filter((u) => u !== target));
    };

    const handleSelectUrl = (target: string) => {
        handleUrlChange(target);
        setShowSavedList(false);
    };

    // Digital PTZ (software zoom/pan)
    const [digitalZoom, setDigitalZoom] = useState(1);
    const [panX, setPanX] = useState(0);
    const [panY, setPanY] = useState(0);
    const isPanningRef = useRef(false);
    const [arrastando, setArrastando] = useState(false);
    const panStartRef = useRef({ x: 0, y: 0, panX: 0, panY: 0 });

    const snapshotBlobRef = useRef<string | null>(null);
    const pollingBlobRef = useRef<string | null>(null);
    const pollingTimerRef = useRef<ReturnType<typeof setInterval> | null>(null);
    const pollingFailCountRef = useRef(0);
    const ptzTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
    const unlistenRef = useRef<UnlistenFn | null>(null);
    const audioCtxRef = useRef<AudioContext | null>(null);
    const audioTimeRef = useRef(0);
    const audioUnlistenRef = useRef<UnlistenFn | null>(null);

    useEffect(() => {
        return () => {
            if (snapshotBlobRef.current) URL.revokeObjectURL(snapshotBlobRef.current);
            if (pollingBlobRef.current) URL.revokeObjectURL(pollingBlobRef.current);
            if (pollingTimerRef.current) clearInterval(pollingTimerRef.current);
            if (unlistenRef.current) unlistenRef.current();
            if (audioUnlistenRef.current) audioUnlistenRef.current();
            invoke('stop_rtsp_stream').catch(() => {
                /* ignore */
            });
        };
    }, []);

    const handleUrlChange = (value: string) => {
        setUrl(value);
        setParseError(null);
        if (!value.trim()) {
            setParsed(null);
            return;
        }
        const result = parseRtspUrl(value.trim());
        if (result) {
            setParsed(result);
        } else {
            setParsed(null);
            if (value.trim().length > 10) {
                setParseError('URL inválida. Formato esperado: rtsp://usuario:senha@ip:porta/path');
            }
        }
    };

    const isPortRefused = (err: unknown): boolean => {
        const msg = String(err).toLowerCase();
        return (
            msg.includes('refused') ||
            msg.includes('econnrefused') ||
            msg.includes('connection refused') ||
            msg.includes('err_connection_refused')
        );
    };

    const handleTestConnection = async () => {
        if (!parsed) return;
        setConnStatus('testing');
        setConnMessage('');

        const rtspPort = parsed.port || '554';
        const probePorts = Array.from(new Set([rtspPort, '554', '8554']));

        for (const p of probePorts) {
            const probeUrl = `http://${parsed.ip}:${p}`;
            try {
                await safeFetch(probeUrl, { method: 'GET', signal: AbortSignal.timeout(5000) });
                setConnStatus('ok');
                setConnMessage(`Câmera acessível — porta ${p} aberta (${parsed.ip})`);
                return;
            } catch (err) {
                if (!isPortRefused(err)) {
                    setConnStatus('ok');
                    setConnMessage(`Câmera acessível — porta RTSP ${p} respondeu em ${parsed.ip}`);
                    return;
                }
            }
        }

        try {
            const res = await safeFetch(`http://${parsed.ip}`, { method: 'GET', signal: AbortSignal.timeout(4000) });
            setConnStatus('ok');
            setConnMessage(`Interface web acessível (HTTP ${res.status}) em ${parsed.ip}`);
            return;
        } catch (err) {
            if (!isPortRefused(err)) {
                setConnStatus('ok');
                setConnMessage(`Câmera acessível — porta 80 respondeu em ${parsed.ip}`);
                return;
            }
        }

        setConnStatus('fail');
        setConnMessage(`Câmera inacessível em ${parsed.ip}. Verifique o IP e se a câmera está ligada.`);
    };

    // ---- Live View ----

    const stopLive = () => {
        if (unlistenRef.current) {
            unlistenRef.current();
            unlistenRef.current = null;
        }
        if (audioCtxRef.current) {
            audioCtxRef.current.close().catch(() => {
                /* ignore */
            });
            audioCtxRef.current = null;
            audioTimeRef.current = 0;
        }
        if (isInTauri) {
            invoke('stop_rtsp_stream').catch(() => {
                /* ignore */
            });
        }
        setAudioEnabled(false);
        if (pollingTimerRef.current) {
            clearInterval(pollingTimerRef.current);
            pollingTimerRef.current = null;
        }
        if (pollingBlobRef.current) {
            URL.revokeObjectURL(pollingBlobRef.current);
            pollingBlobRef.current = null;
        }
        pollingFailCountRef.current = 0;
        setPollingBlobUrl(null);
        setMjpegSrc(null);
        setLiveRtspOnly(false);
        setLiveMode('off');
    };

    const fetchPollingFrame = async (p: ParsedRtsp, proto: Protocol) => {
        const authHeader = p.user ? basicAuthHeader(p.user, p.pass) : undefined;
        let endpoints = getSnapshotUrls(p.ip, proto);

        if (proto === 'onvif') {
            const discovered = await getOnvifSnapshotUri(p.ip, p.user, p.pass);
            if (discovered) endpoints = [discovered, ...endpoints];
        }

        for (const endpoint of endpoints) {
            try {
                const res = await safeFetch(endpoint, {
                    method: 'GET',
                    headers: authHeader ? { Authorization: authHeader } : {},
                    signal: AbortSignal.timeout(5000),
                });
                if (res.ok) {
                    const blob = await res.blob();
                    if (blob.type.startsWith('image/') || blob.size > 100) {
                        const newUrl = URL.createObjectURL(blob);
                        if (pollingBlobRef.current) URL.revokeObjectURL(pollingBlobRef.current);
                        pollingBlobRef.current = newUrl;
                        pollingFailCountRef.current = 0;
                        setPollingBlobUrl(newUrl);
                        setLiveRtspOnly(false);
                        return;
                    }
                }
            } catch {
                // try next
            }
        }

        // All endpoints failed for this frame
        pollingFailCountRef.current += 1;
        if (pollingFailCountRef.current >= 3) {
            setLiveRtspOnly(true);
        }
    };

    const startMjpeg = (p: ParsedRtsp, proto: Protocol) => {
        const candidates = getMjpegUrls(p.ip, proto);
        // Build URL with basic auth embedded (for <img src> in Tauri WebView)
        const authPrefix = p.user ? `${p.user}:${p.pass}@` : '';
        const withAuth = candidates.map((u) => u.replace('http://', `http://${authPrefix}`));
        setMjpegSrc(withAuth[0]);
        setLiveMode('mjpeg');
    };

    const startPolling = (p: ParsedRtsp, proto: Protocol, intervalSec: number) => {
        setLiveMode('polling');
        fetchPollingFrame(p, proto);
        pollingTimerRef.current = setInterval(() => {
            fetchPollingFrame(p, proto);
        }, intervalSec * 1000);
    };

    const handleStartRtspStream = async () => {
        if (!parsed) return;
        try {
            await invoke('start_rtsp_stream', { url });
            setLiveMode('rtsp_stream');

            const unlistenFrame = await listen<string>('rtsp-frame', (event) => {
                const b64 = event.payload;
                const binary = atob(b64);
                const bytes = new Uint8Array(binary.length);
                for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i);
                const blob = new Blob([bytes], { type: 'image/jpeg' });
                const newUrl = URL.createObjectURL(blob);
                if (pollingBlobRef.current) URL.revokeObjectURL(pollingBlobRef.current);
                pollingBlobRef.current = newUrl;
                setPollingBlobUrl(newUrl);
                setLiveRtspOnly(false);
            });

            // Audio comes from the same ffmpeg process via stderr (pipe:2)
            const unlistenAudio = await listen<string>('rtsp-audio', (event) => {
                if (!audioCtxRef.current) return;
                const ac = audioCtxRef.current;
                const b64 = event.payload;
                const binary = atob(b64);
                const int16 = new Int16Array(binary.length / 2);
                for (let i = 0; i < int16.length; i++) {
                    int16[i] = binary.charCodeAt(i * 2) | (binary.charCodeAt(i * 2 + 1) << 8);
                }
                const float32 = new Float32Array(int16.length);
                for (let i = 0; i < int16.length; i++) float32[i] = int16[i] / 32768;
                const buffer = ac.createBuffer(1, float32.length, 16000);
                buffer.copyToChannel(float32, 0);
                const source = ac.createBufferSource();
                source.buffer = buffer;
                source.connect(ac.destination);
                const startAt = Math.max(ac.currentTime, audioTimeRef.current);
                source.start(startAt);
                audioTimeRef.current = startAt + buffer.duration;
            });
            audioUnlistenRef.current = unlistenAudio;

            unlistenRef.current = () => {
                unlistenFrame();
            };
        } catch {
            // ffmpeg not found — fall back to MJPEG + polling
            startMjpeg(parsed, protocol);
        }
    };

    const handleStartLive = async () => {
        if (!parsed) return;
        stopLive();
        if (isInTauri) {
            await handleStartRtspStream();
        } else {
            startMjpeg(parsed, protocol);
        }
    };

    const handleToggleAudio = () => {
        if (audioEnabled) {
            // Stop audio playback — just close AudioContext (events keep arriving but are ignored)
            if (audioCtxRef.current) {
                audioCtxRef.current.close().catch(() => {
                    /* ignore */
                });
                audioCtxRef.current = null;
                audioTimeRef.current = 0;
            }
            setAudioEnabled(false);
        } else {
            // Start audio playback — create AudioContext so rtsp-audio events start playing
            const ctx = new AudioContext({ sampleRate: 16000 });
            audioCtxRef.current = ctx;
            audioTimeRef.current = ctx.currentTime;
            setAudioEnabled(true);
        }
    };

    const handleMjpegError = () => {
        // MJPEG stream failed → fall back to polling silently
        setMjpegSrc(null);
        if (parsed) startPolling(parsed, protocol, liveInterval);
    };

    // ---- Snapshot (one-shot) ----

    const handleSnapshot = async () => {
        if (!parsed) return;
        setSnapshotLoading(true);
        setSnapshotError(null);

        if (snapshotBlobRef.current) {
            URL.revokeObjectURL(snapshotBlobRef.current);
            snapshotBlobRef.current = null;
            setSnapshotUrl(null);
        }

        // In Tauri mode, use ffmpeg to capture a single frame directly from RTSP
        if (isInTauri) {
            try {
                const b64: string = await invoke('rtsp_snapshot', { url });
                const binary = atob(b64);
                const bytes = new Uint8Array(binary.length);
                for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i);
                const blob = new Blob([bytes], { type: 'image/jpeg' });
                const blobUrl = URL.createObjectURL(blob);
                snapshotBlobRef.current = blobUrl;
                setSnapshotUrl(blobUrl);
                setSnapshotLoading(false);
                return;
            } catch (err) {
                // ffmpeg snapshot failed — fall through to HTTP endpoints
                setSnapshotError(String(err));
                setSnapshotLoading(false);
                return;
            }
        }

        // Browser mode: try HTTP endpoints
        const authHeader = parsed.user ? basicAuthHeader(parsed.user, parsed.pass) : undefined;
        const headers: Record<string, string> = authHeader ? { Authorization: authHeader } : {};
        let endpoints = getSnapshotUrls(parsed.ip, protocol);

        if (protocol === 'onvif') {
            const discovered = await getOnvifSnapshotUri(parsed.ip, parsed.user, parsed.pass);
            if (discovered) endpoints = [discovered, ...endpoints];
        }

        for (const endpoint of endpoints) {
            try {
                const res = await safeFetch(endpoint, { method: 'GET', headers, signal: AbortSignal.timeout(8000) });
                if (res.ok) {
                    const blob = await res.blob();
                    if (blob.type.startsWith('image/') || blob.size > 100) {
                        const blobUrl = URL.createObjectURL(blob);
                        snapshotBlobRef.current = blobUrl;
                        setSnapshotUrl(blobUrl);
                        setSnapshotLoading(false);
                        return;
                    }
                }
            } catch {
                // try next
            }
        }

        setSnapshotError('Não foi possível capturar snapshot. Verifique o protocolo e as credenciais.');
        setSnapshotLoading(false);
    };

    // ---- ONVIF Discovery ----

    const handleDiscoverOnvif = useCallback(async () => {
        if (!parsed) return;
        setOnvifDiscovering(true);
        setOnvifStatus('Buscando porta ONVIF...');
        setOnvifPort(null);
        setDiscoveryLogs([]);

        const logs: DiscoveryLog[] = [];
        const result = await discoverOnvifPort(parsed.ip, (log) => {
            logs.push(log);
            setDiscoveryLogs([...logs]);
            setOnvifStatus(`Testando porta ${log.port}${log.path}...`);
        });

        setDiscoveryLogs([...logs]);

        if (result === null) {
            setOnvifStatus(
                `Nenhuma porta ONVIF encontrada apos testar ${ONVIF_CANDIDATE_PORTS.length} portas. Veja o log abaixo.`,
            );
            setOnvifDiscovering(false);
            return;
        }

        setOnvifPort(result.port);
        setOnvifStatus(`ONVIF encontrado em ${parsed.ip}:${result.port}${result.path}`);
        setOnvifDiscovering(false);
    }, [parsed]);

    // ---- PTZ (ONVIF SOAP ContinuousMove — Yoosee/GWIPC cameras on port 5000) ----

    // Direction unit vectors — multiplied by ptzSpeed (0.1–1.0)
    const ONVIF_PTZ_DIR: Record<string, [number, number]> = {
        Up: [0, 1],
        Down: [0, -1],
        Left: [-1, 0],
        Right: [1, 0],
        LeftUp: [-1, 1],
        RightUp: [1, 1],
        LeftDown: [-1, -1],
        RightDown: [1, -1],
    };

    const sendPtzMove = async (action: string) => {
        if (!parsed || !isInTauri) return;
        const dir = ONVIF_PTZ_DIR[action];
        if (!dir) return;
        try {
            await invoke('onvif_ptz_move', {
                ip: parsed.ip,
                port: 5000,
                user: parsed.user || 'admin',
                pass: parsed.pass || '',
                panX: dir[0] * ptzSpeed,
                panY: dir[1] * ptzSpeed,
            });
            setPtzStatus(`Movendo: ${action}`);
        } catch (err) {
            setPtzStatus(`Erro PTZ: ${err instanceof Error ? err.message : String(err)}`);
        }
    };

    const sendPtzStop = async () => {
        if (!parsed || !isInTauri) return;
        try {
            await invoke('onvif_ptz_stop', {
                ip: parsed.ip,
                port: 5000,
                user: parsed.user || 'admin',
                pass: parsed.pass || '',
            });
            setPtzStatus('Parado');
        } catch (err) {
            setPtzStatus(`Erro PTZ Stop: ${err instanceof Error ? err.message : String(err)}`);
        }
    };

    const handlePtzStart = (action: string) => sendPtzMove(action);
    const handlePtzStop = () => {
        if (ptzTimerRef.current) clearTimeout(ptzTimerRef.current);
        sendPtzStop();
    };

    // ---- Save Snapshot ----

    const handleSaveSnapshot = async () => {
        if (!snapshotUrl) return;
        try {
            const res = await fetch(snapshotUrl);
            const blob = await res.blob();
            const arrayBuf = await blob.arrayBuffer();
            const bytes = new Uint8Array(arrayBuf);

            if (isInTauri) {
                const { save } = await import('@tauri-apps/plugin-dialog');
                const { writeFile } = await import('@tauri-apps/plugin-fs');
                const now = new Date();
                const defaultName = `snapshot_${now.getFullYear()}${String(now.getMonth() + 1).padStart(2, '0')}${String(now.getDate()).padStart(2, '0')}_${String(now.getHours()).padStart(2, '0')}${String(now.getMinutes()).padStart(2, '0')}${String(now.getSeconds()).padStart(2, '0')}.jpg`;
                const filePath = await save({
                    defaultPath: defaultName,
                    filters: [
                        { name: 'Imagem JPEG', extensions: ['jpg', 'jpeg'] },
                        { name: 'Todos', extensions: ['*'] },
                    ],
                });
                if (filePath) {
                    await writeFile(filePath, bytes);
                }
            } else {
                // Browser fallback: download via anchor
                const a = document.createElement('a');
                a.href = snapshotUrl;
                a.download = 'snapshot.jpg';
                a.click();
            }
        } catch (err) {
            console.error('Erro ao salvar snapshot:', err);
        }
    };

    // ---- Digital PTZ handlers ----

    const handleDigitalZoomIn = () => {
        setDigitalZoom((z) => Math.min(z + 0.5, 8));
    };
    const handleDigitalZoomOut = () => {
        setDigitalZoom((z) => {
            const next = Math.max(z - 0.5, 1);
            if (next === 1) {
                setPanX(0);
                setPanY(0);
            }
            return next;
        });
    };
    const handleDigitalZoomReset = () => {
        setDigitalZoom(1);
        setPanX(0);
        setPanY(0);
    };

    const handleViewerMouseDown = (e: React.MouseEvent) => {
        if (digitalZoom <= 1) return;
        isPanningRef.current = true;
        setArrastando(true);
        panStartRef.current = { x: e.clientX, y: e.clientY, panX, panY };
        e.preventDefault();
    };
    const handleViewerMouseMove = (e: React.MouseEvent) => {
        if (!isPanningRef.current) return;
        const dx = e.clientX - panStartRef.current.x;
        const dy = e.clientY - panStartRef.current.y;
        setPanX(panStartRef.current.panX + dx);
        setPanY(panStartRef.current.panY + dy);
    };
    const handleViewerMouseUp = () => {
        isPanningRef.current = false;
        setArrastando(false);
    };
    const handleViewerWheel = (e: React.WheelEvent) => {
        e.preventDefault();
        if (e.deltaY < 0) {
            setDigitalZoom((z) => Math.min(z + 0.25, 8));
        } else {
            setDigitalZoom((z) => {
                const next = Math.max(z - 0.25, 1);
                if (next === 1) {
                    setPanX(0);
                    setPanY(0);
                }
                return next;
            });
        }
    };

    const protocolLabels: Record<Protocol, string> = {
        onvif: 'ONVIF',
        hikvision: 'Hikvision',
        dahua: 'Dahua',
        generic: 'Genérico',
    };

    const liveActive = liveMode !== 'off';

    const b = 'rtsp-camera';

    // Classe de chip com modificador de ativo
    const chip = (active: boolean, extra?: string) =>
        [`${b}__chip`, active && `${b}__chip--ativo`, extra].filter(Boolean).join(' ');

    // Classe de botão PTZ com modificadores de parar/desabilitado
    const ptzBtn = (isStop?: boolean, disabled?: boolean) =>
        [`${b}__ptz-botao`, isStop && `${b}__ptz-botao--parar`, !isStop && disabled && `${b}__ptz-botao--desabilitado`]
            .filter(Boolean)
            .join(' ');

    const sectionTitle = (text: string, accent?: boolean) => (
        <div className={`${b}__secao-titulo${accent ? ` ${b}__secao-titulo--destaque` : ''}`}>{text}</div>
    );

    const estadoUrl = parsed
        ? connStatus === 'ok'
            ? `${b}__url--ok`
            : connStatus === 'fail'
              ? `${b}__url--falha`
              : ''
        : parseError
          ? `${b}__url--erro`
          : '';

    const corLog = (result: string) =>
        result.startsWith('OK')
            ? 'ok'
            : result.includes('recusada')
              ? 'recusado'
              : result.includes('Timeout')
                ? 'timeout'
                : 'erro';

    const imagemAoVivoStyle: React.CSSProperties = {
        ...(liveViewHeight > 0 ? { maxHeight: `${liveViewHeight}px` } : {}),
        transform: `scale(${digitalZoom}) translate(${panX / digitalZoom}px, ${panY / digitalZoom}px)`,
    };
    const imagemAoVivoClasse = `${b}__imagem-ao-vivo${arrastando ? ` ${b}__imagem-ao-vivo--arrastando` : ''}`;

    return (
        <div className={b}>
            {/* ── CORS Warning ── */}
            {!isInTauri && (
                <div className={`${b}__aviso-cors`}>
                    <AlertTriangle size={14} className={`${b}__aviso-cors-icone`} />
                    <span>Modo browser: acesso limitado por CORS. Use o app desktop para controle total.</span>
                </div>
            )}

            {/* ── URL Input + Connection Bar ── */}
            <div className={`${b}__url ${estadoUrl}`.trim()}>
                <div className={`${b}__url-linha`}>
                    <div className={`${b}__url-prefixo`}>
                        <Camera size={14} className={`${b}__url-prefixo-icone`} />
                        <span className={`${b}__url-prefixo-texto`}>RTSP</span>
                    </div>
                    <input
                        type="text"
                        value={url}
                        onChange={(e) => handleUrlChange(e.target.value)}
                        placeholder="rtsp://admin:senha@192.168.1.2:554/onvif1"
                        className={`${b}__url-campo`}
                    />
                    {/* Save + Dropdown buttons */}
                    {url.trim() && !savedUrls.includes(url.trim()) && (
                        <button onClick={handleSaveUrl} title="Salvar URL" className={`${b}__url-salvar`}>
                            <BookmarkPlus size={14} />
                        </button>
                    )}
                    {savedUrls.length > 0 && (
                        <button
                            onClick={() => setShowSavedList(!showSavedList)}
                            title="Cameras salvas"
                            className={`${b}__url-lista-botao${showSavedList ? ` ${b}__url-lista-botao--aberto` : ''}`}
                        >
                            <ChevronDownIcon
                                size={14}
                                className={`${b}__url-lista-seta${showSavedList ? ` ${b}__url-lista-seta--aberta` : ''}`}
                            />
                        </button>
                    )}
                    {/* Inline connection status */}
                    {parsed && connStatus !== 'idle' && (
                        <div className={`${b}__conexao-inline ${b}__conexao-inline--${connStatus}`}>
                            {connStatus === 'testing' && <RefreshCw size={11} className={`${b}__girando`} />}
                            {connStatus === 'ok' && <Wifi size={11} />}
                            {connStatus === 'fail' && <WifiOff size={11} />}
                            <span>
                                {connStatus === 'testing' ? 'Testando' : connStatus === 'ok' ? 'Online' : 'Offline'}
                            </span>
                        </div>
                    )}
                </div>

                {/* Saved URLs list */}
                {showSavedList && savedUrls.length > 0 && (
                    <div className={`${b}__salvas`}>
                        <div className={`${b}__salvas-titulo`}>Cameras salvas ({savedUrls.length})</div>
                        {savedUrls.map((savedUrl) => {
                            const active = savedUrl === url.trim();
                            const p = parseRtspUrl(savedUrl);
                            return (
                                <div
                                    key={savedUrl}
                                    className={`${b}__salva${active ? ` ${b}__salva--ativa` : ''}`}
                                    onClick={() => handleSelectUrl(savedUrl)}
                                >
                                    <Camera size={12} className={`${b}__salva-icone`} />
                                    <div className={`${b}__salva-info`}>
                                        <div className={`${b}__salva-endereco`}>
                                            {p ? `${p.ip}:${p.port}${p.path}` : savedUrl}
                                        </div>
                                        {p && p.user && (
                                            <div className={`${b}__salva-usuario`}>
                                                {p.user}@{p.ip}
                                            </div>
                                        )}
                                    </div>
                                    <button
                                        onClick={(e) => {
                                            e.stopPropagation();
                                            handleRemoveUrl(savedUrl);
                                        }}
                                        title="Remover"
                                        className={`${b}__salva-remover`}
                                    >
                                        <Trash2 size={11} />
                                    </button>
                                </div>
                            );
                        })}
                    </div>
                )}

                {/* Parsed info strip */}
                {parsed && (
                    <div className={`${b}__dados`}>
                        {[
                            { label: 'IP', value: parsed.ip },
                            { label: 'Porta', value: parsed.port },
                            { label: 'User', value: parsed.user || '--' },
                            { label: 'Path', value: parsed.path },
                        ].map(({ label, value }) => (
                            <div key={label} className={`${b}__dado`}>
                                <span className={`${b}__dado-rotulo`}>{label}</span>
                                <span className={`${b}__dado-valor`}>{value}</span>
                            </div>
                        ))}
                    </div>
                )}
            </div>
            {parseError && <div className={`${b}__erro-url`}>{parseError}</div>}

            {/* ── Protocol + Actions ── */}
            {parsed && (
                <div className={`${b}__acoes`}>
                    {/* Protocol chips */}
                    <div className={`${b}__protocolos`}>
                        {(['onvif', 'hikvision', 'dahua', 'generic'] as Protocol[]).map((p) => (
                            <button
                                key={p}
                                onClick={() => {
                                    setProtocol(p);
                                    if (liveActive) stopLive();
                                }}
                                className={chip(protocol === p)}
                            >
                                {protocolLabels[p]}
                            </button>
                        ))}
                    </div>

                    <div className={`${b}__espacador`} />

                    {/* Action buttons */}
                    <div className={`${b}__botoes`}>
                        <button
                            onClick={handleTestConnection}
                            disabled={connStatus === 'testing'}
                            className={`${b}__botao`}
                        >
                            <Wifi size={13} />
                            Testar
                        </button>

                        <button onClick={handleSnapshot} disabled={snapshotLoading} className={`${b}__botao`}>
                            {snapshotLoading ? <RefreshCw size={13} /> : <Camera size={13} />}
                            Snapshot
                        </button>

                        {!liveActive ? (
                            <button onClick={handleStartLive} className={`${b}__botao-live`}>
                                <Play size={13} />
                                Live
                            </button>
                        ) : (
                            <button onClick={stopLive} className={`${b}__botao-live ${b}__botao-live--parar`}>
                                <Square size={13} />
                                Parar
                            </button>
                        )}

                        {/* Audio toggle */}
                        {liveMode === 'rtsp_stream' && isInTauri && (
                            <button
                                onClick={handleToggleAudio}
                                className={`${b}__audio${audioEnabled ? ` ${b}__audio--ativo` : ''}`}
                                title={audioEnabled ? 'Desativar audio' : 'Ativar audio'}
                            >
                                {audioEnabled ? <Volume2 size={14} /> : <VolumeX size={14} />}
                            </button>
                        )}
                    </div>
                </div>
            )}

            {/* ── Connection Status Message ── */}
            {connStatus !== 'idle' && connMessage && (
                <div className={`${b}__conexao-mensagem${connStatus === 'ok' ? ` ${b}__conexao-mensagem--ok` : ''}`}>
                    {connStatus === 'ok' ? <Wifi size={13} /> : <WifiOff size={13} />}
                    {connMessage}
                </div>
            )}

            {/* ── Live View + Controls ── */}
            {liveActive && (
                <div className={`${b}__ao-vivo`}>
                    {/* LEFT: Live View Monitor */}
                    <div className={`${b}__monitor`}>
                        {/* Monitor top bar */}
                        <div className={`${b}__monitor-barra`}>
                            <div className={`${b}__monitor-grupo`}>
                                {/* Recording indicator */}
                                <div className={`${b}__gravando`} />
                                <span className={`${b}__monitor-ip`}>{parsed?.ip || ''}</span>
                            </div>
                            <div className={`${b}__monitor-grupo`}>
                                {digitalZoom > 1 && (
                                    <span className={`${b}__selo ${b}__selo--verde`}>{digitalZoom.toFixed(1)}x</span>
                                )}
                                <span
                                    className={`${b}__selo ${liveMode === 'rtsp_stream' ? `${b}__selo--verde` : `${b}__selo--amarelo`}`}
                                >
                                    {liveMode === 'mjpeg'
                                        ? 'MJPEG'
                                        : liveMode === 'rtsp_stream'
                                          ? 'RTSP'
                                          : `POLL ${liveInterval}s`}
                                </span>
                            </div>
                        </div>

                        {/* Video viewport */}
                        {liveRtspOnly && liveMode !== 'rtsp_stream' ? (
                            <div className={`${b}__sem-http`}>
                                <AlertTriangle size={28} className={`${b}__sem-http-icone`} />
                                <div className={`${b}__sem-http-titulo`}>Camera RTSP pura - sem endpoint HTTP</div>
                                <div className={`${b}__sem-http-url`}>{url}</div>
                                <button
                                    onClick={() => navigator.clipboard.writeText(url)}
                                    className={`${b}__sem-http-copiar`}
                                >
                                    Copiar URL
                                </button>
                            </div>
                        ) : (
                            <div
                                className={`${b}__visor${digitalZoom > 1 ? ` ${b}__visor--ampliado` : ''}`}
                                onMouseDown={handleViewerMouseDown}
                                onMouseMove={handleViewerMouseMove}
                                onMouseUp={handleViewerMouseUp}
                                onMouseLeave={handleViewerMouseUp}
                                onWheel={handleViewerWheel}
                            >
                                {liveMode === 'mjpeg' && mjpegSrc && (
                                    <img
                                        src={mjpegSrc}
                                        alt="Live MJPEG"
                                        onError={handleMjpegError}
                                        draggable={false}
                                        className={imagemAoVivoClasse}
                                        style={imagemAoVivoStyle}
                                    />
                                )}
                                {(liveMode === 'polling' || liveMode === 'rtsp_stream') && pollingBlobUrl && (
                                    <img
                                        src={pollingBlobUrl}
                                        alt={liveMode === 'rtsp_stream' ? 'Live RTSP' : 'Live polling'}
                                        draggable={false}
                                        className={imagemAoVivoClasse}
                                        style={imagemAoVivoStyle}
                                    />
                                )}
                                {(liveMode === 'polling' || liveMode === 'rtsp_stream') && !pollingBlobUrl && (
                                    <div className={`${b}__aguardando`}>
                                        <RefreshCw size={20} className={`${b}__girando-lento`} />
                                        Aguardando frame...
                                    </div>
                                )}
                                {/* Scanline overlay */}
                                <div className={`${b}__scanlines`} />
                            </div>
                        )}
                    </div>

                    {/* RIGHT: Controls Panel */}
                    <div className={`${b}__controles`}>
                        {/* Digital PTZ */}
                        <div className={`${b}__secao`}>
                            {sectionTitle('PTZ Digital')}
                            <div className={`${b}__ptz-grade`}>
                                {PTZ_DIRECTIONS.map((btn) => (
                                    <button
                                        key={btn.action}
                                        onMouseDown={() => {
                                            if (btn.isStop) {
                                                handleDigitalZoomReset();
                                                return;
                                            }
                                            const dir = DIRECTION_MAP[btn.action];
                                            if (digitalZoom <= 1) return;
                                            setPanX((x) => x + dir.pan * -40);
                                            setPanY((y) => y + dir.tilt * 40);
                                        }}
                                        className={ptzBtn(btn.isStop, digitalZoom <= 1)}
                                        style={{ gridRow: btn.row + 1, gridColumn: btn.col + 1 }}
                                        title={btn.isStop ? 'Reset (1x)' : btn.action}
                                    >
                                        {btn.isStop ? 'R' : btn.label}
                                    </button>
                                ))}
                            </div>

                            {/* Zoom controls */}
                            <div className={`${b}__zoom`}>
                                <button
                                    onClick={handleDigitalZoomOut}
                                    disabled={digitalZoom <= 1}
                                    className={`${b}__zoom-botao`}
                                >
                                    <ZoomOut size={14} />
                                </button>
                                <div className={`${b}__zoom-valor`}>{digitalZoom.toFixed(1)}x</div>
                                <button
                                    onClick={handleDigitalZoomIn}
                                    disabled={digitalZoom >= 8}
                                    className={`${b}__zoom-botao`}
                                >
                                    <ZoomIn size={14} />
                                </button>
                            </div>
                            <div className={`${b}__dica`}>Scroll = zoom | Arraste = pan</div>
                        </div>

                        {/* View Size */}
                        <div className={`${b}__secao`}>
                            {sectionTitle('Tamanho')}
                            <div className={`${b}__tamanhos`}>
                                {[400, 600, 800].map((h) => (
                                    <button
                                        key={h}
                                        onClick={() => setLiveViewHeight(h)}
                                        className={chip(liveViewHeight === h)}
                                    >
                                        {h}
                                    </button>
                                ))}
                                <button
                                    onClick={() => setLiveViewHeight(0)}
                                    className={chip(liveViewHeight === 0, `${b}__chip--maximizar`)}
                                >
                                    <Maximize2 size={9} />
                                </button>
                            </div>
                        </div>

                        {/* Hardware PTZ */}
                        {isInTauri && (
                            <div className={`${b}__secao`}>
                                {sectionTitle('PTZ Camera', true)}
                                <div className={`${b}__ptz-grade`}>
                                    {PTZ_DIRECTIONS.map((btn) => (
                                        <button
                                            key={`hw-${btn.action}`}
                                            onMouseDown={() => !btn.isStop && handlePtzStart(btn.action)}
                                            onMouseUp={() => !btn.isStop && handlePtzStop()}
                                            onMouseLeave={() => !btn.isStop && handlePtzStop()}
                                            onClick={() => btn.isStop && handlePtzStop()}
                                            className={ptzBtn(btn.isStop)}
                                            style={{ gridRow: btn.row + 1, gridColumn: btn.col + 1 }}
                                            title={btn.action}
                                        >
                                            {btn.label}
                                        </button>
                                    ))}
                                </div>

                                {/* Speed */}
                                <div className={`${b}__velocidades`}>
                                    {[
                                        { label: 'Lento', value: 0.15 },
                                        { label: 'Medio', value: 0.5 },
                                        { label: 'Rapido', value: 1.0 },
                                    ].map((s) => (
                                        <button
                                            key={s.label}
                                            onClick={() => setPtzSpeed(s.value)}
                                            className={chip(ptzSpeed === s.value, `${b}__chip--velocidade`)}
                                        >
                                            {s.label}
                                        </button>
                                    ))}
                                </div>

                                {ptzStatus && (
                                    <div
                                        className={`${b}__ptz-status${ptzStatus.includes('Erro') ? ` ${b}__ptz-status--erro` : ''}`}
                                    >
                                        {ptzStatus}
                                    </div>
                                )}
                                <div className={`${b}__dica`}>Segure para mover | ONVIF :5000</div>
                            </div>
                        )}
                    </div>
                </div>
            )}

            {/* ── Snapshot Error ── */}
            {snapshotError && <div className={`${b}__snapshot-erro`}>{snapshotError}</div>}

            {/* ── Snapshot Display ── */}
            {snapshotUrl && !liveActive && (
                <div className={`${b}__snapshot`}>
                    <div className={`${b}__snapshot-barra`}>
                        <span className={`${b}__snapshot-titulo`}>Snapshot</span>
                        <button onClick={handleSaveSnapshot} className={`${b}__snapshot-salvar`}>
                            <Download size={11} />
                            Salvar
                        </button>
                    </div>
                    <div className={`${b}__snapshot-moldura`}>
                        <img src={snapshotUrl} alt="Camera snapshot" className={`${b}__snapshot-imagem`} />
                    </div>
                </div>
            )}

            {/* ── ONVIF Discovery ── */}
            {parsed && protocol === 'onvif' && !onvifPort && (
                <div className={`${b}__onvif`}>
                    <div className={`${b}__onvif-cabecalho`}>
                        <span className={`${b}__onvif-titulo`}>ONVIF Discovery</span>
                        <button
                            onClick={handleDiscoverOnvif}
                            disabled={onvifDiscovering}
                            className={`${b}__onvif-descobrir`}
                        >
                            <Search size={11} />
                            {onvifDiscovering ? 'Buscando...' : 'Descobrir'}
                        </button>
                    </div>
                    {onvifStatus && <div className={`${b}__onvif-status`}>{onvifStatus}</div>}
                    {discoveryLogs.length > 0 && (
                        <details className={`${b}__onvif-log`}>
                            <summary className={`${b}__onvif-log-resumo`}>
                                Log ({discoveryLogs.length} tentativas)
                            </summary>
                            <div className={`${b}__onvif-log-lista`}>
                                {discoveryLogs.map((log, i) => (
                                    <div
                                        key={i}
                                        className={`${b}__onvif-log-item ${b}__onvif-log-item--${corLog(log.result)}`}
                                    >
                                        :{log.port}
                                        {log.path} - {log.result}
                                    </div>
                                ))}
                            </div>
                        </details>
                    )}
                </div>
            )}

            {/* ── Polling interval (when not live) ── */}
            {!liveActive && parsed && (
                <div className={`${b}__polling`}>
                    <span>Polling fallback:</span>
                    {[1, 2, 5].map((s) => (
                        <button key={s} onClick={() => setLiveInterval(s)} className={chip(liveInterval === s)}>
                            {s}s
                        </button>
                    ))}
                </div>
            )}

            {/* ── Empty state ── */}
            {!url && (
                <div className={`${b}__vazio`}>
                    <div className={`${b}__vazio-circulo`}>
                        <Camera size={24} className={`${b}__vazio-icone`} />
                    </div>
                    <div className={`${b}__vazio-titulo`}>Testador RTSP</div>
                    <div className={`${b}__vazio-texto`}>
                        Cole a URL RTSP da camera para testar conexao, capturar snapshots e ver o live view
                    </div>
                </div>
            )}
        </div>
    );
};
