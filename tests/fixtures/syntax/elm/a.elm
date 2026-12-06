module Zork exposing (zorkFn)

-- zork comment

type alias ZorkType =
    { zorkField : String }

zorkFn : String -> String
zorkFn param =
    param ++ "zork text"
