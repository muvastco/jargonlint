// zork line comment
#include <core.p4>
/* zork block comment */
header zork_t {
    bit<8> zork;
}
@name("zork string") action zork_drop() { mark_to_drop(); }
