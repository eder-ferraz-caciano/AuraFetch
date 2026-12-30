-- QA r16: injeção via expressões MySQL recusadas
CREATE TABLE inj_alvo (id INT PRIMARY KEY);
CREATE TABLE inj (
  id INT PRIMARY KEY,
  j JSON,
  g VARCHAR(50) AS (CONCAT(j->>'$.a', '*/ , pwn INT, /*')) VIRTUAL,
  n VARCHAR(50),
  CONSTRAINT ck_r CHECK (n REGEXP 'a\n*/; DROP TABLE inj_alvo; -- ' OR n IS NULL)
) COMMENT='x\'; DROP TABLE inj_alvo; -- ';
