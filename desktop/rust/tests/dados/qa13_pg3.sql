CREATE TABLE "p
ai" ("k
1" int PRIMARY KEY, "u
2" int UNIQUE);
CREATE TABLE filho ("r
1" int REFERENCES "p
ai"("k
1"), "c
3" int);
CREATE INDEX ix_nl ON filho ("c
3");
