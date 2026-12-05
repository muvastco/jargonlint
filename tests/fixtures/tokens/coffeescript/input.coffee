#!/usr/bin/env coffee
# zork comment here
###
zork block comment
###
zorkCount = 3
zorkName = "zork value #{zorkCount}"
zorkPlain = 'zork single'
class ZorkThing extends Base
  zorkRun: (zorkArg) ->
    return zorkArg if zorkArg > 2
    @zorkField = """
      zork heredoc text
    """
zorkMatch = /match/i.test zorkName
