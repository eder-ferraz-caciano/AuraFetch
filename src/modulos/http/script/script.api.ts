import type { ResultadoTeste, TipoLog } from '../http.tipos';

// #region Mensagens entre a tela e o worker
// Resposta HTTP serializável vista pelos scripts.
export interface RespostaDoScript {
    status: number;
    statusText: string;
    headers: Record<string, string>;
    body: string;
    time: number;
}

// Mensagens que o worker envia para a tela.
export type MensagemDoWorker =
    | { tipo: 'log'; nivel: TipoLog; mensagem: string }
    | { tipo: 'setEnv'; chave: string; valor: string }
    | { tipo: 'setVar'; chave: string; valor: string }
    | { tipo: 'fetch'; id: number; url: string; opcoes: OpcoesFetchDoScript }
    | { tipo: 'fim'; testes: ResultadoTeste[]; erro?: string };

// Mensagens que a tela envia para o worker.
export type MensagemParaWorker =
    | { tipo: 'iniciar'; codigo: string; variaveis: Record<string, string>; resposta?: RespostaDoScript }
    | { tipo: 'respostaFetch'; id: number; resposta?: RespostaDoScript; erro?: string };

// Opções de fetch que o script pode usar.
export interface OpcoesFetchDoScript {
    method?: string;
    headers?: Record<string, string>;
    body?: string;
}
// #endregion

// #region Asserções (aurafetch.expect)
// Erro lançado por uma asserção que falhou.
class FalhaDeAssercao extends Error {}

// Compara dois valores por estrutura (para toEqual).
const iguais = (a: unknown, b: unknown): boolean => JSON.stringify(a) === JSON.stringify(b);

// Mostra um valor de forma curta nas mensagens de falha.
const mostrar = (valor: unknown): string => {
    try {
        const texto = typeof valor === 'string' ? `"${valor}"` : JSON.stringify(valor);
        return texto && texto.length > 80 ? `${texto.slice(0, 77)}...` : String(texto);
    } catch {
        return String(valor);
    }
};

// Diz se o objeto tem o caminho "a.b.c".
const temCaminho = (valor: unknown, caminho: string): boolean => {
    let atual: unknown = valor;
    for (const parte of caminho.split('.')) {
        if (typeof atual !== 'object' || atual === null || !(parte in atual)) return false;
        atual = (atual as Record<string, unknown>)[parte];
    }
    return true;
};

// Cria as asserções no estilo expect(x).toBe(y), com .not para negar.
export const criarExpect = (valor: unknown) => {
    const montar = (negado: boolean) => {
        const verificar = (passou: boolean, descricao: string) => {
            if (passou === negado)
                throw new FalhaDeAssercao(`esperava ${mostrar(valor)} ${negado ? 'não ' : ''}${descricao}`);
        };
        return {
            toBe: (esperado: unknown) => verificar(Object.is(valor, esperado), `ser ${mostrar(esperado)}`),
            toEqual: (esperado: unknown) => verificar(iguais(valor, esperado), `ser igual a ${mostrar(esperado)}`),
            toBeTruthy: () => verificar(Boolean(valor), 'ser verdadeiro'),
            toBeFalsy: () => verificar(!valor, 'ser falso'),
            toBeDefined: () => verificar(valor !== undefined, 'estar definido'),
            toBeGreaterThan: (n: number) => verificar(typeof valor === 'number' && valor > n, `ser maior que ${n}`),
            toBeLessThan: (n: number) => verificar(typeof valor === 'number' && valor < n, `ser menor que ${n}`),
            toContain: (item: unknown) =>
                verificar(
                    (typeof valor === 'string' && typeof item === 'string' && valor.includes(item)) ||
                        (Array.isArray(valor) && valor.some((v) => iguais(v, item))),
                    `conter ${mostrar(item)}`,
                ),
            toHaveProperty: (caminho: string) =>
                verificar(temCaminho(valor, caminho), `ter a propriedade "${caminho}"`),
            toMatch: (padrao: RegExp | string) =>
                verificar(typeof valor === 'string' && new RegExp(padrao).test(valor), `casar com ${String(padrao)}`),
            toHaveLength: (n: number) =>
                verificar(
                    (typeof valor === 'string' || Array.isArray(valor)) && valor.length === n,
                    `ter tamanho ${n}`,
                ),
        };
    };
    return { ...montar(false), not: montar(true) };
};
// #endregion

