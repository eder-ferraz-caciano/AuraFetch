import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import './styles/themes.css';
import './styles/global.css';
import './styles/animations.css';
import App from './App.tsx';
import { ErrorBoundary } from './componentes/ErrorBoundary';
import { ProvedorHttp } from './modulos/http/http.estado';

const raiz = document.getElementById('root');
if (!raiz) throw new Error('Elemento #root não encontrado');

createRoot(raiz).render(
    <StrictMode>
        <ErrorBoundary>
            <ProvedorHttp>
                <App />
            </ProvedorHttp>
        </ErrorBoundary>
    </StrictMode>,
);
