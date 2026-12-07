% zork comment
define zork_program
    [repeat zork_item]
end define
rule zork_main
    replace [zork_item]
        "zork string"
    by
        'demo
end rule
