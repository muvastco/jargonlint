#!/usr/bin/env bash
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cp -R "${here}/../fixtures/repo/." .
if [[ "${1:-}" == "fresh" ]]; then
  rm -f jargonlint.toml
fi
if [[ "${1:-}" == "forms" ]]; then
  cp -R "${here}/../fixtures/forms/." .
fi
git init -q .
git add -A
git -c user.name=fixture -c user.email=fixture@example.com commit -qm "fixture"
