#!/usr/bin/env bash

help_text() {
  cat <<'EOF'
Runs tests/properties.rs with many cases, split into one part per CPU.
Each part runs its share of the cases, so each CPU is used.

Run: just fuzz [CASES] [JOBS] [FILTER]
  CASES   total cases for each property (default 20000)
  JOBS    parts to run at once (default: each CPU)
  FILTER  only the tests with this text in the name

Exits 1 when a part fails, 2 when the tests fail to build.
EOF
}
set -uo pipefail
top="$(git rev-parse --show-toplevel)" || exit 2
cd "${top}" || exit 2

if [[ "${1:-}" == -h || "${1:-}" == --help ]]; then
  help_text
  exit 0
fi

CASES="${1:-20000}"
JOBS="${2:-$(nproc)}"
FILTER="${3:-}"
[[ "${CASES}" =~ ^[1-9][0-9]*$ && "${JOBS}" =~ ^[1-9][0-9]*$ ]] || {
  echo "fuzz: CASES and JOBS must be whole numbers above 0" >&2
  exit 2
}

cargo test --locked --profile ci --test properties --no-run || exit 2
export PROPTEST_CASES=$(((CASES + JOBS - 1) / JOBS))
for _ in $(seq "${JOBS}"); do
  cargo test -q --locked --profile ci --test properties -- --test-threads 1 ${FILTER:+"${FILTER}"} &
done
failed=0
for part in $(jobs -p); do
  wait "${part}" || failed=1
done
exit "${failed}"
