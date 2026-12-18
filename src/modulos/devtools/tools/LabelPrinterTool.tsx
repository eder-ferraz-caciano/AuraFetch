import React, { useState, useEffect } from 'react';
import {
    Printer,
    Send,
    Eye,
    CheckCircle2,
    WifiOff,
    Trash2,
    Info,
    Type,
    BarChart3,
    QrCode,
    Minus,
    Settings,
    ChevronUp,
    ChevronDown,
    ChevronLeft,
    ChevronRight,
    X,
} from 'lucide-react';
import { safeFetch } from '../../../compartilhado/rede';
import {
    parseZplElements,
    parseDplElements,
    elementToZpl,
    elementToDpl,
    reassembleZpl,
    reassembleDpl,
    getElementLabel,
    isEditableConfig,
} from './labelPrinterParsers';
import './LabelPrinterTool.css';
import type { ParsedElement, ElementKind } from './labelPrinterParsers';

type PrinterType = 'zebra' | 'datamax';
type PrintStatus = 'idle' | 'sending' | 'sent' | 'unreachable';

interface LabelPrinterToolProps {
    onBack?: () => void;
}

const DOTS_PER_CM = 80; // 203 dpi ≈ 80 dots/cm

function cmToDots(cm: number): number {
    return Math.round(cm * DOTS_PER_CM);
}

function cmToInches(cm: number): number {
    return +(cm / 2.54).toFixed(4);
}

function buildZplTemplate(wDots: number, hDots: number): string {
    const midX = Math.round(wDots * 0.71);
    const barcodeY = Math.round(hDots * 0.48);
    const qrX = Math.round(wDots * 0.79);
    const sepY = Math.round(hDots * 0.13);
    const sep2Y = Math.round(hDots * 0.47);
    return `^XA
^PW${wDots}
^LL${hDots}
^FO30,20^A0N,28,28^FDMINHA EMPRESA LTDA^FS
^FO30,${sepY}^GB${wDots - 60},2,2^FS
^FO30,${sepY + 15}^A0N,50,50^FDNOME DO PRODUTO^FS
^FO30,${sepY + 75}^A0N,25,25^FDDescricao: Produto exemplo 500ml^FS
^FO30,${sepY + 107}^A0N,25,25^FDSKU: PRD-001234^FS
^FO${midX},${sepY + 75}^A0N,55,55^FDR$ 29,90^FS
^FO30,${sep2Y}^GB${wDots - 60},2,2^FS
^FO30,${barcodeY}
^BY2,3,80
^BCN,80,Y,N,N
^FD7891234567890^FS
^FO${qrX},${barcodeY}
^BQN,2,4
^FDQA,https://exemplo.com.br^FS
^XZ`;
}

function buildDplTemplate(wDots: number, hDots: number): string {
    const wInches = Math.ceil(wDots / 203);
    // Helper: pad number to N digits
    const p = (n: number, len = 4) => String(n).padStart(len, '0');

    const x0 = p(30); // margem esquerda
    const priceX = p(Math.round(wDots * 0.71));
    const sepW = p(wDots - 60);
    const sepY = p(Math.round(hDots * 0.13));
    const prodY = p(Math.round(hDots * 0.13) + 15);
    const descY = p(Math.round(hDots * 0.13) + 75);
    const skuY = p(Math.round(hDots * 0.13) + 107);
    const sep2Y = p(Math.round(hDots * 0.47));
    const bcY = p(Math.round(hDots * 0.48));

    // DPL text:    1A[font:1][rot:1][x:4][y:4][h:3][dados]
    // DPL line:    LO[x:4][y:4][comp:4][esp:3]
    // DPL barcode: 1B[rot:1][tipo:2][x:4][y:4][h:3][narrow:1][dados]
    return `\x02L
D11
H${p(hDots)}
c${wInches}
1A10${x0}${p(20)}028MINHA EMPRESA LTDA
LO${x0}${sepY}${sepW}002
1A10${x0}${prodY}050NOME DO PRODUTO
1A10${x0}${descY}025Descricao: Produto exemplo 500ml
1A10${x0}${skuY}025SKU: PRD-001234
1A10${priceX}${descY}055R$ 29,90
LO${x0}${sep2Y}${sepW}002
1B102${x0}${bcY}${p(80, 3)}07891234567890
E`;
}

function drawSimpleBarcode(ctx: CanvasRenderingContext2D, x: number, y: number, h: number, data: string) {
    const barW = 2;
    let cx = x;
    ctx.fillStyle = '#000';
    for (let i = 0; i < data.length; i++) {
        const code = data.charCodeAt(i) % 16;
        for (let b = 0; b < 4; b++) {
            if ((code >> b) & 1) ctx.fillRect(cx, y, barW, h);
            cx += barW;
        }
        cx += 1;
    }
    ctx.font = `${Math.max(h * 0.15, 8)}px monospace`;
    ctx.fillText(data, x, y + h + 10);
}

