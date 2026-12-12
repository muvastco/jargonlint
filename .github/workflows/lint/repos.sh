#!/usr/bin/env bash

help_text() {
  cat <<'EOF2'
Fetch the sample repos for tests/properties.rs sample_repos_hold, then run the test.
The repos come from GitHub search, so no repo is named here:
- each line of tests/fixtures/repos.txt is a count and a repo search
- for each parser in assets/defaults.toml.d, a code search for one of its
  file types (up to 3 tries) picks one repo smaller than 200 MB

Run: just repos [--again]
  --again  run the search again; else use target/repos/list.tsv

Each repo is put in ${JARGONLINT_REPOS:-~/.cache/jargonlint-repos} at
the sha in the list, with only that commit. The report is target/tmp/repos/report.md.
Other folders in that folder are never changed or removed.
Needs a gh token: code search does not work without one.
The first run takes about 40 minutes, as code search needs a 7 second wait each time.

Exits 1 when the test fails, 2 when a search or fetch fails.
EOF2
}
set -uo pipefail
top="$(git rev-parse --show-toplevel)" || exit 2
cd "${top}" || exit 2

if [[ "${1:-}" == -h || "${1:-}" == --help ]]; then
  help_text
  exit 0
fi

repos="${JARGONLINT_REPOS:-${HOME}/.cache/jargonlint-repos}"
list=target/repos/list.tsv
mark=.git/jargonlint-sample
mkdir -p "${repos}" target/repos || exit 2

search() {
  gh api -X GET "search/$1" -f q="$2" -f per_page="$3" --jq "$4"
}

if [[ "${1:-}" == --again || ! -s "${list}" ]]; then
  : >"${list}.found"
  while read -r count query; do
    [[ -n "${count}" ]] || continue
    search repositories "${query}" "${count}" '.items[].clone_url' >>"${list}.found" || exit 2
    sleep 2
  done <tests/fixtures/repos.txt
  awk '/^\[rules.syntax.files\]/ { on = 1; next } /^\[/ { on = 0 } on && NF' assets/defaults.toml.d/*.toml |
    sed -E 's/^"?([^"=]+)"? = "([^"]+)"$/\2\t\1/' |
    awk -F'\t' '{ printf "%d\t%s\n", length($2), $0 }' | sort -t$'\t' -k2,2 -k1,1n |
    awk -F'\t' '++tries[$2] <= 3 { printf "%s\t%s\n", $2, $3 }' >"${list}.keys"
  : >target/repos/types.tsv
  while IFS=$'\t' read -r parser key; do
    cut -f1 target/repos/types.tsv | grep -qxF "${parser}" && continue
    for kind in extension filename; do
      names="$(search code "${kind}:${key} size:>1000" 10 '.items[].repository.full_name')" || exit 2
      sleep 7
      for name in ${names}; do
        size="$(gh api "repos/${name}" --jq .size)" || exit 2
        ((size < 200000)) || continue
        printf '%s\t%s\n' "${parser}" "${key}" >>target/repos/types.tsv
        echo "https://github.com/${name}.git" >>"${list}.found"
        break 2
      done
    done
  done <"${list}.keys"
  : >"${list}.new"
  awk '!seen[$0]++' "${list}.found" >"${list}.keys" || exit 2
  while read -r url; do
    head="$(git ls-remote "${url}" HEAD)" || exit 2
    printf '%s\t%s\n' "${url}" "${head%%[[:space:]]*}" >>"${list}.new"
  done <"${list}.keys"
  mv "${list}.new" "${list}" || exit 2
  rm -f "${list}.found" "${list}.keys"
fi

declare -A keep
while IFS=$'\t' read -r url sha; do
  path="${url%.git}"
  owner="${path%/*}"
  name="${owner##*/}-${path##*/}"
  keep["${name}"]=1
  dir="${repos}/${name}"
  have="$(git -C "${dir}" rev-parse HEAD 2>/dev/null)" || have=""
  [[ "${have}" == "${sha}" ]] && continue
  if [[ -e "${dir}" && ! -f "${dir}/${mark}" ]]; then
    echo "${dir} is not from just repos, so the folder is kept" >&2
    exit 2
  fi
  rm -rf "${dir}"
  git init -q "${dir}" &&
    git -C "${dir}" fetch -q --depth 1 "${url}" "${sha}" &&
    git -C "${dir}" checkout -q FETCH_HEAD &&
    : >"${dir}/${mark}" || exit 2
done <"${list}"
for dir in "${repos}"/*/; do
  name="$(basename "${dir}")"
  [[ -n "${keep[${name}]:-}" || ! -f "${dir}${mark}" ]] || rm -rf "${dir}"
done

JARGONLINT_REPOS="${repos}" cargo test -q --locked --profile ci --test properties -- sample_repos_hold
