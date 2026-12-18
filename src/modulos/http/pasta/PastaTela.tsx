import { useState } from 'react';
import { Code, Folder, Layers, ListChecks, Network, Play, Shield, Terminal } from 'lucide-react';
import { Abas } from '../../../componentes/Abas';
import { Console } from '../../../componentes/Console';
import { EditorCodigo } from '../../../componentes/EditorCodigo';
import { TabelaChaveValor } from '../../../componentes/TabelaChaveValor';
import { useHttp } from '../http.estado';
import { useColecao } from '../colecao/useColecao';
import { useScripts } from '../script/useScripts';
import { AuthEditor } from '../auth/AuthEditor';
import { RunnerModal } from '../runner/RunnerModal';
import type { CollectionNode, FolderConfig } from '../http.tipos';
import './PastaTela.css';

// #region Exemplo de script
// Script de login inserido pelo botão "Exemplo" (contrato aurafetch.setEnv / log).
const SCRIPT_EXEMPLO = `// Exemplo prático de Login Auth:

const res = await fetch("{{base_url}}/auth/login", {
  method: "POST",
  headers: { "Content-Type": "application/json" },
  body: JSON.stringify({ email: "admin", pass: "123" })
});

const data = await res.json();

// Debug: veja no console abaixo o que o servidor mandou
aurafetch.log(data);

// Guarda no Ambiente ou Global
aurafetch.setEnv("token_acesso", data.token);
aurafetch.log("Token renovado com sucesso!");`;
// #endregion

type AbaPasta = 'auth' | 'headers' | 'vars' | 'script';

// #region Tela da pasta
// Configuração herdada pela pasta (auth, headers, variáveis, script) e o runner.
export const PastaTela = ({ pasta }: { pasta: CollectionNode }) => {
    const { logs, setLogs } = useHttp();
    const { alterarPasta } = useColecao();
    const { rodarScriptDaPasta } = useScripts();
    const [aba, setAba] = useState<AbaPasta>('auth');
    const [rodandoScript, setRodandoScript] = useState(false);
    const [runnerAberto, setRunnerAberto] = useState(false);

    const config: FolderConfig = pasta.folderConfig ?? { auth: { type: 'none' }, variables: [] };
    const mudar = (mudancas: Partial<FolderConfig>) => alterarPasta(pasta.id, mudancas);
    const temAuth = config.auth.type !== 'none' && config.auth.type !== 'inherit';

    // Roda o script da pasta mostrando o estado no botão.
    const executarScript = async () => {
        setRodandoScript(true);
        await rodarScriptDaPasta(pasta.id);
        setRodandoScript(false);
    };

    return (
        <div className="pasta-tela fade-in">
            <div className="pasta-tela__cabecalho">
                <div className="pasta-tela__linha">
                    <h1 className="pasta-tela__titulo">
                        <Folder size={22} className="text-accent" /> {pasta.name}
                    </h1>
                    <div className="pasta-tela__resumo">
                        <span className={`pasta-tela__selo ${temAuth ? 'pasta-tela__selo--ok' : ''}`}>
                            Auth: <b>{config.auth.type}</b>
                        </span>
                        <span
                            className={`pasta-tela__selo ${config.headers?.length ? 'pasta-tela__selo--destaque' : ''}`}
                        >
                            Headers: <b>{config.headers?.length ?? 0}</b>
                        </span>
                        <span
                            className={`pasta-tela__selo ${config.variables?.length ? 'pasta-tela__selo--destaque' : ''}`}
                        >
                            Vars: <b>{config.variables?.length ?? 0}</b>
                        </span>
                        <button
                            className="btn btn-primary pasta-tela__runner"
                            onClick={() => setRunnerAberto(true)}
                            title="Executar todas as requisições da pasta"
                        >
                            <ListChecks size={14} /> Runner
                        </button>
                    </div>
                </div>
                <Abas
                    estilo="config"
                    ativa={aba}
                    aoEscolher={setAba}
                    abas={[
                        {
                            chave: 'auth',
                            rotulo: (
                                <>
                                    <Shield size={13} /> Autenticação
                                </>
                            ),
                            contador: temAuth ? 1 : undefined,
                        },
                        {
                            chave: 'headers',
                            rotulo: (
                                <>
                                    <Network size={13} /> Headers
                                </>
                            ),
                            contador: config.headers?.length,
                        },
                        {
                            chave: 'vars',
                            rotulo: (
                                <>
                                    <Layers size={13} /> Variáveis
                                </>
                            ),
                            contador: config.variables?.length,
                        },
                        {
                            chave: 'script',
                            rotulo: (
                                <>
                                    <Terminal size={13} /> Script
                                </>
                            ),
                            contador: config.setupScript?.trim() ? 1 : undefined,
                        },
                    ]}
                />
            </div>

            <div className="pasta-tela__conteudo">
                {aba === 'auth' && <AuthEditor auth={config.auth} aoMudar={(auth) => mudar({ auth })} />}

                {aba === 'headers' && (
                    <>
                        <TabelaChaveValor
                            mostrarAtivo
                            linhas={config.headers ?? []}
                            aoMudar={(headers) => mudar({ headers })}
                        />
                        <p className="pasta-tela__nota">
                            Headers herdados por todas as requisições filhas desta pasta.
                        </p>
                    </>
                )}

                {aba === 'vars' && (
                    <>
                        <TabelaChaveValor
                            linhas={config.variables ?? []}
                            aoMudar={(variables) => mudar({ variables })}
                            limparChave={(c) => c.replace(/[{}]/g, '')}
                        />
                        <p className="pasta-tela__nota">
                            Variáveis da pasta sobrescrevem o Ambiente Ativo e as Globais.
                        </p>
                    </>
                )}

                {aba === 'script' && (
                    <div className="pasta-tela__script">
                        <div className="pasta-tela__script-barra">
                            <span className="pasta-tela__api">
                                API: <code>fetch()</code>{' '}
                                <code className="pasta-tela__api--env">aurafetch.setEnv(k,v)</code>{' '}
                                <code className="pasta-tela__api--var">aurafetch.setVar(k,v)</code>{' '}
                                <code>aurafetch.log(v)</code>
                            </span>
                            <div className="pasta-tela__script-acoes">
                                <button
                                    className="btn btn-secondary pasta-tela__botao-pequeno"
                                    onClick={() => mudar({ setupScript: SCRIPT_EXEMPLO })}
                                >
                                    <Code size={12} /> Exemplo
                                </button>
                                <button
                                    className="btn btn-primary pasta-tela__botao-pequeno"
                                    onClick={() => void executarScript()}
                                    disabled={rodandoScript}
                                >
                                    <Play size={12} fill="currentColor" />{' '}
                                    {rodandoScript ? 'Executando...' : 'Executar'}
                                </button>
                            </div>
                        </div>
                        <div className="pasta-tela__editor">
                            <EditorCodigo
                                linguagem="javascript"
                                preencher={false}
                                alturaMinima="180px"
                                valor={config.setupScript ?? ''}
                                aoMudar={(setupScript) => mudar({ setupScript })}
                            />
                        </div>
                        <div className="pasta-tela__console">
                            <Console compacto titulo="Console" linhas={logs} aoLimpar={() => setLogs([])} />
                        </div>
                    </div>
                )}
            </div>

            {runnerAberto && <RunnerModal raiz={pasta} aoFechar={() => setRunnerAberto(false)} />}
        </div>
    );
};
// #endregion
