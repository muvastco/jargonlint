# How to make a release

A bot does most of the work. One of the reviewers must merge two PRs.

## The steps

1. Merge each change to `main` as normal. The commit type sets the next version.
   The same type picks a part of the changelog for the commit.
2. After each push to `main`, `release-plz` opens a PR with the name
   `chore(release): v<version>`. If the PR is open, `release-plz` will update the PR.
   The PR sets the version in `Cargo.toml`, `Cargo.lock` and the plugin files.
   The PR also has the new part of the [changelog](CHANGELOG.md).
3. Check the version in the PR. Read the changelog in the PR. Then merge the PR.
   That merge is the release.
4. The `release-plz` workflow then runs each step below:
   - put the crate on `crates.io`
   - push the `v<version>` tag and make the GitHub release
   - upload the plugin ZIP to the GitHub release
   - make a build for each target, and upload each build and its `sha256` file
   - move the `stable` branch to the release commit
   - set up the site from `stable`
   - open a PR to pin the hash of each build in `site/public/pinned.txt`

   The plugin list will get the new version from the `stable` branch.
5. Review and merge the pin PR. Check each hash with the `sha256` files on
   the release. `install.sh` will get the new version only after this merge.

For the Marketplace, one more step is by hand. Open the release page and edit the release. Check
the box to publish the action, then save. The bot can not do this step.

## Check the release

```sh
curl -fsSL https://jargonlint.com/install.sh | bash
jargonlint --version
```

Check too that `crates.io` shows the new version.

## What sets the version

| Commit | The part of the version that will change |
| --- | --- |
| `feat` | The second number |
| A `!` after the scope | The second number, while the first number is 0 |
| Each other type | The last number |

## Keys

The repo has no key for `crates.io`. GitHub will give the job a short token.
`crates.io` will take that token only from this repo. The token must be from
this file too: `release-plz.yml`. And the job must run in the `release`
environment. The bot runs as a GitHub App. The id and the key
of the app are secrets in that environment. Only `main` can use them.

## The site host

The files in `tofu/` set up the site host. A push to `main` only runs a plan. To
apply the plan, run the Tofu workflow by hand on `main`. The tokens last 365
days. See [the setup page](../tofu/setup/README.md) to make new ones.

## The repo text

The repo text on GitHub is from `Cargo.toml`: `description`, `homepage` and
`keywords`. Change them in that file, not on GitHub. A workflow will copy them
on each push.

## If a release is bad

Keep each tag and each version. Fix the bug on `main` and make a new release.
To hide a bad version on `crates.io`, run `cargo yank`.
