locals {
  zone = "jargonlint.com"

  deploy_rights = "Workers Scripts Write"

  issuers = ["letsencrypt.org", "pki.goog", "ssl.com", "sectigo.com"]

  zone_settings = {
    "0rtt"                   = "off"
    always_use_https         = "on"
    automatic_https_rewrites = "on"
    email_obfuscation        = "off"
    min_tls_version          = "1.2"
    rocket_loader            = "off"
    ssl                      = "strict"
    tls_1_3                  = "on"
  }

  no_mail = {
    spf   = { name = local.zone, content = "\"v=spf1 -all\"" }
    dmarc = { name = "_dmarc.${local.zone}", content = "\"v=DMARC1; p=reject; sp=reject; adkim=s; aspf=s\"" }
    dkim  = { name = "*._domainkey.${local.zone}", content = "\"v=DKIM1; p=\"" }
  }

  caa = merge(
    { for issuer in local.issuers : "issue ${issuer}" => { tag = "issue", value = issuer } },
    { for issuer in local.issuers : "issuewild ${issuer}" => { tag = "issuewild", value = issuer } },
  )
}

data "cloudflare_zone" "site" {
  filter = {
    name = local.zone
  }
}

data "cloudflare_account_api_token_permission_groups_list" "deploy" {
  account_id = var.cloudflare_account_id
  name       = replace(urlencode(local.deploy_rights), "+", "%20")
}

resource "time_rotating" "deploy" {
  rotation_days = 90
}

resource "cloudflare_account_token" "deploy" {
  account_id = var.cloudflare_account_id
  name       = "jargonlint-site-deploy"
  expires_on = timeadd(time_rotating.deploy.rotation_rfc3339, "720h")

  policies = [{
    effect = "allow"
    permission_groups = [{
      id = one([for group in data.cloudflare_account_api_token_permission_groups_list.deploy.result : group.id if group.name == local.deploy_rights])
    }]
    resources = jsonencode({
      "com.cloudflare.api.account.${var.cloudflare_account_id}" = "*"
    })
  }]

  lifecycle {
    replace_triggered_by = [time_rotating.deploy]
  }
}

resource "github_actions_environment_secret" "deploy_token" {
  repository  = github_repository.jargonlint.name
  environment = github_repository_environment.each["production"].environment
  secret_name = "CLOUDFLARE_API_TOKEN"
  value       = cloudflare_account_token.deploy.value
}

resource "github_actions_environment_secret" "account_id" {
  repository  = github_repository.jargonlint.name
  environment = github_repository_environment.each["production"].environment
  secret_name = "CLOUDFLARE_ACCOUNT_ID"
  value       = var.cloudflare_account_id
}

resource "cloudflare_worker" "site" {
  account_id = var.cloudflare_account_id
  name       = "jargonlint-site"

  subdomain = {
    enabled          = false
    previews_enabled = false
  }

  lifecycle {
    prevent_destroy = true
  }
}

resource "cloudflare_workers_custom_domain" "root" {
  account_id = var.cloudflare_account_id
  zone_id    = data.cloudflare_zone.site.zone_id
  hostname   = local.zone
  service    = cloudflare_worker.site.name
}

resource "cloudflare_dns_record" "www" {
  zone_id = data.cloudflare_zone.site.zone_id
  name    = "www.${local.zone}"
  type    = "AAAA"
  content = "100::"
  proxied = true
  ttl     = 1
}

resource "cloudflare_dns_record" "null_mx" {
  zone_id  = data.cloudflare_zone.site.zone_id
  name     = local.zone
  type     = "MX"
  content  = "."
  priority = 0
  ttl      = 3600
}

resource "cloudflare_dns_record" "no_mail" {
  for_each = local.no_mail

  zone_id = data.cloudflare_zone.site.zone_id
  name    = each.value.name
  type    = "TXT"
  content = each.value.content
  ttl     = 3600
}

resource "cloudflare_dns_record" "caa" {
  for_each = local.caa

  zone_id = data.cloudflare_zone.site.zone_id
  name    = local.zone
  type    = "CAA"
  ttl     = 3600

  data = {
    flags = 0
    tag   = each.value.tag
    value = each.value.value
  }
}

resource "cloudflare_zone_dnssec" "site" {
  zone_id = data.cloudflare_zone.site.zone_id
  status  = "active"

  lifecycle {
    prevent_destroy = true
  }
}

resource "cloudflare_ruleset" "www" {
  zone_id = data.cloudflare_zone.site.zone_id
  name    = "www to root"
  kind    = "zone"
  phase   = "http_request_dynamic_redirect"

  rules = [{
    description = "Send www to the root"
    expression  = "(http.host eq \"www.${local.zone}\")"
    action      = "redirect"
    enabled     = true
    action_parameters = {
      from_value = {
        status_code           = 301
        preserve_query_string = true
        target_url = {
          expression = "concat(\"https://${local.zone}\", http.request.uri.path)"
        }
      }
    }
  }]
}

resource "cloudflare_zone_setting" "each" {
  for_each = local.zone_settings

  zone_id    = data.cloudflare_zone.site.zone_id
  setting_id = each.key
  value      = each.value
}

resource "cloudflare_bot_management" "site" {
  zone_id               = data.cloudflare_zone.site.zone_id
  fight_mode            = false
  enable_js             = false
  ai_bots_protection    = "disabled"
  is_robots_txt_managed = false
}
