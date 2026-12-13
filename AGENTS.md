# Notes for agents

First read [how to help](docs/CONTRIBUTING.md) and the
[code map](docs/ARCHITECTURE.md). This page has only the rules that are not
on those pages.

## Commands

```sh
cargo build --release --locked
cargo run --release
cargo test
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
just lint
just commits
```

`cargo run --release` runs the lint on this repo. The run must end with no hits
before each commit.

## Rules

- Work in a git worktree on a new branch, not on `main`.
- When a test for a rule fails, change your code. Do not add a skip, an allow line
  or a new path to a list in a test.
- When the lint flags a word, write a plain word in its place. Add a word to
  `jargonlint.toml` only for a name.
- Write each doc and each message in plain English, with short words. The lint
  checks the grade.
- Fix a bug once, in the shared code. Do not patch each place that uses that code.
- When you add a file type, run `just parser <name>` to write its snapshots.
- When a test checks a snapshot, run `just update-snapshots` and read the diff.
- Never commit a key, a token, an account id or an email. The repo is public.
- Never add `Co-authored-by` lines to a commit.
- Never merge a PR. One of the reviewers does that.
