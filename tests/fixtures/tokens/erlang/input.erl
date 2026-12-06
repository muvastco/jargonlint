-module(zork_mod).
-export([zork_function/1]).
-record(zork_rec, {zork_field}).
-type zork_type() :: integer().

%% zork comment
zork_function(ZorkParam) ->
    ZorkLocal = "zork string",
    {ZorkLocal, ZorkParam}.
