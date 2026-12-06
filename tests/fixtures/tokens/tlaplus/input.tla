---- MODULE Zork ----
EXTENDS Naturals
\* zork comment
VARIABLE zork_var
ZorkOp(zork_arg) == zork_arg + 1
Init == zork_var = 0
Msg == "zork text"
====
