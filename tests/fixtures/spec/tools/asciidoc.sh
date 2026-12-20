#!/usr/bin/env bash
set -euo pipefail
cache="${XDG_CACHE_HOME:-$HOME/.cache}/jargonlint-spec/asciidoc"
mkdir -p "$cache" tests/fixtures/spec/sources
[ -d "$cache/node_modules/@asciidoctor/core" ] || npm install --prefix "$cache" @asciidoctor/core@3.0.4 >/dev/null
ASCIIDOCTOR="$cache" node tests/fixtures/spec/tools/asciidoc.js tests/fixtures/syntax/asciidoc tests/fixtures/spec/sources/asciidoc.toml
