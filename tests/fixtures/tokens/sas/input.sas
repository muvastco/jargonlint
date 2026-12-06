/* zork block comment */
* zork statement comment;
libname zork '/data/zork';
data work.zork;
    set zork.input;
    length name $ 20;
    if count > 0 then label = "zork text";
run;
proc print data=work.zork;
    var name count;
run;
%macro report(table);
    %put &table.;
%mend;
