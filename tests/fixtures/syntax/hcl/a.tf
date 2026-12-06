# zork comment
variable "zork_var" {
  default = "zork string"
}

resource "zork_type" "zork_name" {
  zork_field = var.zork_var
}
