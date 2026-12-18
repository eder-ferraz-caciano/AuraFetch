import React, { useState, useRef, useCallback } from 'react';
import { Download, Copy, Layers, Barcode, Trash2, AlertCircle } from 'lucide-react';
import JsBarcode from 'jsbarcode';
import './BarcodeGenerator.css';

interface BarcodeGeneratorProps {
    onBack?: () => void;
}

type BarcodeFormat = 'CODE128' | 'EAN13' | 'CODE39' | 'EAN8' | 'UPCA' | 'ITF14';

interface BarcodeResult {
    text: string;
    svgMarkup: string | null;
    error: string | null;
}

const FORMATS: { id: BarcodeFormat; label: string; hint: string }[] = [
    { id: 'CODE128', label: 'CODE128', hint: 'Qualquer texto' },
    { id: 'EAN13', label: 'EAN-13', hint: '13 digitos' },
    { id: 'EAN8', label: 'EAN-8', hint: '8 digitos' },
    { id: 'UPCA', label: 'UPC-A', hint: '12 digitos' },
    { id: 'CODE39', label: 'CODE39', hint: 'A-Z, 0-9, - . espaco' },
    { id: 'ITF14', label: 'ITF-14', hint: '14 digitos' },
];

function validateLine(input: string, fmt: BarcodeFormat): string | null {
    if (!input.trim()) return 'Vazio';
    switch (fmt) {
        case 'EAN13':
            if (!/^\d+$/.test(input)) return 'Apenas digitos';
            if (input.length !== 13) return `Requer 13 digitos (${input.length})`;
            break;
        case 'EAN8':
            if (!/^\d+$/.test(input)) return 'Apenas digitos';
            if (input.length !== 8) return `Requer 8 digitos (${input.length})`;
            break;
        case 'UPCA':
            if (!/^\d+$/.test(input)) return 'Apenas digitos';
            if (input.length !== 12) return `Requer 12 digitos (${input.length})`;
            break;
        case 'ITF14':
            if (!/^\d+$/.test(input)) return 'Apenas digitos';
            if (input.length !== 14) return `Requer 14 digitos (${input.length})`;
            break;
        case 'CODE39':
            if (!/^[A-Z0-9\-. ]*$/i.test(input)) return 'Caracteres invalidos';
            break;
        case 'CODE128':
            if (input.length > 100) return 'Muito longo (max 100)';
            break;
    }
    return null;
}