// #region Compatibilidade com pm.expect (estilo chai)
// Palavras de ligação do chai que só devolvem a própria corrente.
const LIGACOES = ['to', 'be', 'been', 'is', 'that', 'which', 'and', 'has', 'have', 'with', 'at', 'of', 'same', 'deep'];

// Tipo de um valor no vocabulário do chai ("array", "null", "object"...).
const tipoChai = (valor: unknown) => (Array.isArray(valor) ? 'array' : valor === null ? 'null' : typeof valor);

// Subconjunto de chai usado nos scripts do Postman: pm.expect(x).to.equal(y), .to.be.true, .to.have.property...
export const criarExpectChai = (valor: unknown): Record<string, unknown> => {
    const montar = (negado: boolean): Record<string, unknown> => {
        const e = negado ? criarExpect(valor).not : criarExpect(valor);
        const tipo = (esperado: string) => {
            if ((tipoChai(valor) === esperado.toLowerCase()) === negado)
                throw new FalhaDeAssercao(`esperava ${mostrar(valor)} ${negado ? 'não ' : ''}ser do tipo ${esperado}`);
        };
        const corrente: Record<string, unknown> = {
            equal: e.toBe,
            equals: e.toBe,
            eql: e.toEqual,
            include: e.toContain,
            contain: e.toContain,
            above: e.toBeGreaterThan,
            below: e.toBeLessThan,
            property: e.toHaveProperty,
            lengthOf: e.toHaveLength,
            match: e.toMatch,
            a: tipo,
            an: tipo,
        };
        LIGACOES.forEach((palavra) => (corrente[palavra] = corrente));
        Object.defineProperties(corrente, {
            ok: { get: () => e.toBeTruthy() },
            true: { get: () => e.toBe(true) },
            false: { get: () => e.toBe(false) },
            undefined: { get: () => e.toBe(undefined) },
            null: { get: () => e.toBe(null) },
            not: { get: () => montar(!negado) },
        });
        return corrente;
    };
    return montar(false);
};
// #endregion

// #region API aurafetch
// Funções que ligam a API ao ambiente (worker real ou testes).
export interface PonteDoScript {
    enviar: (mensagem: MensagemDoWorker) => void;
    buscar: (url: string, opcoes: OpcoesFetchDoScript) => Promise<RespostaDoScript>;
}

// Converte um valor qualquer em texto para o console.
const paraTexto = (valor: unknown): string =>
    typeof valor === 'object' ? JSON.stringify(valor, null, 2) : String(valor);

// Resposta no formato que os scripts usam: status, headers.get(), json(), text().
const embrulharResposta = (r: RespostaDoScript) => ({
    status: r.status,
    statusText: r.statusText,
    ok: r.status >= 200 && r.status < 300,
    time: r.time,
    body: r.body,
    headers: { ...r.headers, get: (nome: string) => r.headers[nome.toLowerCase()] ?? null },
    // Síncronos como no Postman (pm.response.json().x); "await" continua funcionando.
    text: () => r.body,
    json: () => JSON.parse(r.body) as unknown,
});

