locals {
  repo = "jargonlint"

  checks = ["Commit lint", "Lint", "Tests"]

  github_actions_app = 15368

  environments = toset(["production", "release", "infra", "infra-plan"])

  actions = [
    "Swatinem/rust-cache@*",
    "cargo-bins/cargo-binstall@*",
    "lycheeverse/lychee-action@*",
    "opentofu/setup-opentofu@*",
    "release-plz/*",
    "taiki-e/install-action@*",
    "terraform-linters/setup-tflint@*",
  ]

  code_scanning = jsonencode({
    state       = "configured"
    query_suite = "default"
    languages   = ["actions", "rust"]
  })
}

import {
  to = github_repository.jargonlint
  id = "jargonlint"
}

import {
  to = github_repository_ruleset.main
  id = "jargonlint:28435911"
}

import {
  to = github_repository_ruleset.stable
  id = "jargonlint:28437935"
}

import {
  for_each = toset(["release", "infra", "infra-plan"])
  to       = github_repository_environment.each[each.key]
  id       = "jargonlint:${each.key}"
}

import {
  to = github_repository_environment_deployment_policy.main["release"]
  id = "jargonlint:release:68856520"
}

resource "github_repository" "jargonlint" {
  name       = local.repo
  visibility = "public"

  has_issues      = true
  has_projects    = false
  has_wiki        = false
  has_discussions = false

  allow_merge_commit          = true
  allow_squash_merge          = true
  allow_rebase_merge          = true
  allow_auto_merge            = false
  allow_update_branch         = false
  delete_branch_on_merge      = true
  web_commit_signoff_required = false
  merge_commit_title          = "MERGE_MESSAGE"
  merge_commit_message        = "PR_TITLE"
  squash_merge_commit_title   = "PR_TITLE"
  squash_merge_commit_message = "BLANK"

  archive_on_destroy = true

  security_and_analysis {
    secret_scanning {
      status = "enabled"
    }
    secret_scanning_push_protection {
      status = "enabled"
    }
    secret_scanning_ai_detection {
      status = "enabled"
    }
    secret_scanning_non_provider_patterns {
      status = "enabled"
    }
  }

  lifecycle {
    prevent_destroy = true
    ignore_changes  = [description, homepage_url, topics, vulnerability_alerts]
  }
}

resource "github_repository_vulnerability_alerts" "jargonlint" {
  repository = github_repository.jargonlint.name
  enabled    = true
}

resource "github_repository_dependabot_security_updates" "jargonlint" {
  repository = github_repository.jargonlint.name
  enabled    = false

  depends_on = [github_repository_vulnerability_alerts.jargonlint]
}

resource "github_repository_ruleset" "main" {
  repository  = github_repository.jargonlint.name
  name        = "protect-main"
  target      = "branch"
  enforcement = "active"

  conditions {
    ref_name {
      include = ["~DEFAULT_BRANCH"]
      exclude = []
    }
  }

  rules {
    deletion                = true
    non_fast_forward        = true
    required_linear_history = true
    required_signatures     = true

    required_status_checks {
      strict_required_status_checks_policy = true

      dynamic "required_check" {
        for_each = local.checks
        content {
          context        = required_check.value
          integration_id = local.github_actions_app
        }
      }
    }
  }

  lifecycle {
    prevent_destroy = true
  }
}

resource "github_repository_ruleset" "stable" {
  repository  = github_repository.jargonlint.name
  name        = "protect-stable"
  target      = "branch"
  enforcement = "active"

  conditions {
    ref_name {
      include = ["refs/heads/stable"]
      exclude = []
    }
  }

  rules {
    deletion                = true
    non_fast_forward        = true
    update                  = true
    required_linear_history = true
    required_signatures     = true
  }

  lifecycle {
    prevent_destroy = true
  }
}

resource "github_repository_ruleset" "tags" {
  repository  = github_repository.jargonlint.name
  name        = "protect-tags"
  target      = "tag"
  enforcement = "active"

  conditions {
    ref_name {
      include = ["refs/tags/v*"]
      exclude = []
    }
  }

  rules {
    deletion         = true
    non_fast_forward = true
    update           = true
  }

  lifecycle {
    prevent_destroy = true
  }
}

resource "github_repository_environment" "each" {
  for_each = local.environments

  repository          = github_repository.jargonlint.name
  environment         = each.key
  can_admins_bypass   = false
  prevent_self_review = false

  deployment_branch_policy {
    protected_branches     = false
    custom_branch_policies = true
  }

  lifecycle {
    ignore_changes = [reviewers]
  }
}

resource "github_repository_environment_deployment_policy" "main" {
  for_each = local.environments

  repository     = github_repository.jargonlint.name
  environment    = github_repository_environment.each[each.key].environment
  branch_pattern = each.key == "production" ? "stable" : "main"
}

resource "github_repository_environment_deployment_policy" "site_by_hand" {
  repository     = github_repository.jargonlint.name
  environment    = github_repository_environment.each["production"].environment
  branch_pattern = "main"
}

resource "github_actions_repository_permissions" "jargonlint" {
  repository           = github_repository.jargonlint.name
  enabled              = true
  allowed_actions      = "selected"
  sha_pinning_required = true

  allowed_actions_config {
    github_owned_allowed = true
    verified_allowed     = false
    patterns_allowed     = local.actions
  }
}

resource "github_workflow_repository_permissions" "jargonlint" {
  repository                       = github_repository.jargonlint.name
  default_workflow_permissions     = "read"
  can_approve_pull_request_reviews = false
}

resource "terraform_data" "private_reports" {
  triggers_replace = github_repository.jargonlint.name

  provisioner "local-exec" {
    interpreter = ["bash", "-c"]
    command     = "gh api -X PUT repos/muvastco/${self.triggers_replace}/private-vulnerability-reporting --silent"
  }
}

resource "terraform_data" "code_scanning" {
  triggers_replace = local.code_scanning

  provisioner "local-exec" {
    interpreter = ["bash", "-c"]
    command     = "gh api -X PATCH repos/muvastco/${local.repo}/code-scanning/default-setup --input - --silent <<<'${self.triggers_replace}'"
  }
}
