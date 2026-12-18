import { useEffect, useMemo } from 'react';
import { Database, Download } from 'lucide-react';
import { EditorCodigo } from '../../../componentes/EditorCodigo';
import { EstadoVazio } from '../../../componentes/EstadoVazio';
import { dataUrlParaBytes } from '../../../compartilhado/base64';
import { respostaComoTexto } from './baixarResposta';
import type { SavedResponse } from '../http.tipos';
import './VisualizadorResposta.css';

interface PropsVisualizador {
    resposta: SavedResponse;
    aoBaixar: () => void;
}

// #region Visualizador
// Mostra o corpo conforme o tipo: imagem, PDF, HTML isolado, binário ou texto/JSON.
export const VisualizadorResposta = ({ resposta, aoBaixar }: PropsVisualizador) => {
    // Data URL vira Blob URL (data URL falha no WebView2 para PDF).
    const blobUrl = useMemo(() => {
        const { data, type } = resposta;
        if ((type !== 'pdf' && type !== 'image') || typeof data !== 'string' || !data.startsWith('data:')) return null;
        try {
            const { mime, bytes } = dataUrlParaBytes(data);
            return URL.createObjectURL(new Blob([bytes], { type: mime }));
        } catch {
            return null;
        }
    }, [resposta]);

    // Libera o Blob URL anterior.
    useEffect(() => () => void (blobUrl && URL.revokeObjectURL(blobUrl)), [blobUrl]);

    if (resposta.type === 'image') {
        return (
            <div className="visualizador visualizador--centro">
                <img className="visualizador__imagem" src={blobUrl ?? String(resposta.data)} alt="Response" />
            </div>
        );
    }
    if (resposta.type === 'pdf') {
        return blobUrl ? (
            <iframe className="visualizador__quadro" src={blobUrl} title="PDF Preview" />
        ) : (
            <EstadoVazio icone={<Database size={22} />} texto="Falha ao renderizar PDF" />
        );
    }
    if (resposta.type === 'html') {
        // sandbox vazio: o HTML da resposta não roda scripts nem acessa o app.
        return (
            <iframe
                className="visualizador__quadro visualizador__quadro--html"
                sandbox=""
                srcDoc={String(resposta.data)}
                title="HTML Preview"
            />
        );
    }
    if (resposta.type === 'binary') {
        return (
            <div className="visualizador visualizador--centro visualizador--coluna">
                <EstadoVazio
                    icone={<Database size={22} />}
                    texto={`Conteúdo binário (${resposta.contentType?.split(';')[0] || 'desconhecido'})`}
                />
                <button className="btn btn-primary visualizador__baixar" onClick={aoBaixar}>
                    <Download size={14} /> Baixar Arquivo
                </button>
            </div>
        );
    }
    return (
        <EditorCodigo
            linguagem="json"
            somenteLeitura
            valor={respostaComoTexto(resposta) || '(Nenhum conteúdo renderizável)'}
        />
    );
};
// #endregion
