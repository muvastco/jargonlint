// zork comment here
module Zork.Main

(* zork block (* nested *) comment *)
/// zork doc comment
let zorkCount = 3
let zorkName = "zork value"
let zorkText = $"zork {zorkName} text"
type ZorkRecord = { ZorkField: int }
let zorkRun (zorkArg: int) =
    if zorkArg > 2 then printfn "zork found"
    zorkArg + 1
