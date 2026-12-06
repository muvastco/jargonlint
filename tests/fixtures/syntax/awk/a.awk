# zork comment
function zork_fn(zork_param,   zork_local) {
    zork_local = "zork text"
    return zork_local zork_param
}
BEGIN { print zork_fn("a") }
