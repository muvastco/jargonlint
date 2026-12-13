# How to help

This page shows how to set up the repo, check a change and send the change
to us.

When you join in, keep to the [code of conduct](CODE_OF_CONDUCT.md).

## Before you start

- For a bug, open an issue with the bug form.
- For a new rule or a big change, open an issue first. Then we can pick a
  plan before you write the code.
- If you find a hole, use the
  [private report form](https://github.com/muvastco/jargonlint/security/advisories/new)
  and not an issue. See the [security page](SECURITY.md).

## Set up

You need `rustup`, and [`just`](https://github.com/casey/just) to run the jobs.
The file `rust-toolchain.toml` sets the Rust version. `rustup` will get that
version for you.

```sh
git clone https://github.com/muvastco/jargonlint
cd jargonlint
git config core.hooksPath .githooks
cargo build --release
```

The hook checks each commit message with the tool.

## Check a change

Run each command below before you push. The CI runs the same checks.

| Command | What the command checks |
| --- | --- |
| `cargo run --release` | The words, grade and path names of this repo |
| `cargo test` | Each test |
| `cargo fmt --check` | The format of the code |
| `cargo clippy --all-targets --locked -- -D warnings` | The Clippy rules |
| `just lint` | Comments, shell files, workflows, and the rules for the code |
| `just commits` | Each commit message, and the branch name |

`just lint` needs `shellcheck` 0.11.0 and `zizmor`. `just fuzz` needs
`cargo-nextest`. Run `just` to list each job.

## Rules for the code

The tests check each rule below, and each file must pass. If your code fails a
rule, change the code and keep the rule.

- Code files have no comments. `jargonlint strip` will cut them.
- The code has no `#[allow]` or `#[expect]` lines.
- The code has no `unwrap`, `expect`, `panic` or `unsafe`.
- `src` has no string, number or char values. Put them in `assets/defaults.toml.d`.
- Each file has one type, with its `impl` blocks next to the type.
- Each layer in `src` can use only the layers below. See the [code map](ARCHITECTURE.md).
- Tests are only in `tests/`.
- Each word in the repo must be on the word list. Try a plain word first. Then
  add a new word to `jargonlint.toml` only if you must.

## Commits and branches

Write a commit message in this form:

```text
fix(words): keep the case of a word in a hint
```

- The type is one of `feat`, `fix`, `refactor`, `perf`, `docs`, `test`, `build`,
  `chore`, `ci` or `revert`.
- You must name the scope, as in `(words)`.
- The first line has 72 chars at most.
- The text must pass the lint, as each file in the repo must.

A branch name has a type, a slash, then a name in kebab case: `fix/hint-case`.

## Send the change

1. Push your branch and open a PR to `main`.
2. Give the PR a title in the commit form. We squash each PR, so the title will be
   the commit message on `main`.
3. Set up a key, so GitHub can verify each commit. `main` takes only those commits.
4. Wait for the CI to pass.
5. Wait for a review. Each change needs one review.

## License

The repo is MIT. Your change has the same license. See the [license](../LICENSE).
