# zork comment
zork_func() {
  local zork_local="zork text"
  echo "$zork_local" "$1"
}
zork_var='zork text'
zork_func "$zork_var"
