#!/usr/bin/env bash

help_text() {
  cat <<'EOF2'
Sets the plugin version in both plugin.json files and the marketplace
entry on the release PR branch to the version that release-plz set, in one
commit from the GitHub API that GitHub can verify. If all match already, the
script writes no commit.

Run: plugin-sync.sh [--dry-run]

The script takes the `pr` output of the release-plz step from $PR, and the repo
from $GITHUB_REPOSITORY. The script uses gh for the API, so GH_TOKEN must be set.
With --dry-run the script uses the files and head from the local checkout, and
prints the API request in place of a send.
EOF2
}
set -uo pipefail

dry=0
case "${1:-}" in
  -h | --help)
    help_text
    exit 0
    ;;
  --dry-run) dry=1 ;;
  "") ;;
  *)
    echo "plugin-sync: unknown flag: $1" >&2
    exit 2
    ;;
esac

pr="${PR:?plugin-sync: PR is not set}"
repo="${GITHUB_REPOSITORY:?plugin-sync: GITHUB_REPOSITORY is not set}"
branch="$(jq -r '.head_branch' <<<"${pr}")" || exit 2
version="$(jq -r '.releases[0].version' <<<"${pr}")" || exit 2
[[ -n "${branch}" && "${branch}" != null && -n "${version}" && "${version}" != null ]] || {
  echo "plugin-sync: no head_branch or version in PR output" >&2
  exit 2
}

if ((dry)); then
  head="$(git rev-parse HEAD)" || exit 2
else
  head="$(gh api "repos/${repo}/git/ref/heads/${branch}" --jq '.object.sha')" || exit 2
fi

read_file() {
  if ((dry)); then
    git show "${head}:$1"
  else
    gh api "repos/${repo}/contents/$1?ref=${head}" --jq '.content' | base64 -d
  fi
}

additions='[]'
for check in 'plugin/plugin.json:.version' 'plugin/.claude-plugin/plugin.json:.version' '.claude-plugin/marketplace.json:.plugins[0].version'; do
  file="${check%%:*}"
  field="${check#*:}"
  old="$(read_file "${file}")" || exit 2
  current="$(jq -r "${field}" <<<"${old}")" || exit 2
  [[ "${current}" == "${version}" ]] && continue
  new="$(jq --indent 2 --arg v "${version}" "${field} = \$v" <<<"${old}" | base64 -w 0)" || exit 2
  additions="$(jq -c --arg p "${file}" --arg c "${new}" '. + [{path: $p, contents: $c}]' <<<"${additions}")" || exit 2
done
[[ "${additions}" != '[]' ]] || {
  echo "plugin-sync: ${branch} already has plugin version ${version}"
  exit 0
}

request="$(jq -n \
  --arg repo "${repo}" --arg branch "${branch}" --arg head "${head}" \
  --arg headline "chore(release): sync plugin version to v${version}" \
  --argjson additions "${additions}" '{
  query: "mutation($input: CreateCommitOnBranchInput!) { createCommitOnBranch(input: $input) { commit { oid } } }",
  variables: {input: {
    branch: {repositoryNameWithOwner: $repo, branchName: $branch},
    expectedHeadOid: $head,
    message: {headline: $headline},
    fileChanges: {additions: $additions}
  }}
}')" || exit 2

if ((dry)); then
  echo "${request}"
else
  gh api graphql --input - <<<"${request}" >/dev/null || exit 1
  echo "plugin-sync: set plugin version ${version} on ${branch}"
fi