function renderDplToCanvas(code: string): string {
    const wDots = 812;
    let hDots = 406;
    for (const raw of code.split('\n')) {
        const line = raw.trim();
        const hMatch = line.match(/^H(\d{4})$/);
        if (hMatch) hDots = parseInt(hMatch[1]);
    }

    const SCALE = 0.5;
    const W = Math.round(wDots * SCALE);
    const H = Math.round(hDots * SCALE);

    const canvas = document.createElement('canvas');
    canvas.width = W;
    canvas.height = H;
    const ctx = canvas.getContext('2d');
    if (!ctx) return '';

    ctx.fillStyle = '#ffffff';
    ctx.fillRect(0, 0, W, H);
    ctx.fillStyle = '#000000';

    for (const raw of code.split('\n')) {
        const line = raw.trim();

        const textMatch = line.match(/^1A(\d)(\d)(\d{4})(\d{4})(\d{3})(.+)$/);
        if (textMatch) {
            const x = parseInt(textMatch[3]) * SCALE;
            const y = parseInt(textMatch[4]) * SCALE;
            const h = parseInt(textMatch[5]) * SCALE;
            const data = textMatch[6];
            const fontSize = Math.max(Math.round(h * 0.75), 8);
            ctx.font = `bold ${fontSize}px sans-serif`;
            ctx.fillStyle = '#000000';
            ctx.fillText(data, x, y + fontSize);
            continue;
        }

        const lineMatch = line.match(/^LO(\d{4})(\d{4})(\d{4})(\d{2,4})$/);
        if (lineMatch) {
            const x = parseInt(lineMatch[1]) * SCALE;
            const y = parseInt(lineMatch[2]) * SCALE;
            const len = parseInt(lineMatch[3]) * SCALE;
            const wid = Math.max(parseInt(lineMatch[4]) * SCALE, 1);
            ctx.fillStyle = '#000000';
            ctx.fillRect(x, y, len, wid);
            continue;
        }

        const bcMatch = line.match(/^1B(\d)(\d{2})(\d{4})(\d{4})(\d{3})(\d)(.+)$/);
        if (bcMatch) {
            const x = parseInt(bcMatch[3]) * SCALE;
            const y = parseInt(bcMatch[4]) * SCALE;
            const h = parseInt(bcMatch[5]) * SCALE;
            const data = bcMatch[7];
            drawSimpleBarcode(ctx, x, y, h, data);
        }
    }

    return canvas.toDataURL('image/png');
}

async function fetchZplPreview(code: string, widthCm: number, heightCm: number): Promise<string> {
    const wIn = cmToInches(widthCm);
    const hIn = cmToInches(heightCm);
    const res = await safeFetch(`http://api.labelary.com/v1/printers/8dpmm/labels/${wIn}x${hIn}/0/`, {
        method: 'POST',
        body: code,
        headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
    });
    if (!res.ok) throw new Error(`Labelary erro ${res.status}`);
    const blob = await res.blob();
    return URL.createObjectURL(blob);
}

const ZPL_REFERENCE = [
    {
        title: 'Tamanho da fonte',
        code: '^A0N,{altura},{largura}',
        example: '^A0N,30,30 (pequena)  ^A0N,60,60 (grande)',
    },
    {
        title: 'Posicao (X,Y)',
        code: '^FO{x},{y}',
        example: '^FO30,20 — X: direita(+) esquerda(-)  Y: baixo(+) cima(-)',
    },
    { title: 'Largura etiqueta', code: '^PW{dots}', example: '^PW812 (10cm)  ^PW1218 (15cm)  1cm = 80 dots' },
    { title: 'Altura etiqueta', code: '^LL{dots}', example: '^LL406 (5cm)  ^LL812 (10cm)  1cm = 80 dots' },
    { title: 'Texto', code: '^FO{x},{y}^A0N,{h},{w}^FD{texto}^FS', example: '^FO50,100^A0N,40,40^FDOla Mundo^FS' },
    { title: 'Linha horizontal', code: '^FO{x},{y}^GB{comp},{esp},{esp}^FS', example: '^FO30,50^GB400,2,2^FS' },
    {
        title: 'Codigo de barras',
        code: '^FO{x},{y}^BY{larg},3,{alt}^BCN...^FD{dados}^FS',
        example: '^FO30,200^BY2,3,80^BCN,80,Y,N,N^FD123456^FS',
    },
    {
        title: 'QR Code',
        code: '^FO{x},{y}^BQN,2,{tam}^FDQA,{dados}^FS',
        example: '^FO600,200^BQN,2,4^FDQA,https://site.com^FS',
    },
];

