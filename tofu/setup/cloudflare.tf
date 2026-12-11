locals {
  zone   = "jargonlint.com"
  bucket = "jargonlint-tofu-state"

  tokens = {
    infra = {
      name       = "jargonlint-infra"
      on_account = ["Workers Scripts Write"]
      on_zone    = ["Zone Read", "Zone Settings Write", "DNS Write", "Workers Routes Write", "Dynamic URL Redirects Write", "Bot Management Write"]
    }
    infra-plan = {
      name       = "jargonlint-infra-read"
      on_account = ["Workers Scripts Read"]
      on_zone    = ["Zone Read", "Zone Settings Read", "DNS Read", "Workers Routes Read", "Dynamic URL Redirects Read", "Bot Management Read"]
    }
    production = {
      name       = "jargonlint-site-deploy"
      on_account = ["Workers Scripts Write"]
      on_zone    = []
    }
  }

  state_rights = "Workers R2 Storage Bucket Item Write"

  rights = toset(concat([local.state_rights], flatten([for token in values(local.tokens) : concat(token.on_account, token.on_zone)])))

  right_id = {
    for name, list in data.cloudflare_account_api_token_permission_groups_list.each :
    name => one([for group in list.result : group.id if group.name == name])
  }

  account = "com.cloudflare.api.account.${var.cloudflare_account_id}"
  expires = timeadd(time_rotating.tokens.rotation_rfc3339, "840h")
}

data "cloudflare_zone" "site" {
  filter = {
    name = local.zone
  }
}

data "cloudflare_account_api_token_permission_groups_list" "each" {
  for_each = local.rights

  account_id = var.cloudflare_account_id
  name       = replace(urlencode(each.key), "+", "%20")
}

resource "time_rotating" "tokens" {
  rotation_days = 330
}

resource "cloudflare_account_token" "state" {
  account_id = var.cloudflare_account_id
  name       = local.bucket
  expires_on = local.expires

  policies = [{
    effect            = "allow"
    permission_groups = [{ id = local.right_id[local.state_rights] }]
    resources = jsonencode({
      "com.cloudflare.edge.r2.bucket.${var.cloudflare_account_id}_default_${local.bucket}" = "*"
    })
  }]

  lifecycle {
    replace_triggered_by = [time_rotating.tokens]
  }
}

resource "cloudflare_account_token" "each" {
  for_each = local.tokens

  account_id = var.cloudflare_account_id
  name       = each.value.name
  expires_on = local.expires

  policies = [
    for policy in [
      {
        effect            = "allow"
        permission_groups = [for name in each.value.on_account : { id = local.right_id[name] }]
        resources         = jsonencode({ (local.account) = "*" })
      },
      {
        effect            = "allow"
        permission_groups = [for name in each.value.on_zone : { id = local.right_id[name] }]
        resources         = jsonencode({ "com.cloudflare.api.account.zone.${data.cloudflare_zone.site.zone_id}" = "*" })
      },
    ] : policy if length(policy.permission_groups) > 0
  ]

  lifecycle {
    replace_triggered_by = [time_rotating.tokens]
  }
}
