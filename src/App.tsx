import { useState } from 'react';
import { Sidebar, type ModoApp } from './modulos/layout/Sidebar';
import { HttpTela } from './modulos/http/HttpTela';
import { DevToolsPanel } from './modulos/devtools/DevToolsPanel';

// #region App
// Layout raiz: sidebar e área principal do modo ativo.
const App = () => {
    const [modo, setModo] = useState<ModoApp>('http');
    return (
        <div className="layout">
            <Sidebar modo={modo} aoMudarModo={setModo} />
            <main className="main-content">{modo === 'devtools' ? <DevToolsPanel /> : <HttpTela />}</main>
        </div>
    );
};
// #endregion

export default App;
