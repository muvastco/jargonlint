#!/usr/bin/env tclsh
# zork comment here
set zork_count 3
proc zork_run {zork_arg} {
    puts "zork value $zork_arg [string length zork]"
    return $zork_arg ;# zork tail comment
}
if {$zork_count > 2} {
    zork_run "zork text"
}
