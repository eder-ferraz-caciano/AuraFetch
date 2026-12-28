-- QA r14: origem MySQL (dados de teste fictícios)
CREATE TABLE sentinela (id int PRIMARY KEY);
INSERT INTO sentinela VALUES (1),(2),(3);

CREATE TABLE `order` (
  id bigint unsigned NOT NULL AUTO_INCREMENT,
  opcoes SET('a','b','c d','é''x') NOT NULL DEFAULT 'a,b',
  bits BIT(7) DEFAULT b'1010101',
  bit1 BIT(1) NOT NULL DEFAULT b'0',
  dados JSON DEFAULT (JSON_OBJECT('k', 'v')),
  lista JSON DEFAULT (JSON_ARRAY()),
  criado timestamp(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
  alterado datetime(6) DEFAULT CURRENT_TIMESTAMP(6) ON UPDATE CURRENT_TIMESTAMP(6),
  alt2 timestamp NULL DEFAULT NULL ON UPDATE CURRENT_TIMESTAMP,
  ano YEAR DEFAULT '2024',
  preco decimal(65,30) DEFAULT 0.000000000000000000000000000001,
  d double(10,4) unsigned,
  f float(7,3),
  m mediumint unsigned zerofill,
  txt mediumtext,
  blob1 longblob,
  PRIMARY KEY (id)
) ENGINE=InnoDB AUTO_INCREMENT=4242 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci
  COMMENT='Pedidos "com aspas" e ''simples'' 😀 -- fim';

CREATE TABLE artigo (
  id int NOT NULL AUTO_INCREMENT PRIMARY KEY,
  titulo varchar(200) COLLATE utf8mb4_bin NOT NULL COMMENT 'título ''x'' "y" 🚀 \\ barra',
  corpo text,
  local POINT NOT NULL SRID 4326,
  area GEOMETRY,
  FULLTEXT KEY ft_tc (corpo),
  SPATIAL KEY sp_local (local),
  KEY ix_pref (titulo(20) DESC),
  KEY ix_expr ((lower(titulo)))
) AUTO_INCREMENT=100 COMMENT='artigos';

CREATE TABLE gerado (
  a int NOT NULL PRIMARY KEY,
  b int GENERATED ALWAYS AS (a * 2) VIRTUAL,
  c int GENERATED ALWAYS AS (b + 1) STORED,
  d varchar(50) AS (concat('v', c)) VIRTUAL,
  CHECK (a >= 0)
);

CREATE TABLE p (x int, y varchar(10), PRIMARY KEY (x, y));
CREATE TABLE f (
  id int PRIMARY KEY, x int, y varchar(10),
  CONSTRAINT fk_f FOREIGN KEY (x, y) REFERENCES p (x, y) ON DELETE SET NULL ON UPDATE CASCADE
);
CREATE TABLE f2 (id int PRIMARY KEY, x int NOT NULL, y varchar(10) NOT NULL,
  CONSTRAINT fk_f2 FOREIGN KEY (x, y) REFERENCES p (x, y) ON DELETE RESTRICT ON UPDATE NO ACTION);

CREATE TABLE `select` (`from` int PRIMARY KEY, `where` enum('sim','não','talvez ''x''') DEFAULT 'não', `key` tinyint(1) DEFAULT 0);

CREATE TABLE tabela_com_nome_de_sessenta_e_quatro_caracteres_para_testar_xx (
  coluna_com_nome_de_sessenta_e_quatro_caracteres_para_testar_xyz int PRIMARY KEY
);

CREATE TABLE lp (id int NOT NULL, r varchar(10) NOT NULL, PRIMARY KEY (id, r))
  PARTITION BY LIST COLUMNS (r) (PARTITION p_sul VALUES IN ('sul'), PARTITION p_norte VALUES IN ('norte'));
CREATE TABLE hp (id int NOT NULL PRIMARY KEY) PARTITION BY HASH (id) PARTITIONS 3;

CREATE VIEW v_order AS SELECT id FROM `order`;
CREATE TRIGGER tg_order BEFORE INSERT ON `order` FOR EACH ROW SET NEW.ano = NEW.ano;

CREATE TABLE `x'); DROP TABLE sentinela; --` (
  `a"; DROP TABLE sentinela; --` varchar(50) DEFAULT 'x''); DROP TABLE sentinela; --' COMMENT '*/ DROP TABLE sentinela; /*',
  `b``c` int
) COMMENT = '''); DROP TABLE sentinela; -- $$ \\';
