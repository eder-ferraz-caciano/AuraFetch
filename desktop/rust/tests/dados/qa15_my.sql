CREATE TABLE m_isam (id INT PRIMARY KEY, t VARCHAR(20)) ENGINE=MyISAM DEFAULT CHARSET=latin1;
CREATE TABLE m_mem (id INT PRIMARY KEY, t VARCHAR(20)) ENGINE=MEMORY;
CREATE TABLE m_cs (id INT PRIMARY KEY, t VARCHAR(20) CHARACTER SET utf8mb4 COLLATE utf8mb4_bin, u VARCHAR(10)) DEFAULT CHARSET=ascii;
CREATE TABLE m_inv (id INT PRIMARY KEY, segredo INT INVISIBLE DEFAULT 7, email VARCHAR(100),
  CONSTRAINT ck_email CHECK (LOCATE('@', email) > 1), CONSTRAINT ck_up CHECK (UPPER(email) <> 'X'));
CREATE TABLE m_enum (id INT PRIMARY KEY, e ENUM('','a','b'), s SET('x','y'));
CREATE TABLE `  esp café` (id INT PRIMARY KEY, `nfc_café` INT, `nfd_café` INT);
CREATE TABLE pai_com_nome_bem_comprido_para_testar (id INT PRIMARY KEY, auto_id INT,
  CONSTRAINT fk_auto_referencia_com_nome_extremamente_longo_ate_64_chars_x FOREIGN KEY (auto_id) REFERENCES pai_com_nome_bem_comprido_para_testar(id));
CREATE TABLE filho_a (id INT PRIMARY KEY, b_id INT);
CREATE TABLE filho_b (id INT PRIMARY KEY, a_id INT, CONSTRAINT fk_b_a FOREIGN KEY (a_id) REFERENCES filho_a(id));
ALTER TABLE filho_a ADD CONSTRAINT fk_a_b FOREIGN KEY (b_id) REFERENCES filho_b(id);
CREATE TABLE m_idx (id INT PRIMARY KEY, n INT, KEY ix_desc (n DESC));
