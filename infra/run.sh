#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'HELP'
Usage: infra/run.sh plan|apply

Runs tofu in CI and prints only what changes: each resource, its action,
the change counts and the first line of each error. All can read the
CI output of this repo, so it shows no value or ID.

  plan   sets changes=true or changes=false, and hash to the sha256 of
         each resource and its action
  apply  runs the plan again, and applies only if the hash is the same as
         PLAN_HASH, from the plan you let run

Both fail if the plan is to delete or replace more than MAX_GONE resources.
Split that change, or apply it from your own host.
HELP
}

MAX_GONE=5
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
tofu plan -input=false -no-color -json -detailed-exitcode -out=tfplan >"${log}" || code=$?
show "${log}"
[[ "${code}" == 0 || "${code}" == 2 ]] || exit 1

changes="$(jq -r 'select(.type == "planned_change") | "\(.change.resource.addr) \(.change.action)"' "${log}" | sort)"
[[ "${code}" != 2 || -n "${changes}" ]] || {
  echo "::error::tofu has changes, but its JSON shows none."
  exit 1
}
hash="$(printf '%s' "${changes}" | sha256sum | cut -d' ' -f1)"
gone="$(awk '$NF == "delete" || $NF == "replace"' <<<"${changes}" | wc -l)"
if ((gone > MAX_GONE)); then
  echo "::error::The plan is to delete or replace ${gone} resources, more than ${MAX_GONE}. Split the change, or apply it from your own host."
  exit 1
fi

if [[ "${mode}" == plan ]]; then
  [[ "${code}" == 2 ]] && echo "changes=true" >>"${output}" || echo "changes=false" >>"${output}"
  echo "hash=${hash}" >>"${output}"
  exit 0
fi

if [[ "${hash}" != "${PLAN_HASH:-}" ]]; then
  echo "::error::The plan is not the one you let run. Run the workflow again."
  exit 1
fi
code=0
tofu apply -input=false -no-color -json tfplan >"${log}" || code=$?
show "${log}"
((code == 0)) || exit 1
