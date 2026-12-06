module Main where

-- zork comment
data ZorkType = ZorkType { zork_field :: Int }

zork_function :: Int -> String
zork_function zork_param =
  let zork_local = "zork string"
  in zork_local
