// zork comment
permit (
  principal == User::"zork text",
  action == Action::"zork_action",
  resource
) when { principal.zork_attr == "zork" };
