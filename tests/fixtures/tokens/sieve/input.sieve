require ["fileinto", "vacation"];
# zork comment
/* zork block */
if header :contains "subject" "zork string" {
    fileinto "Zork";
}
vacation text:
The zork is away.
.
;
