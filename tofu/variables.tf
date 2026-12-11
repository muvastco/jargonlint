variable "cloudflare_account_id" {
  description = "The Cloudflare account of the site. It is only in the production secrets, never in a file."
  type        = string
  sensitive   = true
}

variable "state_key" {
  description = "The key for the state file. It is only in the production secrets and in a copy you keep; without it no one can read the state."
  type        = string
  sensitive   = true
}

variable "release_app_id" {
  description = "The release app, which sets stable to each release. It is only in the repo secrets, never in a file."
  type        = number
  sensitive   = true
}
