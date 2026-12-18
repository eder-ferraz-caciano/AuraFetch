import { Component, type ReactNode } from 'react';
import './ErrorBoundary.css';

interface EstadoErro {
    erro: Error | null;
}

// #region Proteção contra erro de renderização
// Mostra uma tela de erro com botão de recarregar em vez de deixar o app em branco.
export class ErrorBoundary extends Component<{ children: ReactNode }, EstadoErro> {
    state: EstadoErro = { erro: null };

    // Guarda o erro lançado por um filho.
    static getDerivedStateFromError(erro: Error): EstadoErro {
        return { erro };
    }

    render() {
        if (!this.state.erro) return this.props.children;
        return (
            <div className="erro-app">
                <h2>Algo deu errado (Erro Renderização).</h2>
                <p className="erro-app__mensagem">{this.state.erro.message}</p>
                <button className="btn btn-primary" onClick={() => window.location.reload()}>
                    Recarregar App
                </button>
            </div>
        );
    }
}
// #endregion
