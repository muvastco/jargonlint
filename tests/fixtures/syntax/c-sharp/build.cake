#addin nuget:?package=Zork
// zork comment
var target = Argument("target", "zork");
Task("Zork").Does(() => { Information("zork text"); });
RunTarget(target);
