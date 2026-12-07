// zork comment
grammar Zork
entry Model: zorks+=Zork*;
/* zork block */
Zork: 'zork' name=ID;
