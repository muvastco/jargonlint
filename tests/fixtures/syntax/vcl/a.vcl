# zork hash comment
// zork line comment
/* zork block comment */
sub vcl_recv {
    set req.http.zork = "zork string";
}
