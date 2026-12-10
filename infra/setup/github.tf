locals {
  repo = "jargonlint"

  shared = {
    CLOUDFLARE_ACCOUNT_ID = var.cloudflare_account_id
    TF_VAR_STATE_KEY      = var.state_key
    R2_ACCESS_KEY_ID      = cloudflare_account_token.state.id
    R2_SECRET_ACCESS_KEY  = sha256(cloudflare_account_token.state.value)
  }

  secrets = merge([
    for env in keys(local.tokens) : {
      for name in concat(env == "production" ? ["CLOUDFLARE_ACCOUNT_ID"] : keys(local.shared), ["CLOUDFLARE_API_TOKEN"]) :
      "${env} ${name}" => { env = env, name = name }
    }
  ]...)
}

data "github_user" "me" {
  username = ""
}

resource "github_repository_environment" "each" {
  for_each = local.tokens

  repository          = local.repo
  environment         = each.key
  can_admins_bypass   = false
  prevent_self_review = false

  dynamic "reviewers" {
    for_each = each.key == "infra" ? [data.github_user.me.id] : []
    content {
      users = [reviewers.value]
    }
  }

  deployment_branch_policy {
    protected_branches     = false
    custom_branch_policies = true
  }
}

resource "github_repository_environment_deployment_policy" "main" {
  for_each = local.tokens

  repository     = local.repo
  environment    = github_repository_environment.each[each.key].environment
  branch_pattern = "main"
}

resource "github_repository_environment_deployment_policy" "stable" {
  repository     = local.repo
  environment    = github_repository_environment.each["production"].environment
  branch_pattern = "stable"
}

resource "github_actions_environment_secret" "each" {
  for_each = local.secrets

  repository  = local.repo
  environment = github_repository_environment.each[each.value.env].environment
  secret_name = each.value.name
  value       = each.value.name == "CLOUDFLARE_API_TOKEN" ? cloudflare_account_token.each[each.value.env].value : local.shared[each.value.name]
}
