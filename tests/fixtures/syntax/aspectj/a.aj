// zork line comment
/* zork block comment */
public aspect Zork {
    before(): execution(* zork(..)) { System.out.println("zork string"); }
}
