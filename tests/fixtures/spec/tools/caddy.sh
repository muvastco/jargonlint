#!/usr/bin/env bash
set -euo pipefail
root=$(pwd)
cache="${HOME}/.cache/jargonlint-spec/caddy"
if [ ! -d "${cache}/.git" ]; then
    mkdir -p "${cache}"
    git -C "${cache}" init --quiet
    git -C "${cache}" remote add origin https://github.com/caddyserver/caddy
    git -C "${cache}" fetch --quiet --depth 1 origin 23ef0d1
    git -C "${cache}" checkout --quiet FETCH_HEAD
fi
package="${cache}/caddyconfig/caddyfile"
cp "${root}/tests/fixtures/spec/tools/caddy.go" "${package}/spec_dump_test.go"
printf '%s\n%s\n' "${root}/tests/fixtures/syntax/caddy/*.caddy" "${root}/tests/fixtures/spec/sources/caddy.toml" > "${package}/spec_args.txt"
mkdir -p "${root}/tests/fixtures/spec/sources"
(cd "${package}" && go test -count=1 -run TestSpecDump .)
