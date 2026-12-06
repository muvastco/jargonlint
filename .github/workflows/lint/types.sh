#!/usr/bin/env bash
set -uo pipefail
top="$(git rev-parse --show-toplevel)" || exit 2
cd "${top}" || exit 2

decl='^\s*(pub(\([^)]*\))?\s+)?'
layers=(src/repo/ src/service/ src/controller/)
status=0
git grep -nE "${decl}enum\s" -- src/model/ ':!src/model/enums/' ':!src/model/error/' ':!src/model/response/' && status=1
git grep -nE "${decl}struct\s" -- src/model/enums/ src/model/response/ && status=1
git grep -nE "${decl}(enum\s|struct\s+\w+[^;[:alnum:]_])" -- "${layers[@]}" && status=1
git grep -cE "${decl}(struct|enum)\s" -- src/model/ "${layers[@]}" | grep -v ':1$' && status=1
((status == 0)) || echo "types: enums go in src/model/enums, src/model/error or src/model/response, one type per model file; src/repo, src/service and src/controller may hold one unit struct per file" >&2
exit "${status}"
