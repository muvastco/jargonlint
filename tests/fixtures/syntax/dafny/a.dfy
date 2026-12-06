// zork line comment
/* zork /* nested */ block comment */
method Zork(x: int) returns (zork: int)
  ensures zork == x
{
  print "zork string\n";
  zork := x;
}
