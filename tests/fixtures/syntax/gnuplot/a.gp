# zork line comment
set title "zork plot"
set xlabel 'zork axis'
zork(x) = sin(x) * 2
plot zork(x) with lines lw 2 title "zork line", \
     'data.txt' using 1:2 with points notitle
