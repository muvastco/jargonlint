package zork_pkg
# zork comment
default zork_allow := false
zork_allow if {
	zork_value := "zork text"
	input.zork_field == zork_value
}
