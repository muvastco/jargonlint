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
  3. Sets up two GitHub Apps: jargonlint-infra from infra/github-app.json
     for infra, and jargonlint-infra-read from infra/github-app-read.json,
     which can only read, for infra-plan. For each you say yes to it on
     GitHub, paste the code from the page it opens next, and install it on
     muvastco/jargonlint and no other repo.
  4. Sets up the private R2 bucket jargonlint-tofu-state, and an R2 token that
     can only read and write that bucket.
  5. Sets up two tokens for tofu, each for 365 days. jargonlint-infra has
     the rights in INFRA_ON_ACCOUNT and INFRA_ON_ZONE below and is set in infra.
     jargonlint-infra-read has the rights in READ_ON_ACCOUNT and READ_ON_ZONE
     and is set in infra-plan, so a plan can not make a change. Tofu does not
     own the two tokens, so a bad plan can not lock tofu out.
  6. Sets up the key for the state file. Keep the copy it shows you:
     without it no one can read the state. If infra already has a key,
     you paste your copy instead, so tofu can still read the state.
  7. Runs the first tofu apply with your gh login. Each change after that
     runs in the Infra workflow.

Each secret is sent from a shell variable to gh secret set. Both
environments use the same secret names: the app and the Cloudflare token
are the read ones in infra-plan and the write ones in infra. The rest are
the same in both. infra-plan can still read the state, and with it the
deploy token, but it runs only code on main. None is written to a
file or shown, but the state key.
If a step fails, run this again: it keeps the app, the bucket and the
state key, and it will delete the tokens of the run before.

  just tofu-setup rotate

