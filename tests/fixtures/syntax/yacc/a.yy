%{
/* zork code comment */
%}
%token ZORK
%%
zork : ZORK { puts("zork string"); } ;
%%
