# zork line comment
/* zork block comment */
set ZORK;
param cost {ZORK} >= 0;
var amount {j in ZORK} >= 0;
minimize total: sum {j in ZORK} cost[j] * amount[j];
subject to limit: sum {j in ZORK} amount[j] <= 10;
option solver 'zork';
display "zork text";
