# zork comment
let
  zork_value = "zork text";
  zork_fn = zork_arg: { zork_field = zork_arg; };
in
{
  zork_attr = zork_fn zork_value;
}
