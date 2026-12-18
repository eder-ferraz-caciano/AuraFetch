// Recursos estilo Postman: testes pós-resposta, runner de pasta e importação de coleção v2.1.
describe('AuraFetch - Testes, Runner e Postman', () => {
    const API = 'http://localhost:3000';

    beforeEach(() => {
        cy.clearLocalStorage();
        cy.visit('/');
        cy.get('.app-title', { timeout: 30000 }).should('be.visible');
    });

    // Digita no CodeMirror da aba atual, substituindo o conteúdo.
    const digitarNoEditor = (texto: string) => {
        cy.get('.cm-content').first().click().type('{selectall}{backspace}');
        cy.get('.cm-content').first().type(texto, { parseSpecialCharSequences: false, delay: 0 });
    };

    it('roda os testes da requisição e mostra o placar', () => {
        cy.intercept('GET', `${API}/todos/1`, { statusCode: 200, body: { id: 1, titulo: 'x' } }).as('todo');
        cy.get('.sidebar-tree-container').contains('Listar Dados').click({ force: true });
        cy.get('.tab').contains('Testes').click();
        digitarNoEditor(
            'aurafetch.test("status 200", () => aurafetch.expect(aurafetch.response.status).toBe(200));\naurafetch.test("falha proposital", () => aurafetch.expect(1).toBe(2));',
        );
        cy.contains('button', 'Enviar').click({ force: true });
        cy.wait('@todo');
        cy.get('.bottom-tabs .tab', { timeout: 15000 }).contains('Testes').should('exist');
        cy.get('.resultados-testes__resumo').should('contain', '1/2 testes passaram');
        cy.get('.resultados-testes__item--falha').should('contain', 'falha proposital');
    });

    it('executa a pasta no runner com relatório', () => {
        cy.intercept('GET', `${API}/todos/1`, { statusCode: 200, body: { ok: true } }).as('todo');
        cy.get('.sidebar-tree-container').contains('Meu Servidor/Projeto').click({ force: true });
        cy.contains('button', 'Runner').click();
        cy.get('.modal-content').contains('button', 'Iniciar (1)').click();
        cy.wait('@todo');
        cy.get('[data-testid="runner-resumo"]', { timeout: 15000 })
            .should('contain', '1 ok')
            .and('contain', '0 falhas');
        cy.get('.runner__resultados').should('contain', 'Listar Dados').and('contain', '200');
    });

    it('importa coleção do Postman como novo workspace', () => {
        cy.get('label[title="Importar"] input[type=file]').selectFile('cypress/fixtures/postman_colecao.json', {
            force: true,
        });
        cy.get('.sidebar-tree-container')
            .should('contain', 'Loja Postman')
            .and('contain', 'Produtos')
            .and('contain', 'Listar Produtos');
        // A coleção original continua lá.
        cy.get('.sidebar-tree-container').should('contain', 'Listar Dados');

        cy.intercept('GET', `${API}/produtos?limite=10`, { statusCode: 200, body: [] }).as('produtos');
        cy.get('.sidebar-tree-container').contains('Listar Produtos').click({ force: true });
        cy.contains('button', 'Enviar').click({ force: true });
        cy.wait('@produtos');
        cy.get('.bottom-tabs .tab', { timeout: 15000 }).contains('Testes').click();
        cy.get('.resultados-testes__resumo').should('contain', '1/1');
    });
});
