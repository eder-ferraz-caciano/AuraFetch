import React, { useState } from 'react';
import {
    QrCode,
    Barcode,
    Key,
    Zap,
    Hash,
    Clock,
    FileText,
    CreditCard,
    Shield,
    ArrowLeft,
    Globe,
    Activity,
    Printer,
    Camera,
    Columns2,
} from 'lucide-react';
import { QRCodeGenerator } from './tools/QRCodeGenerator';
import { BarcodeGenerator } from './tools/BarcodeGenerator';
import { UUIDGenerator } from './tools/UUIDGenerator';
import { Base64Tool } from './tools/Base64Tool';
import { JWTTool } from './tools/JWTTool';
import { CronHelper } from './tools/CronHelper';
import { RegexTester } from './tools/RegexTester';
import { CPFCNPJValidator } from './tools/CPFCNPJValidator';
import { HashCalculator } from './tools/HashCalculator';
import { NetworkTool } from './tools/NetworkTool';
import { PasswordGenerator } from './tools/PasswordGenerator';
import { JsonYamlTool } from './tools/JsonYamlTool';
import { UrlEncodeTool } from './tools/UrlEncodeTool';
import { LabelPrinterTool } from './tools/LabelPrinterTool';
import { RtspCameraTool } from './tools/RtspCameraTool';
import { TextDiffTool } from './tools/TextDiffTool';
import './DevToolsPanel.css';

interface ToolDefinition {
    id: string;
    label: string;
    description: string;
    icon: React.ReactNode;
    component: React.ComponentType<{ onBack: () => void }>;
}

const tools: ToolDefinition[] = [
    {
        id: 'qrcode',
        label: 'Gerador QR Code',
        description: 'Gere códigos QR a partir de texto ou URL',
        icon: <QrCode size={24} />,
        component: QRCodeGenerator,
    },
    {
        id: 'barcode',
        label: 'Gerador Barcode',
        description: 'Crie códigos de barras em vários formatos',
        icon: <Barcode size={24} />,
        component: BarcodeGenerator,
    },
    {
        id: 'uuid',
        label: 'Gerador UUID',
        description: 'Gere UUIDs (v1, v4, v7) em lote',
        icon: <Key size={24} />,
        component: UUIDGenerator,
    },
    {
        id: 'base64',
        label: 'Base64',
        description: 'Codifique e decodifique Base64',
        icon: <Hash size={24} />,
        component: Base64Tool,
    },
    {
        id: 'jwt',
        label: 'JWT',
        description: 'Decodifique e gere tokens JWT',
        icon: <Shield size={24} />,
        component: JWTTool,
    },
    {
        id: 'cron',
        label: 'Expressão Cron',
        description: 'Decodifique e valide expressões cron',
        icon: <Clock size={24} />,
        component: CronHelper,
    },
    {
        id: 'regex',
        label: 'Validador Regex',
        description: 'Teste padrões de expressão regular',
        icon: <FileText size={24} />,
        component: RegexTester,
    },
    {
        id: 'cpfcnpj',
        label: 'Validador CPF/CNPJ',
        description: 'Valide e gere CPF ou CNPJ',
        icon: <CreditCard size={24} />,
        component: CPFCNPJValidator,
    },
    {
        id: 'hash',
        label: 'Gerador Hash',
        description: 'Gere hashes MD5 a partir de texto',
        icon: <Zap size={24} />,
        component: HashCalculator,
    },
    {
        id: 'password',
        label: 'Gerador Senha',
        description: 'Gere senhas aleatórias seguras',
        icon: <Key size={24} />,
        component: PasswordGenerator,
    },
    {
        id: 'jsonyaml',
        label: 'JSON \u2194 YAML',
        description: 'Converta entre JSON e YAML',
        icon: <FileText size={24} />,
        component: JsonYamlTool,
    },
    {
        id: 'urlencode',
        label: 'URL Codificação',
        description: 'Codifique e decodifique URLs',
        icon: <Globe size={24} />,
        component: UrlEncodeTool,
    },
    {
        id: 'network',
        label: 'Rede',
        description: 'Ping, IP Info e DNS Lookup',
        icon: <Activity size={24} />,
        component: NetworkTool,
    },
    {
        id: 'labelprinter',
        label: 'Impressora Etiquetas',
        description: 'Enviar ZPL/DPL para Zebra e Datamax',
        icon: <Printer size={24} />,
        component: LabelPrinterTool,
    },
    {
        id: 'rtsp',
        label: 'Testador RTSP',
        description: 'Testar câmeras e controlar PTZ',
        icon: <Camera size={24} />,
        component: RtspCameraTool,
    },
    {
        id: 'textdiff',
        label: 'Text Diff',
        description: 'Compare textos e veja as diferenças',
        icon: <Columns2 size={24} />,
        component: TextDiffTool,
    },
];

export const DevToolsPanel: React.FC = () => {
    const [activeTool, setActiveTool] = useState<string | null>(null);

    const handleToolClick = (toolId: string) => {
        setActiveTool(toolId);
    };

    const handleBack = () => {
        setActiveTool(null);
    };

    if (activeTool) {
        const tool = tools.find((t) => t.id === activeTool);
        if (!tool) return null;

        const ToolComponent = tool.component;

        return (
            <div className="devtools-painel">
                <div className="devtools-painel__barra-ferramenta">
                    <button onClick={handleBack} className="devtools-painel__botao-voltar">
                        <ArrowLeft size={16} />
                        Voltar
                    </button>
                    <h2 className="devtools-painel__titulo">{tool.label}</h2>
                </div>
                <div className="devtools-painel__conteudo-ferramenta">
                    <ToolComponent onBack={handleBack} />
                </div>
            </div>
        );
    }

    return (
        <div className="devtools-painel">
            <div className="devtools-painel__cabecalho">
                <h2 className="devtools-painel__titulo">Dev Tools</h2>
            </div>
            <div className="devtools-painel__conteudo">
                <div className="devtools-grid devtools-painel__grade">
                    {tools.map((tool) => (
                        <button
                            key={tool.id}
                            className="devtools-card devtools-painel__card"
                            onClick={() => handleToolClick(tool.id)}
                        >
                            <div className="devtools-painel__card-icone">{tool.icon}</div>
                            <div className="devtools-painel__card-titulo">{tool.label}</div>
                            <div className="devtools-painel__card-descricao">{tool.description}</div>
                        </button>
                    ))}
                </div>
            </div>
        </div>
    );
};
