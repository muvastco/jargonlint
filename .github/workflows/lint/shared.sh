#!/usr/bin/env bash
set -uo pipefail
top="$(git rev-parse --show-toplevel)" || exit 2
cd "${top}" || exit 2

crates=$(sed -n '/^\[dependencies\]/,/^\[/{s/^\([A-Za-z0-9_-]*\)\s*=.*/\1/p}' Cargo.toml | tr '-' '_' | paste -sd '|')
status=0
if [[ -n ${crates} ]]; then
    path="(^|[^:[:alnum:]_])(${crates})::"
    git grep -nE "${path}" -- 'src/*.rs' ':!src/shared/' && status=1
    for crate in ${crates//|/ }; do
        mapfile -t files < <(git grep -lE "(^|[^:[:alnum:]_])${crate}::" -- 'src/shared/*.rs' || true)
        ((${#files[@]} > 1)) || continue
        mapfile -t jobs < <(basename -a -s .rs "${files[@]}" | sed 's/.*_//' | sort -u || true)
        if ((${#jobs[@]} > 1)); then
            echo "shared: ${crate} is named in files with more than one job: ${files[*]}" >&2
            status=1
        fi
    done
fi
std="(^|[^:[:alnum:]_])(std|core|alloc)::"
git grep -nE "${std}" -- 'src/*.rs' ':!src/shared/' ':!src/model/' && status=1
git grep -nE "${std}" -- 'src/model/*.rs' | grep -vE '^[^:]+:[0-9]+:use ' && status=1
if git grep -nwE 'String' -- '*.rs' ':!src/shared/' ':!src/shared/str.rs' ':!src/shared/str_buf.rs'; then
    echo "shared: use Str or StrBuf; String is only for the Str and StrBuf types" >&2
    status=1
fi
((status == 0)) || echo "shared: outside crates, std, core and alloc go in src/shared/<job>.rs, named for the job and not the crate, and each crate stays in files of one job (one file, or files that share a _job suffix); src/model may import std, core and alloc but no outside crate" >&2
exit "${status}"
