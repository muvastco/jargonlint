-- zork comment
module Zork where

data ZorkType : Set where
  zork_con : ZorkType

record ZorkRec : Set where
  field zork_field : ZorkType

zork_fn : ZorkType -> ZorkType
zork_fn zork_param = zork_param
