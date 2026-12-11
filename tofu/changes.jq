# One line for each change in a plan. For an update, name each changed
# setting, never its value, so the log stays safe to show.
.resource_changes[]
| select(.change.actions != ["no-op"])
| (.change.before // {}) as $before
| (.change.after // {}) as $after
| "\(.address) \(.change.actions | join(" then "))"
  + if .change.actions == ["update"] then
      ": " + ([[$after, $before][] | paths(scalars)] | unique
        | map(. as $path
          | select(($after | try getpath($path) catch null) != ($before | try getpath($path) catch null))
          | map(tostring) | join("."))
        | join(", "))
    else "" end
