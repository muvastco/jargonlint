; zork line comment
#ZORK_LIMIT = 10
Structure Zork
  Name.s
  Count.i
EndStructure

Procedure.i CountZork(*item.Zork)
  Protected text$ = "zork text"
  Protected escaped$ = ~"zork\tescaped"
  If *item\Count > #ZORK_LIMIT
    ProcedureReturn 0
  EndIf
  ProcedureReturn *item\Count + 1
EndProcedure
