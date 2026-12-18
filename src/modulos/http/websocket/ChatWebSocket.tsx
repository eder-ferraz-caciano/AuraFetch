import { useEffect, useRef, useState } from 'react';
import { Globe, Send, Trash2 } from 'lucide-react';
import { EstadoVazio } from '../../../componentes/EstadoVazio';
import type { WsMessage } from '../http.tipos';
import './ChatWebSocket.css';

interface PropsChat {
    mensagens: WsMessage[];
    conectado: boolean;
    aoEnviar: (texto: string) => Promise<boolean>;
    aoLimpar: () => void;
}

// #region Chat
// Histórico de mensagens enviadas/recebidas e campo de envio.
export const ChatWebSocket = ({ mensagens, conectado, aoEnviar, aoLimpar }: PropsChat) => {
    const [texto, setTexto] = useState('');
    const fim = useRef<HTMLDivElement>(null);

    // Rola até a última mensagem.
    useEffect(() => {
        fim.current?.scrollIntoView?.({ behavior: 'smooth' });
    }, [mensagens]);

    // Envia e limpa o campo se deu certo.
    const enviar = async () => {
        if (await aoEnviar(texto)) setTexto('');
    };

    return (
        <div className="chat-ws">
            <div className="chat-messages chat-ws__mensagens">
                {mensagens.length === 0 && (
                    <EstadoVazio icone={<Globe size={22} />} texto="Conecte ao WebSocket para enviar mensagens" />
                )}
                {mensagens.map((m) => (
                    <div key={m.id} className={`chat-ws__mensagem chat-ws__mensagem--${m.type}`}>
                        {m.type === 'sent' && <span className="chat-ws__selo">SENT</span>}
                        {m.type === 'received' && <span className="chat-ws__selo chat-ws__selo--recebida">RECV</span>}
                        <pre className="chat-ws__texto">{m.text}</pre>
                    </div>
                ))}
                <div ref={fim} />
            </div>
            <div className="chat-ws__envio">
                <textarea
                    value={texto}
                    onChange={(e) => setTexto(e.target.value)}
                    onKeyDown={(e) => {
                        if (e.key === 'Enter' && !e.shiftKey) {
                            e.preventDefault();
                            void enviar();
                        }
                    }}
                    placeholder="Escreva a mensagem (Enter para enviar)..."
                    className="text-input chat-ws__campo"
                />
                <button
                    className="btn btn-primary"
                    onClick={() => void enviar()}
                    disabled={!conectado || !texto.trim()}
                    title="Enviar mensagem"
                >
                    <Send size={16} />
                </button>
                <button className="btn btn-secondary" onClick={aoLimpar} title="Limpar mensagens">
                    <Trash2 size={16} />
                </button>
            </div>
        </div>
    );
};
// #endregion
