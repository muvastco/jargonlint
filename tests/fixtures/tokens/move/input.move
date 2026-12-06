// zork line comment
/* zork block comment */
module 0x1::zork {
    public fun zork(value: u64): vector<u8> {
        assert!(value > 0, 1);
        b"zork string"
    }
}
