import React, { useState } from 'react';
import { Download, Copy, Layers, QrCode, Trash2 } from 'lucide-react';
import QRCode from 'qrcode';
import './QRCodeGenerator.css';

interface QRCodeGeneratorProps {
    onBack?: () => void;
}

interface BatchResult {
    text: string;
    dataUrl: string | null;
    error: string | null;
}

export const QRCodeGenerator: React.FC<QRCodeGeneratorProps> = () => {
    const [input, setInput] = useState('');
    const [results, setResults] = useState<BatchResult[]>([]);
    const [loading, setLoading] = useState(false);
    const [copySuccess, setCopySuccess] = useState<number | null>(null);

    // Settings
    const [size, setSize] = useState(300);
    const [darkColor, setDarkColor] = useState('#000000');
    const [lightColor, setLightColor] = useState('#ffffff');

    const lineCount = input.split('\n').filter((l) => l.trim()).length;

    const handleGenerate = async () => {
        const lines = input.split('\n').filter((l) => l.trim());
        if (!lines.length) return;
        setLoading(true);
        const res = await Promise.all(
            lines.map(async (line): Promise<BatchResult> => {
                try {
                    const dataUrl = await QRCode.toDataURL(line.trim(), {
                        errorCorrectionLevel: 'H',
                        width: size,
                        margin: 1,
                        color: { dark: darkColor, light: lightColor },
                    });
                    return { text: line.trim(), dataUrl, error: null };
                } catch {
                    return { text: line.trim(), dataUrl: null, error: 'Invalido' };
                }
            }),
        );
        setResults(res);
        setLoading(false);
    };

    const handleDownload = (dataUrl: string, label?: string) => {
        const link = document.createElement('a');
        link.href = dataUrl;
        link.download = label ? `qr-${label.slice(0, 20).replace(/[^a-z0-9]/gi, '_')}.png` : `qrcode-${Date.now()}.png`;
        document.body.appendChild(link);
        link.click();
        document.body.removeChild(link);
    };

    const handleCopyBase64 = async (dataUrl: string, idx: number) => {
        try {
            await navigator.clipboard.writeText(dataUrl);
            setCopySuccess(idx);
            setTimeout(() => setCopySuccess(null), 2000);
        } catch {
            /* ignore */
        }
    };

    const larguraMaxima = { '--qrcode-generator-largura-maxima': `${Math.min(size, 200)}px` } as React.CSSProperties;

    return (
        <div className="qrcode-generator">
            {/* ── Header: Size + Colors ── */}
            <div className="qrcode-generator__barra">
                {/* Size */}
                <div className="qrcode-generator__grupo">
                    <span className="qrcode-generator__rotulo">Tamanho</span>
                    <input
                        type="range"
                        min="100"
                        max="500"
                        step="10"
                        value={size}
                        onChange={(e) => setSize(Number(e.target.value))}
                        className="qrcode-generator__tamanho-controle"
                    />
                    <span className="qrcode-generator__tamanho-valor">{size}</span>
                </div>

                <div className="qrcode-generator__divisor" />

                {/* Colors */}
                <div className="qrcode-generator__grupo">
                    <span className="qrcode-generator__rotulo">Cor</span>
                    <input
                        type="color"
                        value={darkColor}
                        onChange={(e) => setDarkColor(e.target.value)}
                        className="qrcode-generator__cor"
                    />
                    <span className="qrcode-generator__rotulo">Fundo</span>
                    <input
                        type="color"
                        value={lightColor}
                        onChange={(e) => setLightColor(e.target.value)}
                        className="qrcode-generator__cor"
                    />
                </div>
            </div>

            {/* ── Input area ── */}
            <div className="qrcode-generator__entrada">
                <div className="qrcode-generator__entrada-cabecalho">
                    <span className="qrcode-generator__entrada-titulo">Textos (um por linha)</span>
                    {input && (
                        <span className="qrcode-generator__contagem">
                            {lineCount} {lineCount === 1 ? 'item' : 'itens'}
                        </span>
                    )}
                </div>
                <textarea
                    value={input}
                    onChange={(e) => setInput(e.target.value)}
                    placeholder={'https://exemplo.com\nhttps://google.com\nTexto qualquer'}
                    spellCheck={false}
                    className="qrcode-generator__texto"
                />
            </div>

            {/* ── Generate button ── */}
            <div className="qrcode-generator__acoes">
                <button
                    onClick={handleGenerate}
                    disabled={!input.trim() || loading}
                    className="qrcode-generator__botao qrcode-generator__botao--gerar"
                >
                    <Layers size={12} />
                    {loading ? 'Gerando...' : `Gerar ${lineCount} QR Code${lineCount !== 1 ? 's' : ''}`}
                </button>
                {results.length > 0 && (
                    <button onClick={() => setResults([])} className="qrcode-generator__botao">
                        <Trash2 size={12} />
                    </button>
                )}
            </div>

            {/* ── Results grid ── */}
            {results.length > 0 && (
                <>
                    <div className="qrcode-generator__resultados-cabecalho">
                        <span className="qrcode-generator__rotulo">Resultados</span>
                        <span className="qrcode-generator__resultados-total">
                            {results.filter((r) => r.dataUrl).length}/{results.length} gerados
                        </span>
                    </div>
                    <div className="qrcode-generator__grade">
                        {results.map((result, idx) => (
                            <div
                                key={idx}
                                className={`qrcode-generator__cartao${result.error ? ' qrcode-generator__cartao--erro' : ''}`}
                            >
                                {result.dataUrl ? (
                                    <div
                                        className={`qrcode-generator__previa${
                                            lightColor === '#ffffff' ? ' qrcode-generator__previa--fundo-branco' : ''
                                        }`}
                                    >
                                        <img
                                            src={result.dataUrl}
                                            alt={`QR ${idx + 1}`}
                                            className="qrcode-generator__imagem"
                                            style={larguraMaxima}
                                        />
                                    </div>
                                ) : (
                                    <div className="qrcode-generator__erro">{result.error}</div>
                                )}
                                <div className="qrcode-generator__rodape">
                                    <span className="qrcode-generator__valor" title={result.text}>
                                        {result.text}
                                    </span>
                                    {result.dataUrl && (
                                        <div className="qrcode-generator__cartao-acoes">
                                            <button
                                                onClick={() => handleCopyBase64(result.dataUrl!, idx)}
                                                className={`qrcode-generator__icone-botao qrcode-generator__icone-botao--copiar${
                                                    copySuccess === idx ? ' qrcode-generator__icone-botao--copiado' : ''
                                                }`}
                                                title="Copiar Base64"
                                            >
                                                <Copy size={11} />
                                            </button>
                                            <button
                                                onClick={() => handleDownload(result.dataUrl!, result.text)}
                                                className="qrcode-generator__icone-botao"
                                                title="Download PNG"
                                            >
                                                <Download size={11} />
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
                <div className="qrcode-generator__vazio">
                    <div className="qrcode-generator__vazio-icone">
                        <QrCode size={20} className="qrcode-generator__vazio-svg" />
                    </div>
                    <div className="qrcode-generator__vazio-titulo">Gerador de QR Code</div>
                    <div>Digite um ou mais textos (um por linha) e clique em Gerar</div>
                </div>
            )}
        </div>
    );
};
