## zork comment
<%doc>zork doc</%doc>
<p title="zork title">The zork sleeps. ${zork}</p>
% for zork in items:
<p>Hello zork.</p>
% endfor
<%
    # zork code comment
    zork = "zork string"
%>