export const BarcodeGenerator: React.FC<BarcodeGeneratorProps> = () => {
    const [input, setInput] = useState('');
    const [format, setFormat] = useState<BarcodeFormat>('CODE128');
    const [height, setHeight] = useState(80);
    const [results, setResults] = useState<BarcodeResult[]>([]);
    const [loading, setLoading] = useState(false);
    const [copySuccess, setCopySuccess] = useState<number | null>(null);
    const tempSvgRef = useRef<SVGSVGElement>(null);

    const lineCount = input.split('\n').filter((l) => l.trim()).length;

    const generateBarcode = useCallback(
        (text: string): BarcodeResult => {
            const validationError = validateLine(text, format);
            if (validationError) return { text, svgMarkup: null, error: validationError };

            try {
                const svgNs = 'http://www.w3.org/2000/svg';
                const svg = document.createElementNS(svgNs, 'svg');
                JsBarcode(svg, text, {
                    format,
                    width: 2,
                    height,
                    displayValue: true,
                    fontSize: 14,
                    margin: 10,
                    background: '#ffffff',
                });
                const markup = new XMLSerializer().serializeToString(svg);
                return { text, svgMarkup: markup, error: null };
            } catch (err) {
                return { text, svgMarkup: null, error: err instanceof Error ? err.message : 'Erro' };
            }
        },
        [format, height],
    );

    const handleGenerate = () => {
        const lines = input.split('\n').filter((l) => l.trim());
        if (!lines.length) return;
        setLoading(true);
        const res = lines.map((line) => generateBarcode(line.trim()));
        setResults(res);
        setLoading(false);
    };

    const handleDownload = (svgMarkup: string, label: string) => {
        const canvas = document.createElement('canvas');
        const ctx = canvas.getContext('2d');
        if (!ctx) return;

        const img = new Image();
        img.onload = () => {
            canvas.width = img.width;
            canvas.height = img.height;
            ctx.fillStyle = 'white';
            ctx.fillRect(0, 0, canvas.width, canvas.height);
            ctx.drawImage(img, 0, 0);

            const link = document.createElement('a');
            link.href = canvas.toDataURL('image/png');
            link.download = `barcode-${format}-${label.slice(0, 20).replace(/[^a-z0-9]/gi, '_')}.png`;
            document.body.appendChild(link);
            link.click();
            document.body.removeChild(link);
        };
        img.src = `data:image/svg+xml;base64,${btoa(unescape(encodeURIComponent(svgMarkup)))}`;
    };

    const handleCopySvg = async (svgMarkup: string, idx: number) => {
        try {
            await navigator.clipboard.writeText(svgMarkup);
            setCopySuccess(idx);
            setTimeout(() => setCopySuccess(null), 2000);
        } catch {
            /* ignore */
        }
    };

    const activeFormat = FORMATS.find((f) => f.id === format)!;

    return (
        <div className="barcode-generator">
            {/* Hidden SVG for rendering */}
            <svg ref={tempSvgRef} className="barcode-generator__svg-oculto" />

            {/* ── Header: Format pills ── */}
            <div className="barcode-generator__barra">
                {FORMATS.map((f) => (
                    <button
                        key={f.id}
                        className={`barcode-generator__formato${format === f.id ? ' barcode-generator__formato--ativo' : ''}`}
                        onClick={() => setFormat(f.id)}
                    >
                        {f.label}
                    </button>
                ))}

                <div className="barcode-generator__divisor" />

                {/* Height */}
                <div className="barcode-generator__altura">
                    <span className="barcode-generator__rotulo">Altura</span>
                    <input
                        type="range"
                        min="40"
                        max="200"
                        step="10"
                        value={height}
                        onChange={(e) => setHeight(Number(e.target.value))}
                        className="barcode-generator__altura-controle"
                    />
                    <span className="barcode-generator__altura-valor">{height}</span>
                </div>
            </div>

            {/* ── Format hint ── */}
            <div className="barcode-generator__dica">
                <AlertCircle size={11} className="barcode-generator__dica-icone" />
                <span className="barcode-generator__dica-texto">
                    {activeFormat.label}: {activeFormat.hint}
                </span>
            </div>

            {/* ── Input area ── */}
            <div className="barcode-generator__entrada">
                <div className="barcode-generator__entrada-cabecalho">
                    <span className="barcode-generator__entrada-titulo">Textos (um por linha)</span>
                    {input && (
                        <span className="barcode-generator__contagem">
                            {lineCount} {lineCount === 1 ? 'item' : 'itens'}
                        </span>
                    )}
                </div>
                <textarea
                    value={input}
                    onChange={(e) => setInput(e.target.value)}
                    placeholder={
                        format === 'EAN13'
                            ? '7891234567890\n7894561237890'
                            : format === 'EAN8'
                              ? '78912345\n12345678'
                              : format === 'UPCA'
                                ? '012345678905\n789456123789'
                                : format === 'ITF14'
                                  ? '00012345678905\n10012345678902'
                                  : format === 'CODE39'
                                    ? 'ABC-123\nPRODUCT.456'
                                    : 'SKU-001\nhttps://exemplo.com\nProduto ABC'
                    }
                    spellCheck={false}
                    className="barcode-generator__texto"
                />
            </div>

            {/* ── Generate button ── */}
            <div className="barcode-generator__acoes">
                <button
                    onClick={handleGenerate}
                    disabled={!input.trim() || loading}
                    className="barcode-generator__botao barcode-generator__botao--gerar"
                >
                    <Layers size={12} />
                    {loading ? 'Gerando...' : `Gerar ${lineCount} Barcode${lineCount !== 1 ? 's' : ''}`}
                </button>
                {results.length > 0 && (
                    <button onClick={() => setResults([])} className="barcode-generator__botao">
                        <Trash2 size={12} />
                    </button>
                )}
            </div>

            {/* ── Results ── */}
            {results.length > 0 && (
                <>
                    <div className="barcode-generator__resultados-cabecalho">
                        <span className="barcode-generator__rotulo">Resultados</span>
                        <span
                            className={`barcode-generator__resultados-total${
                                results.every((r) => r.svgMarkup)
                                    ? ' barcode-generator__resultados-total--completo'
                                    : ''
                            }`}
                        >
                            {results.filter((r) => r.svgMarkup).length}/{results.length} gerados
                        </span>
                    </div>
                    <div className="barcode-generator__resultados">
                        {results.map((result, idx) => (
                            <div
                                key={idx}
                                className={`barcode-generator__cartao${result.error ? ' barcode-generator__cartao--erro' : ''}`}
                            >
                                {result.svgMarkup ? (
                                    <div className="barcode-generator__previa">
                                        <div
                                            dangerouslySetInnerHTML={{ __html: result.svgMarkup }}
                                            className="barcode-generator__imagem"
                                        />
                                    </div>
                                ) : (
                                    <div className="barcode-generator__erro">
                                        <AlertCircle size={13} />
                                        {result.error}
                                    </div>
                                )}
                                <div className="barcode-generator__rodape">
                                    <span className="barcode-generator__selo-formato">{format}</span>
                                    <span className="barcode-generator__valor" title={result.text}>
                                        {result.text}
                                    </span>
                                    {result.svgMarkup && (
                                        <div className="barcode-generator__cartao-acoes">
                                            <button
                                                onClick={() => handleCopySvg(result.svgMarkup!, idx)}
                                                className={`barcode-generator__icone-botao barcode-generator__icone-botao--copiar${
                                                    copySuccess === idx
                                                        ? ' barcode-generator__icone-botao--copiado'
                                                        : ''
                                                }`}
                                                title="Copiar SVG"
                                            >
                                                <Copy size={12} />
                                            </button>
                                            <button
                                                onClick={() => handleDownload(result.svgMarkup!, result.text)}
                                                className="barcode-generator__icone-botao"
                                                title="Download PNG"
                                            >
                                                <Download size={12} />
                                            </button>
                                        </div>
                                    )}
                                </div>
                            </div>
                        ))}
                    </div>
                </>
            )}

            {/* ── Empty state ── */}
            {!input && results.length === 0 && (
                <div className="barcode-generator__vazio">
                    <div className="barcode-generator__vazio-icone">
                        <Barcode size={20} className="barcode-generator__vazio-svg" />
                    </div>
                    <div className="barcode-generator__vazio-titulo">Gerador de Barcode</div>
                    <div>Escolha o formato, digite um ou mais textos e clique em Gerar</div>
                </div>
            )}
        </div>
    );
};
