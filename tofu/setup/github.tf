locals {
  repo = "jargonlint"

  secrets = {
    CLOUDFLARE_ACCOUNT_ID     = var.cloudflare_account_id
    CLOUDFLARE_API_TOKEN      = cloudflare_account_token.each["deploy"].value
    TOFU_CLOUDFLARE_API_TOKEN = cloudflare_account_token.each["tofu"].value
    TF_VAR_STATE_KEY          = var.state_key
    R2_ACCESS_KEY_ID          = cloudflare_account_token.state.id
    R2_SECRET_ACCESS_KEY      = sha256(cloudflare_account_token.state.value)
  }
}

moved {
  from = github_repository_environment.each["production"]
  to   = github_repository_environment.production
}

moved {
  from = github_repository_environment_deployment_policy.main["production"]
  to   = github_repository_environment_deployment_policy.main
}

moved {
  from = github_actions_environment_secret.each["production CLOUDFLARE_ACCOUNT_ID"]
  to   = github_actions_environment_secret.each["CLOUDFLARE_ACCOUNT_ID"]
}

moved {
  from = github_actions_environment_secret.each["production CLOUDFLARE_API_TOKEN"]
  to   = github_actions_environment_secret.each["CLOUDFLARE_API_TOKEN"]
}

resource "github_repository_environment" "production" {
  repository          = local.repo
  environment         = "production"
  can_admins_bypass   = false
  prevent_self_review = false

  deployment_branch_policy {
    protected_branches     = false
    custom_branch_policies = true
  }
}

resource "github_repository_environment_deployment_policy" "main" {
  repository     = local.repo
  environment    = github_repository_environment.production.environment
  branch_pattern = "main"
}

resource "github_repository_environment_deployment_policy" "stable" {
  repository     = local.repo
  environment    = github_repository_environment.production.environment
  branch_pattern = "stable"
}

resource "github_actions_environment_secret" "each" {
  for_each = toset(keys(local.secrets))

  repository  = local.repo
  environment = github_repository_environment.production.environment
  secret_name = each.key
  value       = local.secrets[each.key]
}
