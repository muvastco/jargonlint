#!/usr/bin/env bash

help_text() {
  cat <<'EOF2'
Sets up, by hand and once, what tofu in infra/ can not make on its own.
Run it: just tofu-setup

  1. Runs cf auth login, unless CLOUDFLARE_API_TOKEN
     is set. If that login can not make tokens or R2 buckets, make one token
     by hand with Account API Tokens Write and R2 Write, set it as
     CLOUDFLARE_API_TOKEN, run this again, and delete that token at the end.
  2. Sets up the infra and infra-plan environments, where you must say yes
     to each infra run. No branch can use them until tofu sets the main rule.
  3. Sets up the jargonlint-infra GitHub App from infra/github-app.json. You
     say yes to it on GitHub, paste the code from the page it opens next,
     and install it on muvastco/jargonlint and no other repo.
  4. Sets up the private R2 bucket jargonlint-tofu-state, and an R2 token that
     can only read and write that bucket.
  5. Sets up the infra token tofu runs with, for 365 days, with the rights in
     INFRA_ON_ACCOUNT and INFRA_ON_ZONE below. Tofu does not own this token,
     so a bad plan can not lock tofu out.
  6. Sets up the key for the state file. Keep the copy it shows you:
     without it no one can read the state.
  7. Runs the first tofu apply with your gh login. Each change after that
     runs in the Infra workflow.

Each secret is sent from a shell variable to gh secret set, in both
environments. None is written to a file or shown, but the state key.
If a step fails, run this again: it keeps the app and the bucket, but
delete in Cloudflare each token from the failed run.

  just tofu-setup rotate

sets up a new value for the infra token and sets it in both environments.

Needs gh with the login of a repo owner, jq, openssl, npx and tofu.
EOF2
}
set -euo pipefail
top="$(git rev-parse --show-toplevel)"
cd "${top}"

REPO=muvastco/jargonlint
OWNER=muvastco
ZONE=jargonlint.com
BUCKET=jargonlint-tofu-state
INFRA=jargonlint-infra
ENVIRONMENTS=(infra infra-plan)
INFRA_ON_ACCOUNT=("Account API Tokens Write" "Workers Scripts Write")
INFRA_ON_ZONE=(
  "Zone Read" "Zone Settings Write" "DNS Write" "Workers Routes Write"
  "Dynamic URL Redirects Write" "Bot Management Write"
)
STATE_GROUPS=("Workers R2 Storage Bucket Item Write")

cf() { npx --yes cf@1.0.0-rc.9 "$@"; }

die() {
  echo "tofu-setup: $*" >&2
  exit 1
}

first() { jq -r --arg key "$1" --arg is "$2" --arg want "$3" '[.. | objects | select(.[$is]? == $want) | .[$key]][0] // empty'; }

group() {
  local name list id
  name="$(jq -rn --arg name "$1" '$name | @uri')"
  list="$(cf accounts tokens permission-groups list --name "${name}")"
  id="$(first id name "$1" <<<"${list}")"
  [[ -n "${id}" ]] || die "no permission group named $1; see cf accounts tokens permission-groups list"
  echo "${id}"
}

groups() {
  local ids=()
  for name in "$@"; do
    ids+=("$(group "${name}")")
  done
  printf '%s\n' "${ids[@]}" | jq -R '{id: .}' | jq -s .
}

days_out() { jq -rn 'now + 365 * 86400 | todate'; }

put_secret() {
  local name="$1" value="$2"
  for env in "${ENVIRONMENTS[@]}"; do
    printf '%s' "${value}" | gh secret set "${name}" --env "${env}" --repo "${REPO}"
  done
}

make_token() {
  local name="$1" policies="$2" until out
  until="$(days_out)"
  out="$(jq -n --arg name "${name}" --arg until "${until}" --argjson policies "${policies}" \
    '{name: $name, expires_on: $until, policies: $policies}')"
  cf accounts tokens create --body "${out}"
}

pick_value() { jq -er '[.. | objects | select(has("value")) | .value][0]'; }

rotate() {
  local list id value
  list="$(cf accounts tokens list)"
  id="$(first id name "${INFRA}" <<<"${list}")"
  [[ -n "${id}" ]] || die "no token named ${INFRA}"
  value="$(cf accounts tokens roll "${id}" | jq -er 'if type == "string" then . else .result end')"
  put_secret CLOUDFLARE_API_TOKEN "${value}"
  echo "tofu-setup: ${INFRA} has a new value in each infra environment"
}

github_app() {
  local dir form code app client_id pem slug
  if gh secret list --env infra --repo "${REPO}" --json name --jq '.[].name' | grep -qx INFRA_APP_CLIENT_ID; then
    return
  fi
  dir="$(mktemp -d)"
  form="${dir}/app.html"
  jq -rn --rawfile manifest infra/github-app.json --arg owner "${OWNER}" '
    "<form method=post action=\"https://github.com/organizations/\($owner)/settings/apps/new\">"
    + "<input type=hidden name=manifest value=\"\($manifest | @html)\">"
    + "<button>Make the jargonlint-infra app</button></form>"' >"${form}"
  echo "Open file://${form} in a browser, use the button, then say yes to the app."
  read -rp "Paste the code from the page it opens next (?code=...): " code
  rm -rf "${dir}"
  app="$(gh api -X POST "app-manifests/${code}/conversions")"
  client_id="$(jq -er .client_id <<<"${app}")"
  pem="$(jq -er .pem <<<"${app}")"
  slug="$(jq -er .slug <<<"${app}")"
  put_secret INFRA_APP_CLIENT_ID "${client_id}"
  put_secret INFRA_APP_PRIVATE_KEY "${pem}"
  echo "Install it on ${REPO} and no other repo: https://github.com/apps/${slug}/installations/new"
  read -rp "Type ok once it is in place: "
}