const DPL_REFERENCE = [
    {
        title: 'Tamanho da fonte',
        code: '1A{f}{r}{x:4}{y:4}{h:3}{texto}',
        example: 'h=025 (pequena)  h=050 (media)  h=080 (grande)',
    },
    {
        title: 'Posicao (X,Y)',
        code: 'x:4 e y:4 no campo 1A',
        example: 'x: direita(+)  y: baixo(+) — ex: 1A1000500100040Texto',
    },
    { title: 'Altura etiqueta', code: 'H{dots:4}', example: 'H0406 (5cm)  H0812 (10cm)  1cm = 80 dots' },
    { title: 'Largura etiqueta', code: 'c{polegadas}', example: 'c4 (10cm)  c6 (15cm)' },
    { title: 'Texto', code: '1A{font}{rot}{x:4}{y:4}{h:3}{texto}', example: '1A1000300020028Minha Empresa' },
    { title: 'Linha horizontal', code: 'LO{x:4}{y:4}{comp:4}{esp:3}', example: 'LO0030005507520002' },
    {
        title: 'Codigo de barras',
        code: '1B{rot}{tipo:2}{x:4}{y:4}{h:3}{narrow}{dados}',
        example: '1B1020030020508007891234567890',
    },
    { title: 'Mover p/ cima', code: 'Diminuir o valor Y', example: 'y=0100 → y=0050 (subiu 50 dots)' },
    { title: 'Mover p/ baixo', code: 'Aumentar o valor Y', example: 'y=0050 → y=0150 (desceu 100 dots)' },
    { title: 'Mover p/ esquerda', code: 'Diminuir o valor X', example: 'x=0300 → x=0100 (moveu esquerda)' },
    { title: 'Mover p/ direita', code: 'Aumentar o valor X', example: 'x=0100 → x=0400 (moveu direita)' },
];

// Common label sizes in cm
const LABEL_PRESETS = [
    { label: '10x5', w: 10, h: 5 },
    { label: '10x8', w: 10, h: 8 },
    { label: '10x15', w: 10, h: 15 },
    { label: '8x5', w: 8, h: 5 },
    { label: '5x2.5', w: 5, h: 2.5 },
];

