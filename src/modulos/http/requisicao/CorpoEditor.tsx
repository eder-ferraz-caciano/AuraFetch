import { useRef } from 'react';
import { FileText, Plus, Trash2, Upload } from 'lucide-react';
import { v4 as uuidv4 } from 'uuid';
import { EditorCodigo } from '../../../componentes/EditorCodigo';
import { EstadoVazio } from '../../../componentes/EstadoVazio';
import { useArquivos } from './useArquivos';
import type { FormDataField, RequestBodyType, RequestModel } from '../http.tipos';
import './CorpoEditor.css';

// #region Opções
// Tipos de corpo na ordem do seletor.
const TIPOS: RequestBodyType[] = ['none', 'json', 'graphql', 'form-data', 'urlencoded', 'binary'];

// Rótulo exibido para cada tipo (a regra da UI é type.toUpperCase()).
const rotuloDoTipo = (tipo: RequestBodyType) => (tipo === 'urlencoded' ? 'x-www-form-urlencoded' : tipo.toUpperCase());
// #endregion

interface PropsCorpo {
    req: RequestModel;
    aoMudar: (mudancas: Partial<RequestModel>) => void;
}

// #region Editor do corpo
// Corpo da requisição: JSON, GraphQL, form-data, urlencoded ou arquivo binário.
export const CorpoEditor = ({ req, aoMudar }: PropsCorpo) => {
    const { escolherNoDisco, aceitarDoNavegador, ehDesktop } = useArquivos();
    const inputBinario = useRef<HTMLInputElement>(null);

    // Altera um campo do form-data sem mutar o estado.
    const mudarCampo = (id: string, mudancas: Partial<FormDataField>) =>
        aoMudar({ formData: req.formData.map((f) => (f.id === id ? { ...f, ...mudancas } : f)) });
    const removerCampo = (id: string) => aoMudar({ formData: req.formData.filter((f) => f.id !== id) });
    const adicionarCampo = () =>
        aoMudar({ formData: [...req.formData, { id: uuidv4(), key: '', value: '', type: 'text', enabled: true }] });

    // Escolhe o arquivo do corpo binário.
    const escolherBinario = async () => {
        if (!ehDesktop) return inputBinario.current?.click();
        const arquivo = await escolherNoDisco('Selecionar arquivo para o corpo binário');
        if (arquivo) aoMudar({ binaryFile: arquivo, webBinaryFile: undefined });
    };

    // Escolhe o arquivo de um campo do form-data no desktop.
    const escolherArquivoDoCampo = async (id: string) => {
        const arquivo = await escolherNoDisco('Selecionar arquivo para upload');
        if (arquivo) mudarCampo(id, { fileInfo: arquivo });
    };

    // Uma linha de form-data / urlencoded.
    const linhaDoCampo = (f: FormDataField, comTipo: boolean) => (
        <div
            key={f.id}
            className={`headers-grid corpo-editor__linha ${comTipo ? 'corpo-editor__linha--com-tipo' : ''} ${f.enabled ? '' : 'corpo-editor__linha--desligada'}`}
        >
            <input
                type="checkbox"
                checked={f.enabled}
                onChange={(e) => mudarCampo(f.id, { enabled: e.target.checked })}
            />
            <input
                className="text-input"
                placeholder="Key"
                value={f.key}
                onChange={(e) => mudarCampo(f.id, { key: e.target.value })}
            />
            {f.type === 'text' || !comTipo ? (
                <input
                    className="text-input"
                    placeholder="Value"
                    value={f.value}
                    onChange={(e) => mudarCampo(f.id, { value: e.target.value })}
                />
            ) : (
                <div className="corpo-editor__arquivo">
                    {ehDesktop ? (
                        <button
                            className="btn btn-secondary corpo-editor__botao-pequeno"
                            onClick={() => void escolherArquivoDoCampo(f.id)}
                        >
                            {f.fileInfo ? 'Trocar' : 'Escolher'}
                        </button>
                    ) : (
                        <label className="btn btn-secondary corpo-editor__botao-pequeno">
                            {f.fileInfo ? 'Trocar' : 'Escolher'}
                            <input
                                type="file"
                                hidden
                                data-testid="formdata-file-input"
                                onChange={(e) => {
                                    const aceito = aceitarDoNavegador(e.target.files?.[0]);
                                    if (aceito) mudarCampo(f.id, { fileInfo: aceito.info, webFile: aceito.arquivo });
                                    e.target.value = '';
                                }}
                            />
                        </label>
                    )}
                    <span className="corpo-editor__nome-arquivo">{f.fileInfo?.name || 'Nenhum arquivo'}</span>
                </div>
            )}
            {comTipo && (
                <select
                    className="select-input corpo-editor__tipo-campo"
                    value={f.type}
                    onChange={(e) => mudarCampo(f.id, { type: e.target.value as 'text' | 'file' })}
                >
                    <option value="text">Text</option>
                    <option value="file">File</option>
                </select>
            )}
            <button className="btn-icon danger" title="Remover campo" onClick={() => removerCampo(f.id)}>
                <Trash2 size={14} />
            </button>
        </div>
    );

    // Tabela de campos (form-data com coluna de tipo; urlencoded só texto).
    const tabelaDeCampos = (comTipo: boolean) => (
        <div className="headers-container corpo-editor__campos">
            <div
                className={`headers-grid header-row-title corpo-editor__linha ${comTipo ? 'corpo-editor__linha--com-tipo' : ''}`}
            >
                <div />
                <div>Key</div>
                <div>{comTipo ? 'Value / File' : 'Value'}</div>
                {comTipo && <div>Type</div>}
                <div />
            </div>
            {req.formData.filter((f) => comTipo || f.type === 'text').map((f) => linhaDoCampo(f, comTipo))}
            <button className="btn btn-secondary corpo-editor__adicionar" onClick={adicionarCampo}>
                <Plus size={14} /> {comTipo ? 'Adicionar Campo' : 'Adicionar Par Chave/Valor'}
            </button>
        </div>
    );

    return (
        <div className="corpo-editor">
            <div className="body-type-selector corpo-editor__tipos" role="radiogroup" aria-label="Tipo de corpo">
                {TIPOS.map((tipo) => (
                    <label
                        key={tipo}
                        className={`corpo-editor__tipo ${req.bodyType === tipo ? 'corpo-editor__tipo--ativo' : ''}`}
                    >
                        <input
                            type="radio"
                            name="bodyType"
                            checked={req.bodyType === tipo}
                            onChange={() => aoMudar({ bodyType: tipo })}
                        />
                        {rotuloDoTipo(tipo)}
                    </label>
                ))}
            </div>

            <div className="corpo-editor__area">
                {req.bodyType === 'json' && (
                    <EditorCodigo linguagem="json" valor={req.body} aoMudar={(body) => aoMudar({ body })} />
                )}

                {req.bodyType === 'graphql' && (
                    <div className="corpo-editor__graphql">
                        <div className="corpo-editor__graphql-query">
                            <div className="corpo-editor__subtitulo">Query</div>
                            <EditorCodigo
                                linguagem="graphql"
                                valor={req.graphqlQuery ?? ''}
                                aoMudar={(graphqlQuery) => aoMudar({ graphqlQuery })}
                            />
                        </div>
                        <div className="corpo-editor__graphql-vars">
                            <div className="corpo-editor__subtitulo corpo-editor__subtitulo--vars">
                                Variables (JSON)
                            </div>
                            <EditorCodigo
                                linguagem="json"
                                valor={req.graphqlVariables ?? ''}
                                aoMudar={(graphqlVariables) => aoMudar({ graphqlVariables })}
                            />
                        </div>
                    </div>
                )}

                {req.bodyType === 'form-data' && tabelaDeCampos(true)}
                {req.bodyType === 'urlencoded' && tabelaDeCampos(false)}

                {req.bodyType === 'binary' && (
                    <div className="corpo-editor__binario">
                        <EstadoVazio
                            icone={<Upload size={22} />}
                            texto="Selecione um arquivo binário para enviar como corpo da requisição"
                        />
                        <button
                            className="btn btn-primary corpo-editor__botao-pequeno"
                            onClick={() => void escolherBinario()}
                        >
                            <Upload size={14} /> {req.binaryFile ? 'Alterar Arquivo' : 'Selecionar Arquivo'}
                        </button>
                        {req.binaryFile && (
                            <div className="corpo-editor__arquivo-escolhido">
                                <FileText size={18} className="text-info" />
                                <div>
                                    <div className="corpo-editor__arquivo-nome">{req.binaryFile.name}</div>
                                    <div className="corpo-editor__arquivo-caminho">{req.binaryFile.path}</div>
                                </div>
                                <button
                                    className="btn-icon danger"
                                    title="Remover arquivo"
                                    onClick={() => aoMudar({ binaryFile: null, webBinaryFile: undefined })}
                                >
                                    <Trash2 size={16} />
                                </button>
                            </div>
                        )}
                        {!ehDesktop && (
                            <input
                                type="file"
                                ref={inputBinario}
                                hidden
                                data-testid="binary-file-input"
                                onChange={(e) => {
                                    const aceito = aceitarDoNavegador(e.target.files?.[0]);
                                    if (aceito) aoMudar({ binaryFile: aceito.info, webBinaryFile: aceito.arquivo });
                                    e.target.value = '';
                                }}
                            />
                        )}
                    </div>
                )}

                {req.bodyType === 'none' && (
                    <EstadoVazio icone={<FileText size={18} />} texto="Sem corpo nesta requisição" />
                )}
            </div>
        </div>
    );
};
// #endregion
