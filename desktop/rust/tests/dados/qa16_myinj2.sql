-- QA r16: string com \' em COMMENT esconde um CREATE TABLE
CREATE TABLE t1 (id INT PRIMARY KEY) COMMENT='a\'; CREATE TABLE fantasma (x INT); -- ';
CREATE TABLE sentinela (id INT PRIMARY KEY);
