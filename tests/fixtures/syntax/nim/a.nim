#!/usr/bin/env nim
# zork comment here
#[ zork block
   comment ]#
## zork doc comment
import strutils
const zorkCount = 3
let zorkName = "zork value"
let zorkRaw = r"zork raw"
type ZorkThing = object
  zorkField: int
proc zorkRun(zorkArg: int): string {.inline.} =
  result = """zork text"""
  echo zorkName, zorkArg
