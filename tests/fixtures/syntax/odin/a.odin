package main
// zork comment
Zork_Type :: struct {
	zork_field: int,
}
zork_fn :: proc(zork_param: int) -> Zork_Type {
	zork_value := "zork text"
	_ = zork_value
	return Zork_Type{zork_field = zork_param}
}
