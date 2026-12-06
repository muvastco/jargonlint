; zork line comment
/*
zork block comment
*/
#Requires AutoHotkey v2.0
zorkCount := 0

^j::
{
    global zorkCount
    zorkCount += 1
    MsgBox "zork text " zorkCount
    Send 'zork keys'
}

ZorkTotal(items) {
    for item in items
        total += item
    return total
}
