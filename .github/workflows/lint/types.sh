#!/usr/bin/env bash
set -uo pipefail
top="$(git rev-parse --show-toplevel)" || exit 2
cd "${top}" || exit 2

decl='^\s*(pub(\([^)]*\))?\s+)?'
layers=(src/repos/ src/services/ src/controllers/)
status=0
git grep -nE "${decl}enum\s" -- src/models/ ':!src/models/enums/' ':!src/models/errors/' ':!src/models/responses/' && status=1
git grep -nE "${decl}struct\s" -- src/models/enums/ src/models/responses/ && status=1
git grep -nE "${decl}(enum\s|struct\s+\w+[^;[:alnum:]_])" -- "${layers[@]}" && status=1
git grep -cE "${decl}(struct|enum)\s" -- src/models/ "${layers[@]}" | grep -v ':1$' && status=1
((status == 0)) || echo "types: enums go in src/models/enums, src/models/errors or src/models/responses, one type per models file; src/repos, src/services and src/controllers may hold one unit struct per file" >&2
exit "${status}"