sets up the R2 token and the two tofu tokens again, each for 365 days,
sets them in their environments and will delete the old ones. Run it
before 365 days are up, or the Infra workflow will fail.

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
READ=jargonlint-infra-read
ENVIRONMENTS=(infra infra-plan)
INFRA_ON_ACCOUNT=("Account API Tokens Write" "Workers Scripts Write")
INFRA_ON_ZONE=(
  "Zone Read" "Zone Settings Write" "DNS Write" "Workers Routes Write"
  "Dynamic URL Redirects Write" "Bot Management Write"
)
READ_ON_ACCOUNT=("Account API Tokens Read" "Workers Scripts Read")
READ_ON_ZONE=(
  "Zone Read" "Zone Settings Read" "DNS Read" "Workers Routes Read"
  "Dynamic URL Redirects Read" "Bot Management Read"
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

secret_names() { gh secret list --env "$1" --repo "${REPO}" --json name --jq '.[].name'; }

put_secret() {
  local name="$1" value="$2" where=("${@:3}")
  ((${#where[@]})) || where=("${ENVIRONMENTS[@]}")
  for env in "${where[@]}"; do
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

infra_token() {
  local policy
  policy="$(jq -n --arg account "${account}" --arg zone "${zone}" \
    --argjson on_account "$2" --argjson on_zone "$3" '[
      {effect: "allow", permission_groups: $on_account, resources: {($account): "*"}},
      {effect: "allow", permission_groups: $on_zone, resources: {($zone): "*"}}
    ]')"
  make_token "$1" "${policy}"
}

token_ids() {
  cf accounts tokens list | jq -r --arg state "${BUCKET}" --arg infra "${INFRA}" --arg read "${READ}" \
    '.. | objects | select(.name? == $state or .name? == $infra or .name? == $read) | .id // empty'
}

github_app() {
  local manifest="$1" env="$2" dir form code app client_id pem slug known
  known="$(secret_names "${env}")"
  grep -qx INFRA_APP_CLIENT_ID <<<"${known}" && return
  dir="$(mktemp -d)"
  form="${dir}/app.html"
  jq -rn --rawfile manifest "${manifest}" --arg owner "${OWNER}" '
    "<form method=post action=\"https://github.com/organizations/\($owner)/settings/apps/new\">"
    + "<input type=hidden name=manifest value=\"\($manifest | @html)\">"
    + "<button>Make the \($manifest | fromjson | .name) app</button></form>"' >"${form}"
  echo "Open file://${form} in a browser, use the button, then say yes to the app."
  read -rp "Paste the code from the page it opens next (?code=...): " code
  rm -rf "${dir}"
  app="$(gh api -X POST "app-manifests/${code}/conversions")"
  client_id="$(jq -er .client_id <<<"${app}")"
  pem="$(jq -er .pem <<<"${app}")"
  slug="$(jq -er .slug <<<"${app}")"
  put_secret INFRA_APP_CLIENT_ID "${client_id}" "${env}"
  put_secret INFRA_APP_PRIVATE_KEY "${pem}" "${env}"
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
  rotate | "") ;;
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
state_rights="$(groups "${STATE_GROUPS[@]}")"
write_account="$(groups "${INFRA_ON_ACCOUNT[@]}")"
write_zone="$(groups "${INFRA_ON_ZONE[@]}")"
read_account="$(groups "${READ_ON_ACCOUNT[@]}")"
read_zone="$(groups "${READ_ON_ZONE[@]}")"
old_tokens="$(token_ids)"

if [[ "${1:-}" != rotate ]]; then
  environments
  github_app infra/github-app.json infra
  github_app infra/github-app-read.json infra-plan

  buckets="$(cf r2 buckets list)"
  known="$(first name name "${BUCKET}" <<<"${buckets}")"
  [[ -n "${known}" ]] || cf r2 buckets create --name "${BUCKET}" --location-hint oc >/dev/null
fi
state_policy="$(jq -n --arg bucket "${bucket}" --argjson rights "${state_rights}" \
  '[{effect: "allow", permission_groups: $rights, resources: {($bucket): "*"}}]')"
state_token="$(make_token "${BUCKET}" "${state_policy}")"
state_key_id="$(first id name "${BUCKET}" <<<"${state_token}")"
[[ -n "${state_key_id}" ]] || die "no id for the ${BUCKET} token"
state_value="$(pick_value <<<"${state_token}")"
state_secret="$(printf '%s' "${state_value}" | openssl dgst -sha256 -r | cut -d' ' -f1)"
put_secret R2_ACCESS_KEY_ID "${state_key_id}"
put_secret R2_SECRET_ACCESS_KEY "${state_secret}"

infra_out="$(infra_token "${INFRA}" "${write_account}" "${write_zone}")"
infra_token="$(pick_value <<<"${infra_out}")"
put_secret CLOUDFLARE_API_TOKEN "${infra_token}" infra
read_out="$(infra_token "${READ}" "${read_account}" "${read_zone}")"
read_token="$(pick_value <<<"${read_out}")"
put_secret CLOUDFLARE_API_TOKEN "${read_token}" infra-plan
put_secret CLOUDFLARE_ACCOUNT_ID "${CLOUDFLARE_ACCOUNT_ID}"
while read -r id; do
  [[ -z "${id}" ]] || cf accounts tokens delete "${id}" >/dev/null
done <<<"${old_tokens}"
if [[ "${1:-}" == rotate ]]; then
  echo "tofu-setup: the R2 and tofu tokens are new for 365 days, the old ones are gone"
  exit 0
fi

infra_secrets="$(secret_names infra)"
if grep -qx TF_VAR_STATE_KEY <<<"${infra_secrets}"; then
  read -rsp "The state key you kept: " state_key
  echo
  [[ -n "${state_key}" ]] || die "the state key is empty"
else
  state_key="$(openssl rand -base64 32)"
  put_secret TF_VAR_STATE_KEY "${state_key}"
  echo "Keep this state key now, in a place of your own. You will not see it again:"
  echo "  ${state_key}"
  read -rp "Type ok once it is kept: "
  clear
fi

gh_token="$(gh auth token)"
AWS_ACCESS_KEY_ID="${state_key_id}" AWS_SECRET_ACCESS_KEY="${state_secret}" \
  AWS_ENDPOINT_URL_S3="https://${CLOUDFLARE_ACCOUNT_ID}.r2.cloudflarestorage.com" \
  CLOUDFLARE_API_TOKEN="${infra_token}" GITHUB_TOKEN="${gh_token}" \
  TF_VAR_state_key="${state_key}" TF_VAR_cloudflare_account_id="${CLOUDFLARE_ACCOUNT_ID}" \
  bash -c 'tofu -chdir=infra init -input=false && tofu -chdir=infra apply'
