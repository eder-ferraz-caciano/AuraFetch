import type { RequisicaoMontada } from './montarRequisicao';

// #region Linguagens
export type LinguagemSnippet = 'curl' | 'fetch' | 'axios' | 'python';

// Opções do seletor do gerador de snippet.
export const LINGUAGENS_SNIPPET: { valor: LinguagemSnippet; rotulo: string }[] = [
    { valor: 'curl', rotulo: 'cURL' },
    { valor: 'fetch', rotulo: 'Fetch API' },
    { valor: 'axios', rotulo: 'Axios (JS)' },
    { valor: 'python', rotulo: 'Python (requests)' },
];
// #endregion

// #region Auxiliares
// Coloca o texto entre aspas simples seguras para o shell.
const aspasShell = (texto: string) => `'${texto.replace(/'/g, `'\\''`)}'`;

// Texto do corpo para os snippets em JS/Python (JSON é mantido como objeto).
const corpoComoCodigo = (conteudo: string, contentType: string): string => {
    if (contentType.includes('json')) {
        try {
            return JSON.stringify(JSON.parse(conteudo), null, 2);
        } catch {
            return JSON.stringify(conteudo);
        }
    }
    return JSON.stringify(conteudo);
};

// Recua todas as linhas (menos a primeira) para caber dentro de um objeto.
const recuar = (texto: string, espacos: number) => texto.replace(/\n/g, `\n${' '.repeat(espacos)}`);
// #endregion

// #region Geração
// Gera o snippet de código da requisição já resolvida.
export const gerarSnippet = (req: RequisicaoMontada, linguagem: LinguagemSnippet): string => {
    const { metodo, url, headers, corpo } = req;
    const textoCorpo = corpo.tipo === 'texto' ? corpo : null;
    const headersJson = recuar(JSON.stringify(headers, null, 2), 2);

    if (linguagem === 'curl') {
        const linhas = [`curl --location ${aspasShell(url)}`, `--request ${metodo}`];
        Object.entries(headers).forEach(([k, v]) => linhas.push(`--header ${aspasShell(`${k}: ${v}`)}`));
        if (textoCorpo) linhas.push(`--data ${aspasShell(textoCorpo.conteudo)}`);
        if (corpo.tipo === 'binario')
            linhas.push(`--data-binary ${aspasShell(`@${corpo.arquivo.path.replace(/^web::/, '')}`)}`);
        if (corpo.tipo === 'form-data') {
            corpo.campos.forEach((c) =>
                linhas.push(
                    `--form ${aspasShell(c.tipo === 'texto' ? `${c.chave}=${c.valor}` : `${c.chave}=@${c.arquivo.path.replace(/^web::/, '')}`)}`,
                ),
            );
        }
        return linhas.join(' \\\n');
    }

    if (linguagem === 'fetch') {
        const corpoJs = textoCorpo
            ? `,\n  body: ${textoCorpo.contentType.includes('json') ? `JSON.stringify(${recuar(corpoComoCodigo(textoCorpo.conteudo, textoCorpo.contentType), 2)})` : JSON.stringify(textoCorpo.conteudo)}`
            : '';
        return `fetch(${JSON.stringify(url)}, {\n  method: "${metodo}",\n  headers: ${headersJson}${corpoJs}\n});`;
    }

    if (linguagem === 'axios') {
        const corpoJs = textoCorpo
            ? `,\n  data: ${recuar(corpoComoCodigo(textoCorpo.conteudo, textoCorpo.contentType), 2)}`
            : '';
        return `axios({\n  method: "${metodo.toLowerCase()}",\n  url: ${JSON.stringify(url)},\n  headers: ${headersJson}${corpoJs}\n});`;
    }

    const corpoPy = textoCorpo ? `,\n    data=${JSON.stringify(textoCorpo.conteudo)}` : '';
    return (
        `import requests\n\nresponse = requests.request(\n    ${JSON.stringify(metodo)},\n    ${JSON.stringify(url)},\n` +
        `    headers=${recuar(JSON.stringify(headers, null, 4), 4)}${corpoPy}\n)\nprint(response.status_code, response.text)`
    );
};
// #endregion
