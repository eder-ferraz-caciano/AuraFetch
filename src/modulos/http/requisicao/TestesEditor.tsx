import { Code } from 'lucide-react';
import { EditorCodigo } from '../../../componentes/EditorCodigo';
import './TestesEditor.css';

// #region Exemplo
// Exemplo inserido pelo botão "Exemplo".
const EXEMPLO = `// Roda depois da resposta. Resultados na aba "Testes" da resposta.
aurafetch.test("status 200", () => {
  aurafetch.expect(aurafetch.response.status).toBe(200);
});

aurafetch.test("corpo tem id", async () => {
  const corpo = await aurafetch.response.json();
  aurafetch.expect(corpo).toHaveProperty("id");
  aurafetch.setEnv("ultimo_id", corpo.id);
});
`;
// #endregion

interface PropsTestes {
    codigo: string;
    aoMudar: (codigo: string) => void;
}

// #region Editor de testes
// Script pós-resposta com aurafetch.test / expect (aceita também pm.test / pm.expect).
export const TestesEditor = ({ codigo, aoMudar }: PropsTestes) => (
    <div className="testes-editor">
        <div className="testes-editor__cabecalho">
            <span className="testes-editor__api">
                API: <code>aurafetch.test(nome, fn)</code> <code>aurafetch.expect(v)</code>{' '}
                <code>aurafetch.response</code> <code>setEnv / setVar</code>
            </span>
            <button
                className="btn btn-secondary testes-editor__exemplo"
                onClick={() => aoMudar(codigo ? `${codigo}\n\n${EXEMPLO}` : EXEMPLO)}
            >
                <Code size={12} /> Exemplo
            </button>
        </div>
        <div className="testes-editor__codigo">
            <EditorCodigo linguagem="javascript" valor={codigo} aoMudar={aoMudar} />
        </div>
    </div>
);
// #endregion
