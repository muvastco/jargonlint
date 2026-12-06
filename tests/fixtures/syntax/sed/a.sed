# zork line comment
/^start/d
s/old/zork text/g
y/abc/xyz/
:zork
/end/!{
  N
  b zork
}
a\
zork appended text
i zork inserted text
