import { useCallback, useEffect, useRef, useState } from 'react';
import { isTauri } from '@tauri-apps/api/core';
import TauriWebSocket from '@tauri-apps/plugin-websocket';
import { v4 as uuidv4 } from 'uuid';
import { useHttp } from '../http.estado';
import { useAmbientes } from '../ambiente/useAmbientes';
import { alterarNo } from '../colecao/arvore';
import { mensagemDeErro } from '../../../compartilhado/erro';
import type { RequestModel, WsMessage } from '../http.tipos';

// #region Conexão unificada
// Interface mínima comum ao WebSocket do Tauri e ao do navegador.
interface Conexao {
    enviar: (texto: string) => Promise<void>;
    fechar: () => Promise<void>;
}

// Abre a conexão: plugin do Tauri no desktop, WebSocket nativo no navegador.
const abrirConexao = async (
    url: string,
    aoReceber: (texto: string) => void,
    aoFechar: () => void,
): Promise<Conexao> => {
    if (isTauri()) {
        const ws = await TauriWebSocket.connect(url);
        const parar = ws.addListener((msg) => {
            if (msg.type === 'Text') aoReceber(msg.data);
            else if (msg.type === 'Binary') aoReceber('[Binary Message]');
            else if (msg.type === 'Close') aoFechar();
        });
        return {
            enviar: async (texto) => void (await ws.send(texto)),
            fechar: async () => {
                parar();
                await ws.disconnect();
            },
        };
    }
    const ws = new WebSocket(url);
    await new Promise<void>((ok, falha) => {
        ws.onopen = () => ok();
        ws.onerror = () => falha(new Error('Não foi possível abrir a conexão.'));
    });
    ws.onmessage = (evento) => aoReceber(typeof evento.data === 'string' ? evento.data : '[Binary Message]');
    ws.onclose = () => aoFechar();
    return {
        enviar: async (texto) => ws.send(texto),
        fechar: async () => {
            ws.onclose = null;
            ws.close();
        },
    };
};
// #endregion

// Conexão WebSocket da requisição ativa; uma por vez.
export const useConexaoWs = (req: RequestModel | null) => {
    const { setColecao, addLog, aoTrocarDeNo: aoTrocarDeNoRef } = useHttp();
    const { resolvedorPara } = useAmbientes();
    const conexao = useRef<Conexao | null>(null);
    const [conectado, setConectado] = useState(false);
    const [conectando, setConectando] = useState(false);

    // #region Mensagens
    // Acrescenta uma mensagem ao chat da requisição.
    const registrar = useCallback(
        (reqId: string, tipo: WsMessage['type'], texto: string, limpar = false) =>
            setColecao((atual) =>
                alterarNo(atual, reqId, (no) =>
                    no.request
                        ? {
                              ...no,
                              request: {
                                  ...no.request,
                                  wsMessages: [
                                      ...(limpar ? [] : (no.request.wsMessages ?? [])),
                                      { id: uuidv4(), type: tipo, text: texto, timestamp: Date.now() },
                                  ],
                              },
                          }
                        : no,
                ),
            ),
        [setColecao],
    );
    // #endregion

    // #region Ciclo da conexão
    // Fecha a conexão atual, se houver.
    const desconectar = useCallback(async () => {
        const atual = conexao.current;
        conexao.current = null;
        setConectado(false);
        if (!atual) return;
        try {
            await atual.fechar();
        } catch {
            // a conexão já estava fechada do outro lado
        }
        if (req) registrar(req.id, 'info', 'Desconectado');
        addLog('info', 'WebSocket Desconectado');
    }, [req, registrar, addLog]);

    // Conecta na URL da requisição (com {{variáveis}} resolvidas).
    const conectar = useCallback(async () => {
        if (!req) return;
        const url = resolvedorPara(req.id)(req.url);
        const reqId = req.id;
        setConectando(true);
        addLog('info', `Tentando conectar WebSocket em: ${url}`);
        try {
            conexao.current = await abrirConexao(
                url,
                (texto) => {
                    registrar(reqId, 'received', texto);
                    addLog('info', `WS recebido: ${texto.length > 100 ? `${texto.slice(0, 100)}...` : texto}`);
                },
                () => {
                    conexao.current = null;
                    setConectado(false);
                    registrar(reqId, 'info', 'Conexão encerrada pelo servidor');
                },
            );
            setConectado(true);
            registrar(reqId, 'info', `Conectado a ${url}`, true);
        } catch (erro) {
            registrar(reqId, 'error', `Falha ao conectar: ${mensagemDeErro(erro)}`);
            addLog('error', `Falha ao conectar WS: ${mensagemDeErro(erro)}`);
        } finally {
            setConectando(false);
        }
    }, [req, resolvedorPara, registrar, addLog]);

    // Envia uma mensagem de texto.
    const enviar = useCallback(
        async (texto: string): Promise<boolean> => {
            if (!req || !conexao.current || !texto.trim()) return false;
            try {
                await conexao.current.enviar(texto);
                registrar(req.id, 'sent', texto);
                return true;
            } catch (erro) {
                addLog('error', `Falha ao enviar mensagem WS: ${mensagemDeErro(erro)}`);
                return false;
            }
        },
        [req, registrar, addLog],
    );

    // Limpa o chat da requisição.
    const limpar = useCallback(() => {
        if (!req) return;
        setColecao((atual) =>
            alterarNo(atual, req.id, (no) => (no.request ? { ...no, request: { ...no.request, wsMessages: [] } } : no)),
        );
    }, [req, setColecao]);

    // Versões mais recentes de desconectar/limpar para o aviso de troca de nó.
    const aoSair = useRef(() => {});
    useEffect(() => {
        aoSair.current = () => {
            if (!conexao.current) return;
            void desconectar();
            limpar();
        };
    }, [desconectar, limpar]);

    // Ao trocar de nó: fecha a conexão e limpa o chat; ao desmontar: só fecha.
    useEffect(() => {
        aoTrocarDeNoRef.current = () => aoSair.current();
        return () => {
            aoTrocarDeNoRef.current = null;
            void conexao.current?.fechar().catch(() => undefined);
            conexao.current = null;
        };
    }, [aoTrocarDeNoRef]);
    // #endregion

    return { conectado, conectando, conectar, desconectar, enviar, limpar };
};
