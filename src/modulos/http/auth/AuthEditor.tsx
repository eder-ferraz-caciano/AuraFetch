import type { AuthConfig, AuthType, OAuth2Config } from '../http.tipos';
import './AuthEditor.css';

// #region Opções
// Esquemas oferecidos; "herdar" só aparece em requisições.
const ESQUEMAS: { valor: AuthType; rotulo: string; soRequisicao?: boolean }[] = [
    { valor: 'inherit', rotulo: 'Herdar da Pasta', soRequisicao: true },
    { valor: 'none', rotulo: 'Nenhum' },
    { valor: 'bearer', rotulo: 'Bearer Token' },
    { valor: 'oauth2', rotulo: 'OAuth 2.0' },
    { valor: 'basic', rotulo: 'Basic Auth' },
    { valor: 'apikey', rotulo: 'API Key' },
];

// OAuth2 vazio, usado quando o esquema é escolhido pela primeira vez.
const OAUTH2_VAZIO: OAuth2Config = {
    clientId: '',
    clientSecret: '',
    accessTokenUrl: '',
    authUrl: '',
    scope: '',
    accessToken: '',
};
// #endregion

interface PropsAuthEditor {
    auth: AuthConfig;
    aoMudar: (auth: AuthConfig) => void;
    daRequisicao?: boolean;
}

// #region Editor
// Seletor de esquema e campos de autenticação (requisição ou pasta).
export const AuthEditor = ({ auth, aoMudar, daRequisicao = false }: PropsAuthEditor) => {
    // Altera um campo mantendo os demais.
    const mudar = (mudancas: Partial<AuthConfig>) => aoMudar({ ...auth, ...mudancas });
    // Altera um campo do OAuth2.
    const mudarOAuth = (mudancas: Partial<OAuth2Config>) =>
        mudar({ oauth2Config: { ...OAUTH2_VAZIO, ...auth.oauth2Config, ...mudancas } });
    const oauth = auth.oauth2Config ?? OAUTH2_VAZIO;

    return (
        <div className="auth-editor">
            <label className="auth-editor__rotulo-secao">
                Esquema de Auth
                <select
                    className="select-input auth-editor__esquema"
                    value={auth.type}
                    onChange={(e) => mudar({ type: e.target.value as AuthType })}
                >
                    {ESQUEMAS.filter((e) => daRequisicao || !e.soRequisicao).map((e) => (
                        <option key={e.valor} value={e.valor}>
                            {e.rotulo}
                        </option>
                    ))}
                </select>
            </label>

            {auth.type === 'inherit' && (
                <p className="auth-editor__aviso">
                    Herda a autenticação da pasta pai. Configure a auth na pasta para que seja aplicada aqui.
                </p>
            )}

            {auth.type === 'bearer' && (
                <label className="auth-editor__campo">
                    Bearer Token (aceita {'{{var}}'})
                    <input
                        className="text-input auth-editor__mono"
                        placeholder="Ex: {{meu_token_jwt}} ou valor fixo"
                        value={auth.token ?? ''}
                        onChange={(e) => mudar({ token: e.target.value })}
                    />
                    <small className="auth-editor__dica">
                        Dica: se o script da pasta salvou o token, use <b>{'{{nome_da_variavel}}'}</b> aqui.
                    </small>
                </label>
            )}

            {auth.type === 'basic' && (
                <div className="auth-editor__grade auth-editor__grade--duas">
                    <label className="auth-editor__campo">
                        Usuário
                        <input
                            className="text-input"
                            placeholder="admin"
                            value={auth.username ?? ''}
                            onChange={(e) => mudar({ username: e.target.value })}
                        />
                    </label>
                    <label className="auth-editor__campo">
                        Senha
                        <input
                            className="text-input"
                            type="password"
                            placeholder="••••••"
                            value={auth.password ?? ''}
                            onChange={(e) => mudar({ password: e.target.value })}
                        />
                    </label>
                </div>
            )}

            {auth.type === 'apikey' && (
                <div className="auth-editor__grade auth-editor__grade--tres">
                    <label className="auth-editor__campo">
                        Nome (header/query)
                        <input
                            className="text-input"
                            placeholder="x-api-key"
                            value={auth.apiKeyKey ?? ''}
                            onChange={(e) => mudar({ apiKeyKey: e.target.value })}
                        />
                    </label>
                    <label className="auth-editor__campo">
                        Valor
                        <input
                            className="text-input"
                            placeholder="A8F90x..."
                            value={auth.apiKeyValue ?? ''}
                            onChange={(e) => mudar({ apiKeyValue: e.target.value })}
                        />
                    </label>
                    <label className="auth-editor__campo">
                        Enviar em
                        <select
                            className="select-input"
                            value={auth.apiKeyIn ?? 'header'}
                            onChange={(e) => mudar({ apiKeyIn: e.target.value as 'header' | 'query' })}
                        >
                            <option value="header">Headers</option>
                            <option value="query">Query Params</option>
                        </select>
                    </label>
                </div>
            )}

            {auth.type === 'oauth2' && (
                <div className="auth-editor__grade auth-editor__grade--duas">
                    <label className="auth-editor__campo auth-editor__campo--inteiro">
                        Access Token (opcional se já tiver)
                        <input
                            className="text-input auth-editor__mono"
                            placeholder="eyJhbG..."
                            value={oauth.accessToken}
                            onChange={(e) => mudarOAuth({ accessToken: e.target.value })}
                        />
                    </label>
                    <label className="auth-editor__campo">
                        Client ID
                        <input
                            className="text-input"
                            value={oauth.clientId}
                            onChange={(e) => mudarOAuth({ clientId: e.target.value })}
                        />
                    </label>
                    <label className="auth-editor__campo">
                        Client Secret
                        <input
                            className="text-input"
                            type="password"
                            value={oauth.clientSecret}
                            onChange={(e) => mudarOAuth({ clientSecret: e.target.value })}
                        />
                    </label>
                    <label className="auth-editor__campo auth-editor__campo--inteiro">
                        Access Token URL
                        <input
                            className="text-input"
                            placeholder="https://auth.example.com/token"
                            value={oauth.accessTokenUrl}
                            onChange={(e) => mudarOAuth({ accessTokenUrl: e.target.value })}
                        />
                    </label>
                </div>
            )}
        </div>
    );
};
// #endregion
