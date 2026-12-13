#!/usr/bin/env bash

help_text() {
  cat <<'EOF2'
Opens a PR to main that sets site/public/pinned.txt to the new release: the
version on line 1, then the sha256 of each build. install.sh on the site
keeps a build only when the build matches this file, so a swap of a release file
cannot run. The commit is from the GitHub API, so GitHub can verify the commit.

Run the script from the folder with each jargonlint-*.tar.gz build:
  plugin-pin.sh [--dry-run]

The script takes the tag from $TAG and the repo from $GITHUB_REPOSITORY, and
uses gh for the API, so GH_TOKEN must be set. With --dry-run the script prints pinned.txt and
the API request in place of a send.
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
    echo "plugin-pin: unknown flag: $1" >&2
    exit 2
    ;;
esac

tag="${TAG:?plugin-pin: TAG is not set}"
repo="${GITHUB_REPOSITORY:?plugin-pin: GITHUB_REPOSITORY is not set}"
version="${tag#v}"
branch="release/pin-${tag}"

pinned="$(echo "${version}" && sha256sum jargonlint-*.tar.gz)" || exit 2
[[ "${pinned}" == *.tar.gz* ]] || {
  echo "plugin-pin: no jargonlint-*.tar.gz here" >&2
  exit 2
}

if ((dry)); then
  head=0000000000000000000000000000000000000000
else
  head="$(gh api "repos/${repo}/git/ref/heads/main" --jq '.object.sha')" || exit 2
  gh api "repos/${repo}/git/refs" -f ref="refs/heads/${branch}" -f sha="${head}" >/dev/null || exit 1
fi

contents="$(base64 -w 0 <<<"${pinned}")" || exit 2
request="$(jq -n \
  --arg repo "${repo}" --arg branch "${branch}" --arg head "${head}" \
  --arg headline "chore(site): pin each ${tag} build" \
  --arg contents "${contents}" '{
  query: "mutation($input: CreateCommitOnBranchInput!) { createCommitOnBranch(input: $input) { commit { oid } } }",
  variables: {input: {
    branch: {repositoryNameWithOwner: $repo, branchName: $branch},
    expectedHeadOid: $head,
    message: {headline: $headline},
    fileChanges: {additions: [{path: "site/public/pinned.txt", contents: $contents}]}
  }}
}')" || exit 2

if ((dry)); then
  echo "${request}"
  exit 0
fi
gh api graphql --input - <<<"${request}" >/dev/null || exit 1
gh pr create --repo "${repo}" --base main --head "${branch}" \
  --title "chore(site): pin each ${tag} build" \
  --body "Sets site/public/pinned.txt to the sha256 of each ${tag} build, so install.sh can get ${tag}." || exit 1
echo "plugin-pin: opened a PR to pin ${tag}"
