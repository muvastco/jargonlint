#!/usr/bin/env bash
set -uo pipefail
top="$(git rev-parse --show-toplevel)" || exit 2
cd "${top}" || exit 2

declare -A allowed=(
    [domain]='domain|model'
    [infra]='infra|model'
    [model]='model|infra'
    [repo]='repo|infra|model'
    [service]='service|infra|domain|model|repo'
    [controller]='controller|infra|service|model'
)
status=0
git grep -nE 'crate::(\{|[A-Z])|super::super::' -- 'src/*.rs' ':!src/lib.rs' ':!src/main.rs' && status=1
for layer in "${!allowed[@]}"; do
    git grep -noE 'crate::[a-z_]+' -- "src/${layer}/" | grep -vE ":crate::(${allowed[${layer}]})$" && status=1
done
((status == 0)) || echo "layers: name the module in each crate path; domain and infra use model; model uses infra types; repo uses infra and model; service uses infra, domain, model and repo; controller uses infra, service and model" >&2
exit "${status}"
