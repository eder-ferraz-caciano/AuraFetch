CREATE TABLE sentinela (id int primary key);
INSERT INTO sentinela VALUES (1),(2),(3);
CREATE TABLE `Cliente "VIP"; --` (
  id int unsigned NOT NULL AUTO_INCREMENT,
  `nome; DROP TABLE sentinela; --` varchar(60) CHARACTER SET utf8mb4 COLLATE utf8mb4_bin NOT NULL DEFAULT 'a''); DROP TABLE sentinela; --',
  `porco emoji` tinyint(1) DEFAULT 1,
  status enum('ativo','in''ativo','a,b') NOT NULL DEFAULT 'in''ativo',
  tags set('x','y','z') DEFAULT 'x,y',
  preco decimal(10,2) unsigned DEFAULT 0.00,
  dobro decimal(12,2) GENERATED ALWAYS AS (preco * 2) VIRTUAL,
  total decimal(12,2) AS (preco + 1) STORED,
  dados json DEFAULT (json_object('k', 'v''x')),
  criado datetime(3) DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
  bin varbinary(16) DEFAULT (uuid_to_bin(uuid())),
  `linha
quebra` int,
  PRIMARY KEY (id),
  UNIQUE KEY ix_dup (`nome; DROP TABLE sentinela; --`),
  KEY ix_func ((lower(`nome; DROP TABLE sentinela; --`)), preco DESC),
  CHECK (preco < 100000),
  CHECK (`porco emoji` in (0,1)),
  FULLTEXT KEY ft (`nome; DROP TABLE sentinela; --`)
) ENGINE=InnoDB COMMENT='coment''ário; DROP TABLE sentinela; --' AUTO_INCREMENT=50;
CREATE TABLE pedido (
  id bigint NOT NULL AUTO_INCREMENT PRIMARY KEY,
  cliente int unsigned,
  valor double DEFAULT -1.5 COMMENT 'valor "bruto"; --',
  ano year DEFAULT 2026,
  pt point SRID 4326,
  KEY ix_dup (cliente),
  KEY ix_inv (valor) INVISIBLE,
  CONSTRAINT `fk cli; --` FOREIGN KEY (cliente) REFERENCES `Cliente "VIP"; --` (id) ON DELETE CASCADE ON UPDATE SET NULL,
  CONSTRAINT chk_valor CHECK (valor <> 0)
) ENGINE=InnoDB;
CREATE TABLE part (
  id int NOT NULL, d date NOT NULL, PRIMARY KEY (id, d)
) PARTITION BY RANGE (year(d)) (PARTITION p25 VALUES LESS THAN (2026), PARTITION pmax VALUES LESS THAN MAXVALUE);
CREATE VIEW `vista ;` AS SELECT id, valor FROM pedido WHERE valor > 0;
CREATE TRIGGER `trg;x` BEFORE INSERT ON pedido FOR EACH ROW SET NEW.valor = abs(NEW.valor);
