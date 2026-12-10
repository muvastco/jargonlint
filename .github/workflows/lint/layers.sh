#!/usr/bin/env bash
set -uo pipefail
top="$(git rev-parse --show-toplevel)" || exit 2
cd "${top}" || exit 2

declare -A allowed=(
    [domain]='domain|model'
    [shared]='shared|model'
    [model]='model|shared'
    [repo]='repo|shared|model'
    [service]='service|shared|domain|model|repo'
    [controller]='controller|shared|service|model'
)
status=0
git grep -nE 'crate::(\{|[A-Z])|super::super::' -- 'src/*.rs' ':!src/lib.rs' ':!src/main.rs' && status=1
for layer in "${!allowed[@]}"; do
    git grep -noE 'crate::[a-z_]+' -- "src/${layer}/" | grep -vE ":crate::(${allowed[${layer}]})$" && status=1
done
((status == 0)) || echo "layers: name the module in each crate path; domain and shared use model; model uses shared types; repo uses shared and model; service uses shared, domain, model and repo; controller uses shared, service and model" >&2
exit "${status}"
