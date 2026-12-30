//! As áreas do projeto (grupos de tabelas no desenho) e quem pertence a cada uma. O retângulo
//! de cada área é por visão e fica no layout (nó `r:<id>`, estilo `largura,altura`).

use aylis::db::Db;

use super::erro;
use crate::modulos::fluxos::modelo::Area;

// #region Consultas
// As áreas do projeto, pelo nome (a mãe pelo nome também)
pub fn listar(db: &Db, projeto: i64) -> Result<Vec<Area>, String> {
    let linhas = db
        .query(
            "select a.id, a.nome, a.cor, coalesce(m.nome, '') as pai, a.recolhida
             from area a left join area m on m.id = a.pai_id
             where a.projeto_id = :p order by a.nome collate nocase",
            &[("p", &projeto)],
        )
        .map_err(erro)?;
    let mut v = Vec::with_capacity(linhas.len());
    for l in &linhas {
        v.push(Area {
            id: l.get("id").map_err(erro)?,
            nome: l.get("nome").map_err(erro)?,
            cor: l.get("cor").map_err(erro)?,
            pai: l.get("pai").map_err(erro)?,
            recolhida: l.get("recolhida").map_err(erro)?,
        });
    }
    Ok(v)
}

// O id da área pelo nome (vazio: nenhuma)
fn id_por_nome(db: &Db, projeto: i64, nome: &str) -> Result<Option<i64>, String> {
    if nome.trim().is_empty() {
        return Ok(None);
    }
    let id: Option<i64> = db
        .value(
            "select id from area where projeto_id = :p and nome = :n",
            &[("p", &projeto), ("n", &nome.trim())],
        )
        .map_err(erro)?;
    id.map(Some)
        .ok_or_else(|| format!("A área \"{}\" não existe.", nome.trim()))
}
// #endregion

// #region Validação
// O nome da área: de 1 a 80 caracteres, sem controle
pub fn validar_nome(nome: &str) -> Result<(), String> {
    let n = nome.trim();
    if n.is_empty() {
        return Err("Dê um nome à área.".into());
    }
    if n.chars().count() > 80 {
        return Err("O nome da área passa de 80 caracteres.".into());
    }
    if n.chars().any(char::is_control) {
        return Err("O nome da área não pode ter quebra de linha nem tabulação.".into());
    }
    Ok(())
}

// A cor: vazia ou #RRGGBB
pub fn validar_cor(cor: &str) -> Result<(), String> {
    let c = cor.trim();
    let ok = c.is_empty()
        || (c.len() == 7 && c.starts_with('#') && c[1..].chars().all(|x| x.is_ascii_hexdigit()));
    if ok {
        Ok(())
    } else {
        Err(format!(
            "A cor \"{c}\" não é válida (use #RRGGBB, ex.: #2563EB)."
        ))
    }
}

// Recusa outra área com o mesmo nome sem diferença de maiúsculas
fn nome_livre(db: &Db, projeto: i64, nome: &str, id: i64) -> Result<(), String> {
    let outra: Option<String> = db
        .value(
            "select nome from area where projeto_id = :p and lower(nome) = lower(:n) and id <> :id",
            &[("p", &projeto), ("n", &nome.trim()), ("id", &id)],
        )
        .map_err(erro)?;
    match outra {
        Some(o) => Err(format!("Já existe a área \"{o}\".")),
        None => Ok(()),
    }
}

// A mãe não pode ser a própria área nem uma que está dentro dela
fn sem_ciclo(db: &Db, id: i64, pai: Option<i64>) -> Result<(), String> {
    let mut atual = pai;
    let mut passos = 0;
    while let Some(a) = atual {
        if a == id {
            return Err(if pai == Some(id) {
                "Uma área não pode ficar dentro dela mesma.".into()
            } else {
                "Essa mãe está dentro desta área (uma filha não pode ser a mãe).".into()
            });
        }
        passos += 1;
        if passos > 1000 {
            break;
        }
        atual = db
            .value::<Option<i64>>("select pai_id from area where id = :a", &[("a", &a)])
            .map_err(erro)?;
    }
    Ok(())
}
// #endregion

// #region Gravação
// Cria uma área (a mãe pelo nome, vazio: nenhuma)
pub fn criar(db: &Db, projeto: i64, nome: &str, cor: &str, pai: &str) -> Result<i64, String> {
    validar_nome(nome)?;
    validar_cor(cor)?;
    db.transaction(|db| -> Result<i64, String> {
        nome_livre(db, projeto, nome, 0)?;
        let pai = id_por_nome(db, projeto, pai)?;
        db.value(
            "insert into area (projeto_id, nome, cor, pai_id) values (:p, :n, :c, :m) returning id",
            &[
                ("p", &projeto),
                ("n", &nome.trim()),
                ("c", &cor.trim()),
                ("m", &pai),
            ],
        )
        .map_err(erro)
    })
}

