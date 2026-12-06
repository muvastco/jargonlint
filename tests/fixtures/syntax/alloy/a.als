// zork line comment
-- zork dash comment
/* zork block comment */
sig Zork { zork: set Zork }
fact { all z: Zork | z not in z.zork }
