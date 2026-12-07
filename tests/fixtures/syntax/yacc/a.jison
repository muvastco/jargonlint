/* zork block */
%token ZORK
%%
zork_start : ZORK { $$ = "zork string"; } ;
