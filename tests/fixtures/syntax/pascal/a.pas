{ zork comment here }
program ZorkMain;
{$mode objfpc}
uses SysUtils;
(* zork block comment *)
var
  ZorkCount: Integer;
  ZorkName: string = 'zork value';
// zork line comment
procedure ZorkRun(ZorkArg: Integer);
begin
  WriteLn('zork text', ZorkArg);
end;
begin
  ZorkCount := 3;
  if ZorkCount > 2 then
    ZorkRun(ZorkCount);
end.
