* zork line comment
/* zork block /* nested */ comment */
program define zork
    syntax varlist [if]
    local count = 1 // zork trailing comment
    foreach var of local varlist {
        display "zork `var'"
        generate zork_total = `count' + $base
    }
end
