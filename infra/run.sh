#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'HELP'
Usage: infra/run.sh plan|apply

Runs tofu in CI and prints only what changes: each resource, its action,
the change counts and the first line of each error. All can read the
CI output of this repo, so it shows no value or ID.

  plan   writes infra/tfplan and sets changes=true or changes=false
  apply  applies infra/tfplan
HELP
}

summary="${GITHUB_STEP_SUMMARY:-/dev/null}"
output="${GITHUB_OUTPUT:-/dev/null}"

show() {
  jq -r '
    if .type == "planned_change" or .type == "resource_drift" then "\(.type): \(.change.resource.addr) \(.change.action)"
    elif .type == "apply_complete" then "done: \(.hook.resource.addr) \(.hook.action)"
    elif .type == "change_summary" then .["@message"]
    elif .type == "diagnostic" then "\(.diagnostic.severity): \(.diagnostic.summary) \(.diagnostic.address // "")"
    else empty end' "$1" | tee -a "${summary}"
}

mode="${1:-}"
case "${mode}" in
  plan | apply) ;;
  *)
    usage
    exit 2
    ;;
esac

cd "$(dirname "$0")"
log="$(mktemp)"
trap 'rm -f "${log}"' EXIT

tofu init -input=false -no-color >/dev/null

code=0
if [[ "${mode}" == plan ]]; then
  tofu plan -input=false -no-color -json -detailed-exitcode -out=tfplan >"${log}" || code=$?
else
  tofu apply -input=false -no-color -json tfplan >"${log}" || code=$?
fi
show "${log}"

case "${mode}:${code}" in
  plan:0) echo "changes=false" >>"${output}" ;;
  plan:2) echo "changes=true" >>"${output}" ;;
  *:0) ;;
  *) exit 1 ;;
esac
