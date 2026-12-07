// zork comment
zork_addr = 0x1234
function zork_check() => byte(zork_addr) == 1
achievement(title="zork string", description="zork", points=5, trigger=zork_check())
