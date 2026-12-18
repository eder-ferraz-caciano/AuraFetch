import { CheckCircle2, FlaskConical, XCircle } from 'lucide-react';
import { EstadoVazio } from '../../../componentes/EstadoVazio';
import type { ResultadoTeste } from '../http.tipos';
import './ResultadosTestes.css';

// #region Resultados dos testes
// Lista de testes com ✓/✗ e a mensagem de falha.
export const ResultadosTestes = ({ testes }: { testes: ResultadoTeste[] | undefined }) => {
    if (!testes?.length) {
        return (
            <EstadoVazio
                icone={<FlaskConical size={22} />}
                texto='Nenhum teste rodou. Escreva testes na aba "Testes" da requisição.'
            />
        );
    }
    const passaram = testes.filter((t) => t.passou).length;
    return (
        <div className="resultados-testes">
            <div
                className={`resultados-testes__resumo ${passaram === testes.length ? 'resultados-testes__resumo--ok' : 'resultados-testes__resumo--falha'}`}
            >
                {passaram}/{testes.length} testes passaram
            </div>
            <ul className="resultados-testes__lista">
                {testes.map((t, i) => (
                    <li
                        key={`${t.nome}-${i}`}
                        className={`resultados-testes__item ${t.passou ? '' : 'resultados-testes__item--falha'}`}
                    >
                        {t.passou ? (
                            <CheckCircle2 size={14} className="text-success" />
                        ) : (
                            <XCircle size={14} className="resultados-testes__icone-falha" />
                        )}
                        <span className="resultados-testes__nome">{t.nome}</span>
                        {t.erro && <span className="resultados-testes__erro">{t.erro}</span>}
                    </li>
                ))}
            </ul>
        </div>
    );
};
// #endregion
