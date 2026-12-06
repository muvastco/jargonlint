module Main

-- zork comment
data ZorkType = MkZork Nat

zork_function : Nat -> String
zork_function zork_param =
  let zork_local = "zork string" in
  zork_local
