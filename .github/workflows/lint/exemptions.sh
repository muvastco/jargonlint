#!/usr/bin/env bash

help_text() {
  cat <<'EOF2'
Fails on each inline lint skip and each #[must_use]. In Rust code that
is an #[expect(..)], an #[allow(..)], a #[warn(..)], their #![..] crate form,
a cfg_attr with one in it, and #[must_use] in any form. In shell scripts,
the justfile and workflow files it is a ShellCheck line that skips a check, or
a source line that names /dev/null. In workflow files it is also a zizmor ignore. In site/ it is a stylelint-disable,
html-validate-disable, markuplint-disable or prettier-ignore comment. In infra/
it is a tflint-ignore, tfsec:ignore, trivy:ignore or checkov:skip comment. Code that fails a lint is changed so it
can pass. A lint that cannot pass in this repo is set off in Cargo.toml
[lints] or .shellcheckrc. Test code must pass the same lints. No allow list.

Run: just exemptions
EOF2
}
set -uo pipefail
top="$(git rev-parse --show-toplevel)" || exit 2
cd "${top}" || exit 2

case "${1:-}" in
  -h | --help)
    help_text
    exit 0
    ;;
  "") ;;
  *)
    echo "exemptions: bad arg: $1" >&2
    exit 2
    ;;
esac

attribute='#!?\[(cfg_attr\(.*)?(expect|allow|warn)\(|#!?\[(cfg_attr\(.*)?must_use'
directive='(^|[[:space:]])# *shellcheck +(.* )?(disable=|source=/dev/null)'
site_skip='(stylelint|html-validate|markuplint)-disable|prettier-ignore'
tofu_skip='tflint-ignore|(tfsec|trivy):ignore|checkov:skip'

FILE_LIST="$(mktemp)" || exit 2
git ls-files -z >"${FILE_LIST}" || exit 2
mapfile -d '' TRACKED <"${FILE_LIST}"
rm -f "${FILE_LIST}"
shell=()
for f in "${TRACKED[@]}"; do
  [[ -f "${f}" ]] || continue
  first=""
  IFS= read -r first <"${f}"
  if [[ "${f}" == *.sh || "${first}" =~ ^#!.*[/[:space:]](ba)?sh([[:space:]]|$) ]]; then
    shell+=("${f}")
  fi
done

status=0
git grep -nIE "${attribute}" -- '*.rs' && status=1
git grep -nIE "${directive}" -- "${shell[@]}" justfile '.github/workflows/*' && status=1
git grep -nIE 'zizmor: *ignore' -- '.github/workflows/*' && status=1
git grep -nIE "${site_skip}" -- site && status=1
git grep -nIE "${tofu_skip}" -- infra && status=1
((status == 0)) || echo "exemptions: fix the code above, or set the lint off in Cargo.toml [lints] or .shellcheckrc or the site or infra/.tflint.hcl lint config" >&2
exit "${status}"