// Troca nome, cor, mãe e se está recolhida
pub fn salvar(db: &Db, projeto: i64, area: &Area) -> Result<(), String> {
    validar_nome(&area.nome)?;
    validar_cor(&area.cor)?;
    db.transaction(|db| -> Result<(), String> {
        nome_livre(db, projeto, &area.nome, area.id)?;
        let pai = id_por_nome(db, projeto, &area.pai)?;
        sem_ciclo(db, area.id, pai)?;
        let n = db
            .execute(
                "update area set nome = :n, cor = :c, pai_id = :m, recolhida = :r where id = :id and projeto_id = :p",
                &[
                    ("n", &area.nome.trim()),
                    ("c", &area.cor.trim()),
                    ("m", &pai),
                    ("r", &area.recolhida),
                    ("id", &area.id),
                    ("p", &projeto),
                ],
            )
            .map_err(erro)?;
        if n == 0 {
            return Err("A área não existe mais.".into());
        }
        Ok(())
    })
}

// Apaga a área: as tabelas dela ficam sem área e as filhas sobem para a mãe dela
pub fn apagar(db: &Db, projeto: i64, id: i64) -> Result<(), String> {
    db.transaction(|db| -> Result<(), String> {
        // pai_id nulo (área de cima) não pode ser confundido com "a área não existe"
        let pai: Option<i64> = db
            .value(
                "select coalesce(pai_id, 0) from area where id = :id and projeto_id = :p",
                &[("id", &id), ("p", &projeto)],
            )
            .map_err(erro)?;
        let Some(pai) = pai else {
            return Err("A área não existe mais.".into());
        };
        let pai = (pai != 0).then_some(pai);
        db.execute(
            "update area set pai_id = :m where pai_id = :id",
            &[("m", &pai), ("id", &id)],
        )
        .map_err(erro)?;
        db.execute(
            "update tabela set area_id = null where area_id = :id",
            &[("id", &id)],
        )
        .map_err(erro)?;
        db.execute("delete from area where id = :id", &[("id", &id)])
            .map_err(erro)?;
        db.execute(
            "delete from layout where projeto_id = :p and no = :no",
            &[("p", &projeto), ("no", &format!("r:{id}"))],
        )
        .map_err(erro)?;
        Ok(())
    })
}

// Leva as tabelas (pelo nome) para a área (vazio: tira de área)
pub fn mover_tabelas(
    db: &Db,
    projeto: i64,
    tabelas: &[String],
    area: &str,
) -> Result<usize, String> {
    db.transaction(|db| -> Result<usize, String> {
        let area = id_por_nome(db, projeto, area)?;
        let mut n = 0;
        for t in tabelas {
            let mudou = db
                .execute(
                    "update tabela set area_id = :a where projeto_id = :p and nome = :t",
                    &[("a", &area), ("p", &projeto), ("t", t)],
                )
                .map_err(erro)?;
            if mudou == 0 {
                return Err(format!("A tabela \"{t}\" não existe no projeto."));
            }
            n += mudou as usize;
        }
        Ok(n)
    })
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use crate::modulos::fluxos::dados::{projetos, teste::banco_temporario};

    #[test]
    fn criar_mover_aninhar_e_apagar() {
        let banco = banco_temporario("areas");
        let db = banco.db().unwrap();
        let p = projetos::criar(&db, "P", "").unwrap();
        db.execute(
            "insert into tabela (projeto_id, nome) values (:p, 'a'), (:p, 'b')",
            &[("p", &p)],
        )
        .unwrap();
        let cad = criar(&db, p, "Cadastros", "#2563EB", "").unwrap();
        let sub = criar(&db, p, "Pessoas", "", "Cadastros").unwrap();
        assert!(criar(&db, p, "cadastros", "", "").is_err());
        assert!(criar(&db, p, "X", "azul", "").is_err());
        assert_eq!(
            mover_tabelas(&db, p, &["a".into(), "b".into()], "Pessoas").unwrap(),
            2
        );
        assert!(mover_tabelas(&db, p, &["zzz".into()], "Pessoas").is_err());
        // A mãe não pode ser a filha
        let mut c = listar(&db, p)
            .unwrap()
            .into_iter()
            .find(|a| a.id == cad)
            .unwrap();
        c.pai = "Pessoas".into();
        assert!(salvar(&db, p, &c).is_err());
        let carregado = projetos::carregar(&db, p).unwrap();
        assert!(carregado.tabelas.iter().all(|t| t.area == "Pessoas"));
        assert_eq!(
            carregado.area_e_filhas("Cadastros"),
            vec!["Cadastros", "Pessoas"]
        );
        // Apagar a filha devolve as tabelas para fora de área
        apagar(&db, p, sub).unwrap();
        let carregado = projetos::carregar(&db, p).unwrap();
        assert!(carregado.tabelas.iter().all(|t| t.area.is_empty()));
        assert_eq!(carregado.areas.len(), 1);
        // A área de cima (sem mãe) também se apaga
        apagar(&db, p, cad).unwrap();
        assert!(projetos::carregar(&db, p).unwrap().areas.is_empty());
        assert!(apagar(&db, p, cad).is_err());
    }
}
// #endregion