// Executa o código do usuário com a API aurafetch e devolve os testes.
// O contrato aurafetch.setEnv / setVar / log não pode mudar.
export const rodarCodigo = async (
    codigo: string,
    variaveis: Record<string, string>,
    resposta: RespostaDoScript | undefined,
    ponte: PonteDoScript,
): Promise<ResultadoTeste[]> => {
    const testes: ResultadoTeste[] = [];
    const pendentes: Promise<void>[] = [];
    const valores = { ...variaveis };

    // Guarda o valor como texto, recusando nulo/indefinido como o app sempre fez.
    const gravar = (tipo: 'setEnv' | 'setVar', chave: string, valor: unknown) => {
        if (valor === undefined || valor === null) {
            const onde = tipo === 'setVar' ? ' na pasta' : '';
            ponte.enviar({
                tipo: 'log',
                nivel: 'error',
                mensagem: `[aurafetch] Tentativa de salvar '${chave}'${onde} com valor nulo ou indefinido.`,
            });
            return;
        }
        valores[chave] = String(valor);
        ponte.enviar({ tipo, chave, valor: String(valor) });
    };

    const aurafetch = {
        setEnv: (chave: string, valor: unknown) => gravar('setEnv', chave, valor),
        setVar: (chave: string, valor: unknown) => gravar('setVar', chave, valor),
        getVar: (chave: string): string | undefined => valores[chave],
        log: (msg: unknown) => ponte.enviar({ tipo: 'log', nivel: 'log', mensagem: `[aurafetch] ${paraTexto(msg)}` }),
        expect: criarExpect,
        test: (nome: string, fn: () => unknown) => {
            // Reserva a posição para os resultados saírem na ordem em que foram declarados.
            const posicao = testes.push({ nome, passou: false }) - 1;
            const execucao = (async () => {
                try {
                    await fn();
                    testes[posicao] = { nome, passou: true };
                } catch (erro) {
                    testes[posicao] = {
                        nome,
                        passou: false,
                        erro: erro instanceof Error ? erro.message : String(erro),
                    };
                }
            })();
            pendentes.push(execucao);
        },
        response: resposta ? embrulharResposta(resposta) : undefined,
    };

    // Atalho compatível com scripts do Postman (pm.*), traduzido para a API aurafetch.
    const respostaPm = aurafetch.response && {
        ...aurafetch.response,
        code: aurafetch.response.status,
        responseTime: aurafetch.response.time,
        to: {
            have: {
                status: (esperado: number) => criarExpect(aurafetch.response?.status).toBe(esperado),
                header: (nome: string) => criarExpect(aurafetch.response?.headers.get(nome)).not.toBe(null),
            },
        },
    };
    const pm = {
        test: aurafetch.test,
        expect: criarExpectChai,
        response: respostaPm,
        environment: { set: aurafetch.setEnv, get: aurafetch.getVar },
        collectionVariables: { set: aurafetch.setVar, get: aurafetch.getVar },
        variables: { set: aurafetch.setVar, get: aurafetch.getVar },
        globals: { set: aurafetch.setEnv, get: aurafetch.getVar },
    };

    const buscar = async (url: string, opcoes: OpcoesFetchDoScript = {}) =>
        embrulharResposta(await ponte.buscar(url, opcoes));
    const console = {
        log: (...partes: unknown[]) =>
            ponte.enviar({ tipo: 'log', nivel: 'log', mensagem: partes.map(paraTexto).join(' ') }),
        warn: (...partes: unknown[]) =>
            ponte.enviar({ tipo: 'log', nivel: 'warn', mensagem: partes.map(paraTexto).join(' ') }),
        error: (...partes: unknown[]) =>
            ponte.enviar({ tipo: 'log', nivel: 'error', mensagem: partes.map(paraTexto).join(' ') }),
    };

    const FuncaoAssincrona = Object.getPrototypeOf(async () => {}).constructor as new (
        ...args: string[]
    ) => (...valores: unknown[]) => Promise<unknown>;
    const executar = new FuncaoAssincrona('aurafetch', 'pm', 'fetch', 'tauriFetch', 'console', codigo);
    await executar(aurafetch, pm, buscar, buscar, console);
    await Promise.all(pendentes);
    return testes;
};
// #endregion
