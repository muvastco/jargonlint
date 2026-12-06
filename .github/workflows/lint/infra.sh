#!/usr/bin/env bash
set -uo pipefail
top="$(git rev-parse --show-toplevel)" || exit 2
cd "${top}" || exit 2

crates=$(sed -n '/^\[dependencies\]/,/^\[/{s/^\([A-Za-z0-9_-]*\)\s*=.*/\1/p}' Cargo.toml | tr '-' '_' | paste -sd '|')
status=0
if [[ -n ${crates} ]]; then
    path="(^|[^:[:alnum:]_])(${crates})::"
    git grep -nE "${path}" -- 'src/*.rs' ':!src/infra/' && status=1
    for crate in ${crates//|/ }; do
        mapfile -t files < <(git grep -lE "(^|[^:[:alnum:]_])${crate}::" -- 'src/infra/*.rs' || true)
        ((${#files[@]} > 1)) || continue
        mapfile -t jobs < <(basename -a -s .rs "${files[@]}" | sed 's/.*_//' | sort -u || true)
        if ((${#jobs[@]} > 1)); then
            echo "infra: ${crate} is named in files with more than one job: ${files[*]}" >&2
            status=1
        fi
    done
fi
std="(^|[^:[:alnum:]_])(std|core|alloc)::"
git grep -nE "${std}" -- 'src/*.rs' ':!src/infra/' ':!src/models/' && status=1
git grep -nE "${std}" -- 'src/models/*.rs' | grep -vE '^[^:]+:[0-9]+:use ' && status=1
if git grep -nwE 'String' -- '*.rs' ':!src/infra/' ':!src/infra/str.rs' ':!src/infra/str_buf.rs'; then
    echo "infra: use Str or StrBuf; String is only for the Str and StrBuf types" >&2
    status=1
fi
((status == 0)) || echo "infra: outside crates, std, core and alloc go in src/infra/<job>.rs, named for the job and not the crate, and each crate stays in files of one job (one file, or files that share a _job suffix); src/models may import std, core and alloc but no outside crate" >&2
exit "${status}"
