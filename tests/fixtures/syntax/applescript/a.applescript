-- zork line comment
# zork hash comment
(* zork block (* nested *) comment *)
property zorkName : "zork text"

on zork(theCount)
	set zorkTotal to theCount + 1
	tell application "Finder"
		display dialog zorkName
	end tell
	return zorkTotal
end zork
