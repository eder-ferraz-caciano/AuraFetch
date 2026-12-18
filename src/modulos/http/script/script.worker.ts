/// <reference lib="webworker" />
import { rodarCodigo, type MensagemParaWorker, type RespostaDoScript, type MensagemDoWorker } from './script.api';

// #region Worker isolado dos scripts
// Roda fora da janela: sem acesso ao DOM, ao localStorage nem às APIs do Tauri.
const escopo = self as unknown as DedicatedWorkerGlobalScope;
const aguardando = new Map<number, { ok: (r: RespostaDoScript) => void; falha: (e: Error) => void }>();
let proximoId = 1;

// Envia uma mensagem para a tela.
const enviar = (mensagem: MensagemDoWorker) => escopo.postMessage(mensagem);

escopo.onmessage = async (evento: MessageEvent<MensagemParaWorker>) => {
    const msg = evento.data;

    if (msg.tipo === 'respostaFetch') {
        const pedido = aguardando.get(msg.id);
        aguardando.delete(msg.id);
        if (msg.resposta) pedido?.ok(msg.resposta);
        else pedido?.falha(new Error(msg.erro ?? 'Falha na rede'));
        return;
    }

    try {
        const testes = await rodarCodigo(msg.codigo, msg.variaveis, msg.resposta, {
            enviar,
            buscar: (url, opcoes) =>
                new Promise((ok, falha) => {
                    const id = proximoId++;
                    aguardando.set(id, { ok, falha });
                    enviar({ tipo: 'fetch', id, url, opcoes });
                }),
        });
        enviar({ tipo: 'fim', testes });
    } catch (erro) {
        enviar({ tipo: 'fim', testes: [], erro: erro instanceof Error ? erro.message : String(erro) });
    }
};
// #endregion