environments() {
  local me
  me="$(gh api user --jq .id)"
  for env in "${ENVIRONMENTS[@]}"; do
    jq -n --arg env "${env}" --argjson me "${me}" '{
      deployment_branch_policy: {protected_branches: false, custom_branch_policies: true},
      reviewers: (if $env == "infra" then [{type: "User", id: $me}] else [] end)
    }' | gh api -X PUT "repos/${REPO}/environments/${env}" --input - >/dev/null
  done
}

case "${1:-}" in
  -h | --help)
    help_text
    exit 0
    ;;
  rotate)
    rotate
    exit 0
    ;;
  "") ;;
  *) die "unknown arg: $1" ;;
esac

for tool in gh jq openssl npx tofu; do
  command -v "${tool}" >/dev/null || die "needs ${tool} on PATH"
done
export CF_SEND_TELEMETRY=false
if [[ -z "${CLOUDFLARE_ACCOUNT_ID:-}" ]]; then
  read -rsp "Cloudflare account ID: " CLOUDFLARE_ACCOUNT_ID
  echo
fi
export CLOUDFLARE_ACCOUNT_ID
[[ -n "${CLOUDFLARE_API_TOKEN:-}" ]] || cf auth login

account="com.cloudflare.api.account.${CLOUDFLARE_ACCOUNT_ID}"
zones="$(cf zones list --name "${ZONE}")"
zone_id="$(first id name "${ZONE}" <<<"${zones}")"
[[ -n "${zone_id}" ]] || die "no zone ${ZONE}"
zone="com.cloudflare.api.account.zone.${zone_id}"
bucket="com.cloudflare.edge.r2.bucket.${CLOUDFLARE_ACCOUNT_ID}_default_${BUCKET}"

environments
github_app

buckets="$(cf r2 buckets list)"
known="$(first name name "${BUCKET}" <<<"${buckets}")"
[[ -n "${known}" ]] || cf r2 buckets create --name "${BUCKET}" --location-hint oc >/dev/null
state_rights="$(groups "${STATE_GROUPS[@]}")"
state_policy="$(jq -n --arg bucket "${bucket}" --argjson rights "${state_rights}" \
  '[{effect: "allow", permission_groups: $rights, resources: {($bucket): "*"}}]')"
state_token="$(make_token "${BUCKET}" "${state_policy}")"
state_key_id="$(first id name "${BUCKET}" <<<"${state_token}")"
[[ -n "${state_key_id}" ]] || die "no id for the ${BUCKET} token"
state_value="$(pick_value <<<"${state_token}")"
state_secret="$(printf '%s' "${state_value}" | openssl dgst -sha256 -r | cut -d' ' -f1)"
put_secret R2_ACCESS_KEY_ID "${state_key_id}"
put_secret R2_SECRET_ACCESS_KEY "${state_secret}"

on_account="$(groups "${INFRA_ON_ACCOUNT[@]}")"
on_zone="$(groups "${INFRA_ON_ZONE[@]}")"
infra_policy="$(jq -n --arg account "${account}" --arg zone "${zone}" \
  --argjson on_account "${on_account}" --argjson on_zone "${on_zone}" '[
    {effect: "allow", permission_groups: $on_account, resources: {($account): "*"}},
    {effect: "allow", permission_groups: $on_zone, resources: {($zone): "*"}}
  ]')"
infra_out="$(make_token "${INFRA}" "${infra_policy}")"
infra_token="$(pick_value <<<"${infra_out}")"
put_secret CLOUDFLARE_API_TOKEN "${infra_token}"
put_secret CLOUDFLARE_ACCOUNT_ID "${CLOUDFLARE_ACCOUNT_ID}"

state_key="$(openssl rand -base64 32)"
put_secret TF_VAR_STATE_KEY "${state_key}"
echo "Keep this state key now, in a place of your own. You will not see it again:"
echo "  ${state_key}"
read -rp "Type ok once it is kept: "
clear

gh_token="$(gh auth token)"
AWS_ACCESS_KEY_ID="${state_key_id}" AWS_SECRET_ACCESS_KEY="${state_secret}" \
  AWS_ENDPOINT_URL_S3="https://${CLOUDFLARE_ACCOUNT_ID}.r2.cloudflarestorage.com" \
  CLOUDFLARE_API_TOKEN="${infra_token}" GITHUB_TOKEN="${gh_token}" \
  TF_VAR_state_key="${state_key}" TF_VAR_cloudflare_account_id="${CLOUDFLARE_ACCOUNT_ID}" \
  bash -c 'tofu -chdir=infra init -input=false && tofu -chdir=infra apply'
