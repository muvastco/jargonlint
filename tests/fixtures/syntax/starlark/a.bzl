# zork rule
def zork_func(zork_arg):
    zork_local = "zork text"
    return {"zork_key": zork_local + zork_arg}

zork_rule = rule(implementation = zork_func)
