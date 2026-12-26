CREATE TABLE t3 (`a
b` int, e enum('x\ny','z') DEFAULT 'z', KEY ix_ab (`a
b`), KEY ix_e (e));
CREATE TABLE t4 (id int, KEY ix_ab (id));
