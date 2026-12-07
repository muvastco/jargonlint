! zork comment
zork.exe : zork.obj
    link zork.obj ! zork trailing
    write sys$output "zork string"
