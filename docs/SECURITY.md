# Security

This tool opens each file in your repo. So you need to see what the tool does
with them. This page is about what the tool can read, write and send. The page
also shows how to report a hole to us.

Each part of this page uses an ISO standard:

| Standard | What the standard sets here |
| --- | --- |
| `ISO/IEC 29147` | How you report a hole, and how we make the hole public |
| `ISO/IEC 30111` | How we check and fix a hole |
| `ISO/IEC 15408` | How we state the scope, the risks and our claims |
| `ISO/IEC 27001` | The control that each claim maps to |
| `ISO/IEC 5230` | How we note where our data is from, and its license |

## Report a hole

Use the
[private report form](https://github.com/muvastco/jargonlint/security/advisories/new)
on GitHub, not a public issue. Only the people who run the repo can see the report.

Send us:

- the version, from `jargonlint --version`
- the steps to make the hole show
- what a bad actor can do with the hole

What we do next:

1. We write back in 7 days to say we have the report.
2. We check the hole and write to you with what we find.
3. We fix the hole on `main` and make a new release.
4. We post a GitHub advisory, and ask for a CVE if one fits.
5. We name you in the advisory, if you want.

We aim to fix each hole in 90 days. We ask you to wait for the fix, or for those 90
days, before you post about the hole.

## Versions we fix

We fix holes in the last release only. To update, run
`curl -fsSL https://jargonlint.com/install.sh | bash` or
`cargo install jargonlint`, or get the
[last release](https://github.com/muvastco/jargonlint/releases/latest).

## Scope

The scope is the `jargonlint` binary, built from this repo.

The plugin in `plugin/` is in scope for one job: to get the binary. The site
in `site/` and the setup in `tofu/` are out of scope.

## What we assume

- You may not trust the `jargonlint.toml` in a repo. The file can change the hits.
  The file can not make the tool read files out of the repo.
- You run the tool as your own user, with no more rights than the tool needs.
- You trust the Rust tools and the crates in `Cargo.lock`.

## Risks

We guard you from each risk below:

- **Leak.** A bad actor can read your code or text, or a file out of the repo.
- **Change.** The tool changes your files when you did not ask.
- **Bad files.** A file in the repo is very big, very deep, or built to crash a parser.
- **Bad patterns.** A pattern in the config is built to run for a long time.
- **Bad binary.** A bad actor swaps the binary you get.

## Our claims

### No network

The tool does not use the network. Your data stays with you. The tool runs
no other tool.

You can check this. `Cargo.lock` has no crate for the web or for TLS. The code
does not use `std::net`. The code does not use `std::process::Command`. Turn the
network off, and the tool will work the same.

The tool can read one file out of the repo. When `skip.gitignored` is on, the
tool will read your global git ignore file, as `git` does.

ISO control: `27001 A.8.12 Data leakage prevention`.

### Read only in the repo

The repo folder is the folder with the `jargonlint.toml` that the tool finds.
With no config, the repo folder is the folder you run the tool from.

- A `paths` value in `[files]` must be in the repo folder. For a path
  out of the repo folder, the tool will end with an error and read no file.
- The tool will read a link only when its target is in the folder the tool
  will walk. The tool skips a link to a file out of the repo.
- If the `jargonlint.toml` the tool finds is a link out of its folder, the tool
  will end with an error.
- A path you name on the command line, and a config you name with `-c`, are
  your choice. So the tool will read them.

ISO control: `27001 A.8.3 Information access restriction`.

### Data from sources we trust

We put all the word data in the binary at build time. We build the files in
`assets/` into the binary with `build.rs`. The tool does not load word data when
the tool runs. The tool does not get updates.

Each list is from a named source we trust, at a fixed version. See
[Where the data is from](#where-the-data-is-from).

ISO control: `27001 A.5.21 Managing information security in the ICT supply chain`,
and `ISO/IEC 5230`.

### Read only by default

The tool can read your files and print hits. The tool writes a file only when you ask:

| Command | What the command writes |
| --- | --- |
| `jargonlint` | Only the file you name with `-o` |
| `init` | A new `jargonlint.toml`, but never over an old one |
| `strip` | Your source files, but `--dry-run` writes no file |
| `prune` | Your `jargonlint.toml`, but `--dry-run` writes no file |
| `swap`, `terms`, `where` | Only to the console |

`strip` and `prune` write a new file next to the old one. Then they move the new file
into place. So a crash keeps the old file whole. The tool skips the `.git`
folder.

ISO control: `27001 A.8.3 Information access restriction`.

### Code that will not crash

The code is Rust, with `unsafe_code = "forbid"`. Clippy blocks `unwrap`,
`expect`, `panic` and slice index use. So bad input ends in an error, not a
crash. Patterns use the `regex` crate, and its run time is linear.

ISO control: `27001 A.8.28 Secure coding`.

### A cap on work

The tool skips each file over 1 MiB, the `skip.larger_than_bytes` value. A
file you name on the command line is skipped too. Text from stdin over that
cap is an error. The tool skips a binary file too. Parsers stop at a set
depth. The tool runs at most 8 threads. You can change each limit in the
config.

The tool has no time limit. The work is in a line with the size of the input,
and the input has a cap. A test runs each parser on many odd inputs. The test
fails if one runs for 30 seconds.

ISO control: `27001 A.8.6 Capacity management`.

### A build we can trust

- Each change to `main` needs a review. GitHub checks who wrote each commit.
- Each GitHub Action is pinned to a full commit hash.
- Each workflow starts with no rights, and `zizmor` checks the workflows.
- Each build uses `--locked`, so the crates match `Cargo.lock`.
- `cargo deny` checks each crate for a known hole, its license and its
  source. The check runs on each change, and on a set day of each 7 days.
- GitHub, not a key we keep, is how we publish to `crates.io`.
- GitHub checks each push for keys, and blocks a push with a key.

ISO control: `27001 A.8.25 Secure development life cycle`,
`27001 A.8.30 Outsourced development`.

### A binary we can check

`install.sh` on `jargonlint.com` will get the tool from GitHub. The file
`site/public/pinned.txt` holds the version and the `sha256` hash of each build.
The site has that file, from this repo. The script keeps a build only when
its hash is a match. So a swap of a file on the release can not run.

After each release, a bot opens a PR to pin the new hash. We check that PR
like any other change. `JARGONLINT_RELEASE_URL` can change where the script
will get the build. `JARGONLINT_PIN_URL` can change where the script will get
`pinned.txt`. Only you can set them, in your own shell.

The GitHub Action in `action.yml` runs the `install.sh` from its own commit.
Pin the action to a full commit hash, and you pin that script too. The build
is still the one that `pinned.txt` on the site names, checked by its hash.

ISO control: `27001 A.5.21 Managing information security in the ICT supply chain`.

## Where the data is from

| Data | Version | Source | License |
| --- | --- | --- | --- |
| [12dicts](../assets/12dicts/LICENSE) word lists | 6.0.2 | `wordlist.aspell.net` | Public domain |
| [`AGID`](../assets/12dicts/LICENSE) word forms | 2016.01.19 | `wordlist.aspell.net` | `AGID` terms |
| [`cmudict`](../assets/cmudict/LICENSE) word stress | Commit `74790861` | `github.com/cmusphinx` | BSD style |
| [cspell](../assets/cspell/LICENSE) code words | Pinned per list | `npmjs.org` | MIT |
| [Open English WordNet](../assets/wordnet/LICENSE) | `2025 plus` | `en-word.net` | CC BY 4.0 |
| [Linguist](../assets/linguist/LICENSE) file types | Checked in 2026 | `github.com/github-linguist` | MIT |
| [Plain English rules](../assets/plain-english/notice.txt) | This repo | Our own words | MIT |

Each license file has the link to the source, and the `sha256` hash of the
file we got. The file also has the steps we used to build the list. `just wordnet`
and `just cspell` get the source, check the hash, and build those lists
again. They build the same bytes that are in this repo.

## Known holes

We list them so you can judge the risk. Each one is open for a fix.

- **No build record.** No release has a record of how we built the release.
  The pinned hash shows which file to run, but not how we built the file.
- **The pin is only as good as this repo and the site.** A bad actor who can
  push to `main` can change `pinned.txt`. Branch rules, commit checks and
  review guard `main`. A bad actor who can change the site at Cloudflare can
  change `install.sh` and `pinned.txt` too.
- **Rust and its tools.** We trust `rustc` and `cargo`. `cargo deny` checks
  the crates, but not `rustc`.
