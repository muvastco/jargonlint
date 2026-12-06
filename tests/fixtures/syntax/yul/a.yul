// zork line comment
/* zork block comment */
object "zork string" {
    code {
        function zork(a) -> b { b := add(a, 1) }
        sstore(0, zork(1))
    }
}
