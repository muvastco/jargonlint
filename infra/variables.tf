variable "state_key" {
  description = "The key for the state file. It is only in the infra secrets and in a copy you keep; without it no one can read the state."
  type        = string
  sensitive   = true
}
