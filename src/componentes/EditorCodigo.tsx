import CodeMirror from '@uiw/react-codemirror';
import { javascript } from '@codemirror/lang-javascript';
import { json } from '@codemirror/lang-json';
import { graphql } from 'cm6-graphql';
import { oneDark } from '@codemirror/theme-one-dark';
import './EditorCodigo.css';

// #region Editor de código
// Extensões de linguagem prontas, criadas uma vez só.
const LINGUAGENS = {
    json: [json()],
    javascript: [javascript()],
    graphql: [graphql()],
};

interface PropsEditor {
    valor: string;
    aoMudar?: (valor: string) => void;
    linguagem: keyof typeof LINGUAGENS;
    somenteLeitura?: boolean;
    alturaMinima?: string;
    preencher?: boolean;
}

// CodeMirror com tema escuro e as opções usadas em todo o app.
export const EditorCodigo = ({
    valor,
    aoMudar,
    linguagem,
    somenteLeitura = false,
    alturaMinima,
    preencher = true,
}: PropsEditor) => (
    <CodeMirror
        className={`editor-codigo ${preencher ? 'editor-codigo--preencher' : ''}`}
        value={valor}
        height={preencher ? '100%' : 'auto'}
        minHeight={alturaMinima}
        theme={oneDark}
        extensions={LINGUAGENS[linguagem]}
        readOnly={somenteLeitura}
        onChange={aoMudar}
        basicSetup={{ lineNumbers: true, tabSize: 2, autocompletion: !somenteLeitura, foldGutter: true }}
    />
);
// #endregion