export const LabelPrinterTool: React.FC<LabelPrinterToolProps> = () => {
    const [printerType, setPrinterType] = useState<PrinterType>('zebra');
    const [ip, setIp] = useState('');
    const [port, setPort] = useState('9100');
    const [code, setCode] = useState('');
    const [previewUrl, setPreviewUrl] = useState<string | null>(null);
    const [printStatus, setPrintStatus] = useState<PrintStatus>('idle');
    const [previewLoading, setPreviewLoading] = useState(false);
    const [previewError, setPreviewError] = useState<string | null>(null);
    const [labelWidthCm, setLabelWidthCm] = useState(10);
    const [labelHeightCm, setLabelHeightCm] = useState(5);
    const [showRef, setShowRef] = useState(false);
    const [elements, setElements] = useState<ParsedElement[]>([]);
    const [selectedIndex, setSelectedIndex] = useState<number | null>(null);
    const [editorMode, setEditorMode] = useState<'visual' | 'raw'>('raw');
    const [nudgeStep, setNudgeStep] = useState(10);

    useEffect(() => {
        return () => {
            if (previewUrl) URL.revokeObjectURL(previewUrl);
        };
    }, [previewUrl]);

    // Define o codigo vindo de fonte nao visual e sincroniza os elementos
    const aplicarCodigo = (novo: string, tipo: PrinterType = printerType) => {
        setCode(novo);
        if (!novo.trim()) {
            setElements([]);
            setSelectedIndex(null);
            return;
        }
        const parsed = tipo === 'zebra' ? parseZplElements(novo) : parseDplElements(novo);
        setElements(parsed);
        if (selectedIndex !== null && selectedIndex >= parsed.length) {
            setSelectedIndex(null);
        }
    };

    const handlePropertyChange = (field: keyof ParsedElement, value: number | string | null) => {
        if (selectedIndex === null) return;
        const updated = [...elements];
        const el = { ...updated[selectedIndex], [field]: value };
        el.raw = printerType === 'zebra' ? elementToZpl(el) : elementToDpl(el);
        updated[selectedIndex] = el;
        const newCode = printerType === 'zebra' ? reassembleZpl(updated) : reassembleDpl(updated);
        setElements(updated);
        setCode(newCode);
        if (newCode.trim()) handlePreview({ codigo: newCode });
    };

    const handleNudge = (axis: 'x' | 'y', delta: number) => {
        if (selectedIndex === null) return;
        const el = elements[selectedIndex];
        if (el.x === null && el.y === null) return;
        const current = axis === 'x' ? (el.x ?? 0) : (el.y ?? 0);
        handlePropertyChange(axis, Math.max(0, current + delta));
    };

    const KIND_ICON: Record<ElementKind, React.ReactNode> = {
        text: <Type size={13} />,
        barcode: <BarChart3 size={13} />,
        qrcode: <QrCode size={13} />,
        line: <Minus size={13} />,
        config: <Settings size={13} />,
        unknown: <Info size={13} />,
    };

    const handleInsertTemplate = async () => {
        const wDots = cmToDots(labelWidthCm);
        const hDots = cmToDots(labelHeightCm);
        const template = printerType === 'zebra' ? buildZplTemplate(wDots, hDots) : buildDplTemplate(wDots, hDots);
        aplicarCodigo(template);
        setPreviewUrl(null);
        setPreviewError(null);
        setEditorMode('visual');
        setSelectedIndex(null);

        if (printerType === 'zebra') {
            setPreviewLoading(true);
            try {
                const url = await fetchZplPreview(template, labelWidthCm, labelHeightCm);
                setPreviewUrl(url);
            } catch (err) {
                setPreviewError(`Falha ao gerar preview: ${err instanceof Error ? err.message : String(err)}`);
            } finally {
                setPreviewLoading(false);
            }
        } else {
            const url = renderDplToCanvas(template);
            if (url) setPreviewUrl(url);
        }
    };

    // Gera o preview; aceita codigo e dimensoes que ainda nao estao no estado
    async function handlePreview(opcoes: { codigo?: string; largura?: number; altura?: number } = {}) {
        const codigo = opcoes.codigo ?? code;
        const largura = opcoes.largura ?? labelWidthCm;
        const altura = opcoes.altura ?? labelHeightCm;
        if (!codigo.trim()) return;

        setPreviewError(null);
        const oldUrl = previewUrl;

        if (printerType === 'datamax') {
            const url = renderDplToCanvas(codigo);
            if (url) {
                setPreviewUrl(url);
                if (oldUrl) URL.revokeObjectURL(oldUrl);
            }
            return;
        }

        setPreviewLoading(true);
        try {
            const url = await fetchZplPreview(codigo, largura, altura);
            setPreviewUrl(url);
            if (oldUrl) URL.revokeObjectURL(oldUrl);
        } catch (err) {
            setPreviewError(`Falha ao gerar preview: ${err instanceof Error ? err.message : String(err)}`);
        } finally {
            setPreviewLoading(false);
        }
    }

    // Muda as dimensoes e recarrega o preview se ja existir um
    const mudarDimensoes = (largura: number, altura: number) => {
        setLabelWidthCm(largura);
        setLabelHeightCm(altura);
        if (!code.trim() || !previewUrl) return;
        if (largura === labelWidthCm && altura === labelHeightCm) return;
        handlePreview({ largura, altura });
    };

    const handlePrint = async () => {
        if (!code.trim()) return;
        if (!ip.trim()) return;

        setPrintStatus('sending');

        try {
            // Impressoras de etiquetas (Zebra/Datamax porta 9100) recebem dados raw
            // e nao retornam resposta HTTP. Usamos timeout curto — se o POST foi
            // aceito pela rede (sem connection refused), os bytes chegaram.
            const controller = new AbortController();
            const timer = setTimeout(() => controller.abort(), 3000);
            await safeFetch(`http://${ip.trim()}:${port}`, {
                method: 'POST',
                body: code,
                headers: { 'Content-Type': 'application/octet-stream' },
                signal: controller.signal,
            });
            clearTimeout(timer);
            setPrintStatus('sent');
        } catch (err) {
            const msg = String(err).toLowerCase();
            const refused =
                msg.includes('refused') ||
                msg.includes('econnrefused') ||
                msg.includes('connection refused') ||
                msg.includes('failed to fetch') ||
                msg.includes('network');
            // Abort/timeout = bytes provavelmente chegaram (impressora nao responde)
            setPrintStatus(refused ? 'unreachable' : 'sent');
        }

        setTimeout(() => setPrintStatus('idle'), 4000);
    };

    const handleClear = () => {
        aplicarCodigo('');
        setPreviewUrl(null);
        setPreviewError(null);
        setPrintStatus('idle');
        setElements([]);
        setSelectedIndex(null);
    };

    const refData = printerType === 'zebra' ? ZPL_REFERENCE : DPL_REFERENCE;
    const canPrint = code.trim() && ip.trim() && printStatus !== 'sending';
    const canPreview = code.trim() && !previewLoading;
    const isPresetActive = (p: (typeof LABEL_PRESETS)[0]) => labelWidthCm === p.w && labelHeightCm === p.h;

    return (
        <div className="label-printer">
            {/* ── Top bar: Printer type + Connection ── */}
            <div className="label-printer__conexao">
                {/* Printer tabs + IP */}
                <div className="label-printer__barra-impressora">
                    {(['zebra', 'datamax'] as PrinterType[]).map((type) => (
                        <button
                            key={type}
                            onClick={() => {
                                setPrinterType(type);
                                setPreviewUrl(null);
                                setPreviewError(null);
                                aplicarCodigo('', type);
                            }}
                            className={`label-printer__aba-impressora${printerType === type ? ' label-printer__aba-impressora--ativa' : ''}`}
                        >
                            {type === 'zebra' ? 'ZEBRA (ZPL)' : 'DATAMAX (DPL)'}
                        </button>
                    ))}
                    <div className="label-printer__espacador" />
                    <div className="label-printer__endereco">
                        <input
                            type="text"
                            value={ip}
                            onChange={(e) => setIp(e.target.value)}
                            placeholder="192.168.1.100"
                            className="label-printer__campo-ip"
                        />
                        <span className="label-printer__separador-porta">:</span>
                        <input
                            type="text"
                            value={port}
                            onChange={(e) => setPort(e.target.value)}
                            className="label-printer__campo-porta"
                        />
                    </div>
                </div>

                {/* Label dimensions strip */}
                <div className="label-printer__dimensoes">
                    <span className="label-printer__dimensoes-titulo">Etiqueta</span>
                    <div className="label-printer__dimensoes-campos">
                        <input
                            type="number"
                            value={labelWidthCm}
                            onChange={(e) =>
                                mudarDimensoes(Math.max(1, parseFloat(e.target.value) || 1), labelHeightCm)
                            }
                            step={0.5}
                            min={1}
                            max={30}
                            className="label-printer__campo-dimensao"
                        />
                        <span className="label-printer__dimensoes-x">x</span>
                        <input
                            type="number"
                            value={labelHeightCm}
                            onChange={(e) => mudarDimensoes(labelWidthCm, Math.max(1, parseFloat(e.target.value) || 1))}
                            step={0.5}
                            min={1}
                            max={30}
                            className="label-printer__campo-dimensao"
                        />
                        <span className="label-printer__dimensoes-unidade">cm</span>
                    </div>
                    <span className="label-printer__dimensoes-dots">
                        {cmToDots(labelWidthCm)}x{cmToDots(labelHeightCm)} dots
                    </span>
                    <div className="label-printer__presets">
                        {LABEL_PRESETS.map((p) => (
                            <button
                                key={p.label}
                                onClick={() => mudarDimensoes(p.w, p.h)}
                                className={`label-printer__preset${isPresetActive(p) ? ' label-printer__preset--ativo' : ''}`}
                            >
                                {p.label}
                            </button>
                        ))}
                    </div>
                </div>
            </div>

            {/* ── Toolbar: Actions ── */}
            <div className="label-printer__acoes">
                <button
                    onClick={handleInsertTemplate}
                    disabled={previewLoading}
                    className={`label-printer__botao-exemplo${previewLoading ? ' label-printer__botao-exemplo--carregando' : ''}`}
                >
                    <Printer size={12} />
                    {previewLoading ? 'Carregando...' : 'Inserir exemplo'}
                </button>
                <button
                    onClick={() => handlePreview()}
                    disabled={!canPreview}
                    className={`label-printer__botao-visualizar${!canPreview ? ' label-printer__botao-visualizar--desabilitado' : ''}`}
                >
                    <Eye size={12} />
                    {previewLoading ? 'Gerando...' : 'Visualizar'}
                </button>

                <div className="label-printer__espacador" />

                <button
                    onClick={() => setShowRef(!showRef)}
                    className={`label-printer__botao-referencia${showRef ? ' label-printer__botao-referencia--ativo' : ''}`}
                >
                    <Info size={11} /> Ref
                </button>

                {code && (
                    <button onClick={handleClear} className="label-printer__botao-limpar">
                        <Trash2 size={12} />
                    </button>
                )}

                <button
                    onClick={handlePrint}
                    disabled={!canPrint}
                    className={`label-printer__botao-imprimir${canPrint ? ' label-printer__botao-imprimir--habilitado' : ''}`}
                >
                    {printStatus === 'sending' ? <Printer size={12} /> : <Send size={12} />}
                    {printStatus === 'sending' ? 'Enviando...' : 'Imprimir'}
                </button>
            </div>

            {/* ── Print Status ── */}
            {printStatus === 'sent' && (
                <div className="label-printer__aviso-envio label-printer__aviso-envio--sucesso">
                    <CheckCircle2 size={14} />
                    Comando enviado para a impressora
                </div>
            )}
            {printStatus === 'unreachable' && (
                <div className="label-printer__aviso-envio label-printer__aviso-envio--erro">
                    <WifiOff size={14} />
                    Impressora inacessivel - verifique IP e se esta ligada
                </div>
            )}
            {previewError && <div className="label-printer__erro-preview">{previewError}</div>}

            {/* ── Code + Preview side by side ── */}
            <div className={`label-printer__area${previewUrl ? ' label-printer__area--com-preview' : ''}`}>
                {/* Code editor */}
                <div className="label-printer__painel">
                    {/* Header bar with mode toggle */}
                    <div className="label-printer__painel-cabecalho">
                        <div className="label-printer__painel-info">
                            <span className="label-printer__painel-titulo">
                                {printerType === 'zebra' ? 'ZPL' : 'DPL'}
                            </span>
                            {code && (
                                <span className="label-printer__painel-selo">{code.split('\n').length} linhas</span>
                            )}
                        </div>
                        {/* Visual / Codigo toggle */}
                        {code && (
                            <div className="label-printer__modos">
                                {(['visual', 'raw'] as const).map((mode) => (
                                    <button
                                        key={mode}
                                        onClick={() => {
                                            setEditorMode(mode);
                                            if (mode === 'visual') setSelectedIndex(null);
                                        }}
                                        className={`label-printer__modo${editorMode === mode ? ' label-printer__modo--ativo' : ''}`}
                                    >
                                        {mode === 'visual' ? 'Visual' : 'Codigo'}
                                    </button>
                                ))}
                            </div>
                        )}
                    </div>

                    {/* Raw textarea mode */}
                    {editorMode === 'raw' && (
                        <textarea
                            value={code}
                            onChange={(e) => aplicarCodigo(e.target.value)}
                            placeholder={
                                printerType === 'zebra'
                                    ? '^XA\n^PW812\n^LL406\n^FO30,20^A0N,28,28^FDTexto^FS\n^XZ'
                                    : '\x02L\nD11\nH0406\nc4\n1A100030002002 8Texto\nE'
                            }
                            spellCheck={false}
                            className="label-printer__codigo"
                        />
                    )}

                    {/* Visual editor mode */}
                    {editorMode === 'visual' && code && (
                        <div
                            className={`label-printer__editor${selectedIndex !== null ? ' label-printer__editor--com-selecao' : ''}`}
                        >
                            {/* Element list */}
                            <div
                                className={`label-printer__lista${selectedIndex !== null ? ' label-printer__lista--com-selecao' : ''}`}
                            >
                                {elements.map((el, i) => {
                                    const selected = selectedIndex === i;
                                    const isStructural =
                                        el.kind === 'config' && (el.configKey === 'STX' || el.configKey === 'ETX');
                                    return (
                                        <div
                                            key={i}
                                            onClick={() => setSelectedIndex(selected ? null : i)}
                                            className={`label-printer__item${selected ? ' label-printer__item--selecionado' : ''}`}
                                        >
                                            <span
                                                className={`label-printer__item-icone${selected ? ' label-printer__item-icone--selecionado' : ''}`}
                                            >
                                                {KIND_ICON[el.kind]}
                                            </span>
                                            <div className="label-printer__item-corpo">
                                                <div
                                                    className={`label-printer__item-nome${isStructural ? ' label-printer__item-nome--estrutural' : ''}`}
                                                >
                                                    {getElementLabel(el)}
                                                </div>
                                            </div>
                                            {el.x !== null && (
                                                <span className="label-printer__item-posicao">
                                                    {el.x},{el.y ?? 0}
                                                </span>
                                            )}
                                        </div>
                                    );
                                })}
                                {elements.length === 0 && (
                                    <div className="label-printer__lista-vazia">Nenhum elemento encontrado</div>
                                )}
                            </div>

                            {/* Property panel */}
                            {selectedIndex !== null &&
                                selectedIndex < elements.length &&
                                (() => {
                                    const el = elements[selectedIndex];
                                    const isStructural =
                                        el.kind === 'config' && (el.configKey === 'STX' || el.configKey === 'ETX');

                                    return (
                                        <div className="label-printer__propriedades">
                                            {/* Header */}
                                            <div className="label-printer__propriedades-cabecalho">
                                                <div className="label-printer__propriedades-info">
                                                    <span className="label-printer__propriedades-icone">
                                                        {KIND_ICON[el.kind]}
                                                    </span>
                                                    <span className="label-printer__propriedades-titulo">
                                                        {el.kind === 'text'
                                                            ? 'Texto'
                                                            : el.kind === 'barcode'
                                                              ? 'Barcode'
                                                              : el.kind === 'qrcode'
                                                                ? 'QR Code'
                                                                : el.kind === 'line'
                                                                  ? 'Separador'
                                                                  : el.kind === 'config'
                                                                    ? 'Config'
                                                                    : 'Elemento'}
                                                    </span>
                                                </div>
                                                <button
                                                    onClick={() => setSelectedIndex(null)}
                                                    className="label-printer__propriedades-fechar"
                                                >
                                                    <X size={12} />
                                                </button>
                                            </div>

                                            {isStructural && (
                                                <div className="label-printer__marcador">
                                                    Marcador de {el.configKey === 'STX' ? 'inicio' : 'fim'} (nao
                                                    editavel)
                                                </div>
                                            )}

                                            {/* Content field */}
                                            {(el.kind === 'text' || el.kind === 'barcode' || el.kind === 'qrcode') && (
                                                <div>
                                                    <div className="label-printer__rotulo">
                                                        {el.kind === 'text' ? 'Conteudo' : 'Dados'}
                                                    </div>
                                                    <input
                                                        type="text"
                                                        value={el.data ?? ''}
                                                        onChange={(e) => handlePropertyChange('data', e.target.value)}
                                                        className="label-printer__campo"
                                                    />
                                                </div>
                                            )}

                                            {/* Config value */}
                                            {el.kind === 'config' && isEditableConfig(el) && (
                                                <div>
                                                    <div className="label-printer__rotulo">Valor</div>
                                                    <input
                                                        type="text"
                                                        value={el.configValue ?? ''}
                                                        onChange={(e) =>
                                                            handlePropertyChange('configValue', e.target.value)
                                                        }
                                                        className="label-printer__campo"
                                                    />
                                                </div>
                                            )}

                                            {/* Position X/Y with nudge */}
                                            {el.x !== null && (
                                                <>
                                                    <div>
                                                        <div className="label-printer__rotulo">Posicao X</div>
                                                        <div className="label-printer__ajuste">
                                                            <button
                                                                className="label-printer__botao-ajuste"
                                                                onClick={() => handleNudge('x', -nudgeStep)}
                                                            >
                                                                <ChevronLeft size={12} />
                                                            </button>
                                                            <input
                                                                type="number"
                                                                value={el.x ?? 0}
                                                                onChange={(e) =>
                                                                    handlePropertyChange(
                                                                        'x',
                                                                        Math.max(0, parseInt(e.target.value) || 0),
                                                                    )
                                                                }
                                                                className="label-printer__campo-numero"
                                                            />
                                                            <button
                                                                className="label-printer__botao-ajuste"
                                                                onClick={() => handleNudge('x', nudgeStep)}
                                                            >
                                                                <ChevronRight size={12} />
                                                            </button>
                                                        </div>
                                                    </div>
                                                    <div>
                                                        <div className="label-printer__rotulo">Posicao Y</div>
                                                        <div className="label-printer__ajuste">
                                                            <button
                                                                className="label-printer__botao-ajuste"
                                                                onClick={() => handleNudge('y', -nudgeStep)}
                                                            >
                                                                <ChevronUp size={12} />
                                                            </button>
                                                            <input
                                                                type="number"
                                                                value={el.y ?? 0}
                                                                onChange={(e) =>
                                                                    handlePropertyChange(
                                                                        'y',
                                                                        Math.max(0, parseInt(e.target.value) || 0),
                                                                    )
                                                                }
                                                                className="label-printer__campo-numero"
                                                            />
                                                            <button
                                                                className="label-printer__botao-ajuste"
                                                                onClick={() => handleNudge('y', nudgeStep)}
                                                            >
                                                                <ChevronDown size={12} />
                                                            </button>
                                                        </div>
                                                    </div>
                                                </>
                                            )}

                                            {/* Font size + bold for text */}
                                            {el.kind === 'text' &&
                                                (() => {
                                                    const isBold =
                                                        printerType === 'zebra'
                                                            ? (el.fontWidth ?? 0) > (el.fontHeight ?? 0)
                                                            : (el.fontId ?? 1) >= 5;
                                                    const toggleBold = () => {
                                                        if (printerType === 'zebra') {
                                                            const h = el.fontHeight ?? 28;
                                                            handlePropertyChange(
                                                                'fontWidth',
                                                                isBold ? h : Math.round(h * 1.5),
                                                            );
                                                        } else {
                                                            handlePropertyChange('fontId', isBold ? 1 : 5);
                                                        }
                                                    };
                                                    return (
                                                        <>
                                                            <div className="label-printer__grade-campos">
                                                                <div>
                                                                    <div className="label-printer__rotulo">Fonte H</div>
                                                                    <input
                                                                        type="number"
                                                                        value={el.fontHeight ?? 28}
                                                                        onChange={(e) =>
                                                                            handlePropertyChange(
                                                                                'fontHeight',
                                                                                Math.max(
                                                                                    8,
                                                                                    parseInt(e.target.value) || 8,
                                                                                ),
                                                                            )
                                                                        }
                                                                        min={8}
                                                                        step={2}
                                                                        className="label-printer__campo-numero"
                                                                    />
                                                                </div>
                                                                {printerType === 'zebra' && (
                                                                    <div>
                                                                        <div className="label-printer__rotulo">
                                                                            Fonte W
                                                                        </div>
                                                                        <input
                                                                            type="number"
                                                                            value={el.fontWidth ?? 28}
                                                                            onChange={(e) =>
                                                                                handlePropertyChange(
                                                                                    'fontWidth',
                                                                                    Math.max(
                                                                                        8,
                                                                                        parseInt(e.target.value) || 8,
                                                                                    ),
                                                                                )
                                                                            }
                                                                            min={8}
                                                                            step={2}
                                                                            className="label-printer__campo-numero"
                                                                        />
                                                                    </div>
                                                                )}
                                                            </div>
                                                            <div>
                                                                <div className="label-printer__rotulo">Estilo</div>
                                                                <button
                                                                    onClick={toggleBold}
                                                                    className={`label-printer__botao-negrito${isBold ? ' label-printer__botao-negrito--ativo' : ''}`}
                                                                >
                                                                    <span className="label-printer__botao-negrito-letra">
                                                                        B
                                                                    </span>
                                                                    {isBold ? 'Negrito' : 'Normal'}
                                                                </button>
                                                                {printerType === 'zebra' && (
                                                                    <div className="label-printer__dica-negrito">
                                                                        ZPL: negrito = largura {'>'} altura da fonte
                                                                    </div>
                                                                )}
                                                            </div>
                                                        </>
                                                    );
                                                })()}

                                            {/* Barcode fields */}
                                            {el.kind === 'barcode' && (
                                                <div className="label-printer__grade-campos">
                                                    <div>
                                                        <div className="label-printer__rotulo">Altura</div>
                                                        <input
                                                            type="number"
                                                            value={el.barcodeHeight ?? 80}
                                                            onChange={(e) =>
                                                                handlePropertyChange(
                                                                    'barcodeHeight',
                                                                    Math.max(10, parseInt(e.target.value) || 10),
                                                                )
                                                            }
                                                            min={10}
                                                            step={5}
                                                            className="label-printer__campo-numero"
                                                        />
                                                    </div>
                                                    <div>
                                                        <div className="label-printer__rotulo">Modulo</div>
                                                        <input
                                                            type="number"
                                                            value={el.barcodeModuleWidth ?? 2}
                                                            onChange={(e) =>
                                                                handlePropertyChange(
                                                                    'barcodeModuleWidth',
                                                                    Math.max(1, parseInt(e.target.value) || 1),
                                                                )
                                                            }
                                                            min={1}
                                                            max={10}
                                                            className="label-printer__campo-numero"
                                                        />
                                                    </div>
                                                </div>
                                            )}

                                            {/* QR size */}
                                            {el.kind === 'qrcode' && (
                                                <div>
                                                    <div className="label-printer__rotulo">Tamanho</div>
                                                    <input
                                                        type="number"
                                                        value={el.qrSize ?? 4}
                                                        onChange={(e) =>
                                                            handlePropertyChange(
                                                                'qrSize',
                                                                Math.max(
                                                                    1,
                                                                    Math.min(10, parseInt(e.target.value) || 1),
                                                                ),
                                                            )
                                                        }
                                                        min={1}
                                                        max={10}
                                                        className="label-printer__campo-numero"
                                                    />
                                                </div>
                                            )}

                                            {/* Line fields */}
                                            {el.kind === 'line' && (
                                                <div className="label-printer__grade-campos">
                                                    <div>
                                                        <div className="label-printer__rotulo">Comprimento</div>
                                                        <input
                                                            type="number"
                                                            value={el.lineLength ?? 100}
                                                            onChange={(e) =>
                                                                handlePropertyChange(
                                                                    'lineLength',
                                                                    Math.max(1, parseInt(e.target.value) || 1),
                                                                )
                                                            }
                                                            min={1}
                                                            step={10}
                                                            className="label-printer__campo-numero"
                                                        />
                                                    </div>
                                                    <div>
                                                        <div className="label-printer__rotulo">Espessura</div>
                                                        <input
                                                            type="number"
                                                            value={el.lineThickness ?? 2}
                                                            onChange={(e) =>
                                                                handlePropertyChange(
                                                                    'lineThickness',
                                                                    Math.max(1, parseInt(e.target.value) || 1),
                                                                )
                                                            }
                                                            min={1}
                                                            max={20}
                                                            className="label-printer__campo-numero"
                                                        />
                                                    </div>
                                                </div>
                                            )}

                                            {/* Nudge step selector */}
                                            {el.x !== null && (
                                                <div>
                                                    <div className="label-printer__rotulo">Passo</div>
                                                    <div className="label-printer__passos">
                                                        {[5, 10, 25, 50].map((step) => (
                                                            <button
                                                                key={step}
                                                                onClick={() => setNudgeStep(step)}
                                                                className={`label-printer__passo${nudgeStep === step ? ' label-printer__passo--ativo' : ''}`}
                                                            >
                                                                {step}
                                                            </button>
                                                        ))}
                                                        <span className="label-printer__passos-unidade">dots</span>
                                                    </div>
                                                </div>
                                            )}

                                            {/* Unknown element: show raw */}
                                            {el.kind === 'unknown' && (
                                                <div>
                                                    <div className="label-printer__rotulo">Codigo bruto</div>
                                                    <div className="label-printer__codigo-bruto">{el.raw}</div>
                                                </div>
                                            )}
                                        </div>
                                    );
                                })()}
                        </div>
                    )}

                    {/* Visual mode but no code */}
                    {editorMode === 'visual' && !code && (
                        <div className="label-printer__editor-vazio">Insira um exemplo para usar o editor visual</div>
                    )}
                </div>

                {/* Preview panel */}
                {previewUrl && (
                    <div className="label-printer__painel">
                        <div className="label-printer__painel-cabecalho">
                            <span className="label-printer__painel-titulo">Preview</span>
                            <span className="label-printer__painel-selo">
                                {printerType === 'zebra' ? 'Labelary API' : 'Local'}
                            </span>
                        </div>
                        <div className="label-printer__preview">
                            <div className="label-printer__preview-papel">
                                <img
                                    src={previewUrl}
                                    alt="Preview da etiqueta"
                                    className="label-printer__preview-imagem"
                                />
                            </div>
                        </div>
                    </div>
                )}
            </div>

            {/* ── Reference Guide ── */}
            {showRef && (
                <div className="label-printer__referencia">
                    <div className="label-printer__referencia-cabecalho">
                        <span className="label-printer__referencia-titulo">
                            Referencia {printerType === 'zebra' ? 'ZPL' : 'DPL'}
                        </span>
                        <span className="label-printer__referencia-escala">1cm = 80 dots | 203 dpi</span>
                    </div>
                    <div className="label-printer__referencia-grade">
                        {refData.map((item, i) => (
                            <div
                                key={i}
                                className={`label-printer__referencia-item${i % 2 === 0 ? ' label-printer__referencia-item--esquerda' : ''}`}
                            >
                                <div className="label-printer__referencia-item-titulo">{item.title}</div>
                                <code className="label-printer__referencia-item-codigo">{item.code}</code>
                                <span className="label-printer__referencia-item-exemplo">{item.example}</span>
                            </div>
                        ))}
                    </div>
                </div>
            )}

            {/* ── Empty state ── */}
            {!code && !showRef && (
                <div className="label-printer__vazio">
                    <div className="label-printer__vazio-icone">
                        <Printer size={24} className="label-printer__vazio-impressora" />
                    </div>
                    <div className="label-printer__vazio-titulo">Impressora de Etiquetas</div>
                    <div className="label-printer__vazio-texto">
                        Insira um exemplo ou escreva codigo {printerType === 'zebra' ? 'ZPL' : 'DPL'} para visualizar e
                        imprimir
                    </div>
                </div>
            )}
        </div>
    );
};
