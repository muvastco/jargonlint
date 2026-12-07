%{
/* zork block */
%}
%token ZORK
%%
zork_input: ZORK { puts("zork string"); } ;
%%
