grammar Zork;
// zork comment
zork : 'zork' ZORK { System.out.println("zork string"); } ;
ZORK : [a-z]+ -> skip ;
