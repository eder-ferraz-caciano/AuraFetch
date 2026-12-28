-- QA r16 MySQL
CREATE TABLE `key` (
  `group` INT NOT NULL,
  `order` INT NOT NULL AUTO_INCREMENT,
  `desc` TINYTEXT,
  preco DECIMAL(10,2) UNSIGNED NOT NULL DEFAULT 0.00,
  fator FLOAT(7,3) DEFAULT 1.5,
  dupla DOUBLE PRECISION DEFAULT -2.5e10,
  ts TIMESTAMP NULL DEFAULT NULL,
  ts0 TIMESTAMP NOT NULL DEFAULT '2000-01-01 00:00:00',
  criado DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
  alterado DATETIME(3) DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
  ano YEAR DEFAULT 2024,
  hora TIME(2) DEFAULT '12:00:00.50',
  blob_m MEDIUMBLOB,
  texto LONGTEXT,
  total DECIMAL(12,2) AS (preco * 2) STORED,
  rotulo VARCHAR(40) AS (CONCAT(`group`, '-', `desc`)) VIRTUAL,
  nome VARCHAR(300) NOT NULL DEFAULT '',
  `interval` INT DEFAULT 0 CHECK (`interval` >= 0),
  estado CHAR(1) DEFAULT 'A',
  PRIMARY KEY (`group`, `order`),
  KEY ix_order (`order`),
  KEY ix_prefixo (nome(20), texto(50)),
  CONSTRAINT ck_estado CHECK ((CASE WHEN estado = 'B' THEN preco > 0 ELSE 1 END) = 1),
  CONSTRAINT ck_nome CHECK (nome REGEXP '^[a-z]*$' OR nome = ''),
  CONSTRAINT ck_coal CHECK (COALESCE(ano, 2000) >= 1990)
) ENGINE=InnoDB COMMENT='tabela key\nmulti linha */ fim';

CREATE TABLE `user` (
  id INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
  k_group INT NOT NULL,
  k_order INT NOT NULL,
  `select` TINYINT(1) DEFAULT 0,
  ip VARBINARY(16),
  j JSON,
  tipo VARCHAR(10) AS (j->>'$.tipo') STORED,
  KEY ix_tipo (tipo),
  CONSTRAINT fk_user_key FOREIGN KEY (k_group, k_order) REFERENCES `key`(`group`, `order`) ON DELETE CASCADE
) COMMENT 'u';

-- 64 caracteres, colidem ao truncar para 63 bytes no PG
CREATE TABLE nome_de_tabela_com_sessenta_e_quatro_caracteres_exatos_aqui_xxx1 (id INT PRIMARY KEY);
CREATE TABLE nome_de_tabela_com_sessenta_e_quatro_caracteres_exatos_aqui_xxx2 (id INT PRIMARY KEY);
CREATE TABLE `çãçãçãçãçãçãçãçãçãçãçãçãçãçãçãçãçã` (id INT PRIMARY KEY);
