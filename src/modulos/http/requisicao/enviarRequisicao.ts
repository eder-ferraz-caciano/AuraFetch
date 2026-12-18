import { safeFetch, lerArquivoEscolhido } from '../../../compartilhado/rede';
import { bytesParaBase64 } from '../../../compartilhado/base64';
import type { CorpoMontado, RequisicaoMontada } from './montarRequisicao';
import type { SavedResponse, TipoResposta, ValorJson } from '../http.tipos';

// #region Corpo
// Converte o corpo descrito em algo que o fetch aceita.
export const prepararCorpo = async (corpo: CorpoMontado): Promise<BodyInit | undefined> => {
    switch (corpo.tipo) {
        case 'nenhum':
            return undefined;
        case 'texto':
            return corpo.conteudo;
        case 'binario':
            return lerArquivoEscolhido(corpo.arquivo, corpo.webFile, 'Clique em "Alterar Arquivo" para re-selecionar.');
        case 'form-data': {
            const form = new FormData();
            for (const campo of corpo.campos) {
                if (campo.tipo === 'texto') {
                    form.append(campo.chave, campo.valor);
                } else {
                    const bytes = await lerArquivoEscolhido(
                        campo.arquivo,
                        campo.webFile,
                        'Clique em "Trocar" para re-selecionar.',
                    );
                    form.append(
                        campo.chave,
                        new Blob([bytes], { type: 'application/octet-stream' }),
                        campo.arquivo.name,
                    );
                }
            }
            return form;
        }
    }
};
// #endregion

// #region Leitura da resposta
// Tipos de conteúdo que são lidos como texto.
const EH_TEXTO = /^(text\/|application\/(json|xml|javascript|x-www-form-urlencoded)|[^;]*\+(json|xml))/i;

// Lê a resposta e classifica o conteúdo para o visualizador.
export const lerResposta = async (res: Response, inicio: number): Promise<SavedResponse> => {
    const contentType = res.headers.get('content-type') || '';
    const mime = contentType.split(';')[0].trim().toLowerCase();
    const headers: Record<string, string> = {};
    res.headers.forEach((valor, chave) => (headers[chave] = valor));

    let data: ValorJson;
    let type: TipoResposta;
    let size: number;

    const comoDataUrl = async (tipo: TipoResposta) => {
        const buffer = await res.arrayBuffer();
        size = buffer.byteLength;
        data = `data:${mime || 'application/octet-stream'};base64,${bytesParaBase64(buffer)}`;
        type = tipo;
    };

    if (mime.startsWith('image/')) await comoDataUrl('image');
    else if (mime === 'application/pdf') await comoDataUrl('pdf');
    else if (mime && !EH_TEXTO.test(mime)) await comoDataUrl('binary');
    else {
        const texto = await res.text();
        size = new TextEncoder().encode(texto).length;
        if (mime === 'text/html') {
            data = texto;
            type = 'html';
        } else {
            try {
                data = JSON.parse(texto) as ValorJson;
                type = 'json';
            } catch {
                data = texto || '(Sem corpo / Resposta vazia)';
                type = 'text';
            }
        }
    }

    return {
        status: res.status,
        statusText: res.statusText,
        data: data!,
        type: type!,
        size: size!,
        contentType,
        headers,
        time: Math.round(performance.now() - inicio),
    };
};
// #endregion

// #region Envio
// Envia a requisição montada, com cancelamento e tempo limite.
export const enviarRequisicao = async (
    montada: RequisicaoMontada,
    sinal: AbortSignal,
    timeoutMs: number,
): Promise<SavedResponse> => {
    const corpo = await prepararCorpo(montada.corpo);
    if (!/^[a-z][a-z0-9+.-]*:\/\//i.test(montada.url)) {
        throw new Error(`A URL resolvida aparentemente é inválida: ${montada.url}`);
    }

    const controle = new AbortController();
    const repassar = () => controle.abort(sinal.reason);
    sinal.addEventListener('abort', repassar);
    const relogio = setTimeout(() => controle.abort(new DOMException('Timeout excedido', 'TimeoutError')), timeoutMs);

    const inicio = performance.now();
    try {
        const res = await safeFetch(montada.url, {
            method: montada.metodo,
            headers: montada.headers,
            body: corpo,
            signal: controle.signal,
        });
        return await lerResposta(res, inicio);
    } catch (erro) {
        if (controle.signal.aborted) {
            const motivo = controle.signal.reason;
            const porTempo = motivo instanceof DOMException && motivo.name === 'TimeoutError';
            throw new DOMException(
                porTempo ? 'Timeout excedido (Cancelado)' : 'Requisição abortada pelo usuário',
                'AbortError',
            );
        }
        throw erro;
    } finally {
        clearTimeout(relogio);
        sinal.removeEventListener('abort', repassar);
    }
};
// #endregion
