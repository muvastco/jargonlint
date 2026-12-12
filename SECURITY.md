# Security

This tool opens each file in your repo. So you need to see what it does with
them. This page is about what the tool can read, write and send. It also shows
how to report a hole to us.

Each part of this page uses an ISO standard:

| Standard | What it sets here |
| --- | --- |
| `ISO/IEC 29147` | How you report a hole, and how we make it public |
| `ISO/IEC 30111` | How we check and fix a hole |
| `ISO/IEC 15408` | How we state the scope, the risks and our claims |
| `ISO/IEC 27001` | The control that each claim maps to |
| `ISO/IEC 5230` | How we note where our data is from, and its license |

## Report a hole

Use the
[private report form](https://github.com/muvastco/jargonlint/security/advisories/new)
on GitHub, not a public issue. Only the people who run the repo can see it.

Send us:

- the version, from `jargonlint --version`
- the steps to make the hole show
- what a bad actor can do with it

What we do next:

1. We write back in 7 days to say we have it.
2. We check the hole and write to you with what we find.
3. We fix it on `main` and make a new release.
4. We post a GitHub advisory, and ask for a CVE if one fits.
5. We name you in the advisory, if you want.

We aim to fix each hole in 90 days. We ask you to wait for the fix, or for those 90
days, before you post about it.

## Versions we fix

We fix holes in the last release only. To update, run
`cargo install jargonlint`, or get the
[last release](https://github.com/muvastco/jargonlint/releases/latest).

## Scope

The scope is the `jargonlint` binary, built from this repo.

The plugin in `plugin/` is in scope for one job: to get the binary. The site
in `site/` and the setup in `tofu/` are out of scope.

## What we assume

- You trust the `jargonlint.toml` that you run with. The config is code you
  pick.
- You run the tool as your own user, with no more rights than it needs.
- You trust the Rust tools and the crates in `Cargo.lock`.

## Risks

We guard you from each risk below:

- **Leak.** A bad actor can read your code or text.
- **Change.** The tool changes your files when you did not ask.
- **Bad files.** A file in the repo is very big, very deep, or built to crash a parser.
- **Bad patterns.** A pattern in the config is built to run for a long time.
- **Bad binary.** A bad actor swaps the binary you get.

## Our claims

### No network

The tool does not use the network. Your data stays with you. The tool runs
no other tool.

You can check this. `Cargo.lock` has no crate for the web or for TLS. The code
does not use `std::net`. It does not use `std::process::Command`. Turn the
network off, and the tool will work the same.

The tool can read one file out of the repo. When `skip.gitignored` is on, it
will read your global git ignore file, as `git` does.

ISO control: `27001 A.8.12 Data leakage prevention`.

### Data from sources we trust

All the word data is in the binary when we build it. We build the files in
`assets/` into the binary with `build.rs`. The tool does not load word data when
it runs. It does not get updates.

Each list is from a named source we trust, at a fixed version. See
[Where the data is from](#where-the-data-is-from).

ISO control: `27001 A.5.21 Managing information security in the ICT supply chain`,
and `ISO/IEC 5230`.

### Read only by default

The tool can read your files and print hits. It writes a file only when you ask:

| Command | What it writes |
| --- | --- |
| `jargonlint` | Only the file you name with `-o` |
| `init` | A new `jargonlint.toml`, but never over an old one |
| `strip` | Your source files, but `--dry-run` writes no file |
| `prune` | Your `jargonlint.toml`, but `--dry-run` writes no file |
| `swap`, `terms` | Only to the console |

`strip` and `prune` write a new file next to the old one. Then they move it
into place. So a crash keeps the old file whole. The tool skips the `.git`
folder.

ISO control: `27001 A.8.3 Information access restriction`.

### Code that will not crash

The code is Rust, with `unsafe_code = "forbid"`. Clippy blocks `unwrap`,
`expect`, `panic` and slice index use. So bad input ends in an error, not a
crash. Patterns use the `regex` crate, and its run time is linear.

ISO control: `27001 A.8.28 Secure coding`.

### A cap on work

The tool skips each file over 1 MiB. It also skips each binary file. Parsers
stop at a set depth. The tool runs at most 8 threads. You can change each
limit in the config.

ISO control: `27001 A.8.6 Capacity management`.

### A build we can trust

- Each change to `main` needs a review. GitHub checks who wrote each commit.
- Each GitHub Action is pinned to a full commit hash.
- Each workflow starts with no rights, and `zizmor` checks the workflows.
- Each build uses `--locked`, so the crates match `Cargo.lock`.
- GitHub, not a key we keep, is how we publish to `crates.io`.
- GitHub checks each push for keys. It blocks a push with a key in it.

ISO control: `27001 A.8.25 Secure development life cycle`,
`27001 A.8.30 Outsourced development`.

## Where the data is from

| Data | Version | Source | License |
| --- | --- | --- | --- |
| [12dicts](assets/12dicts/LICENSE) word lists | 6.0.2 | `wordlist.aspell.net` | Public domain |
| [`AGID`](assets/12dicts/LICENSE) word forms | 2016.01.19 | `wordlist.aspell.net` | `AGID` terms |
| [`cmudict`](assets/cmudict/LICENSE) word stress | 1993-2015 | `Carnegie Mellon University` | BSD style |
| [cspell](assets/cspell/LICENSE) code words | Pinned per list | `npmjs.org` | MIT |
| [Open English WordNet](assets/wordnet/LICENSE) | `2025 plus` | `en-word.net` | CC BY 4.0 |
| [Plain English rules](assets/plain-english/notice.txt) | This repo | Our own words | MIT |

Each license file has the link to the source. It also has the steps we used
to build the list. `just wordnet` and `just cspell` build those lists again
from the source.

## Known holes

We list them so you can judge the risk. Each one is open for a fix.

- **The config can point out of the repo.** A `paths` value in
  `[rules.files]` can hold `..` or a full path. Then the tool will read those
  files and print their words. Read the `jargonlint.toml` of a repo you do
  not trust before you run the tool on it.
- **The tool will follow a link.** A file link in the repo to a file out of
  the repo is read like any other file.
- **Some input has no size cap.** Text from stdin, and a file you name on the
  command line, skip the 1 MiB check. No file has a time limit.
- **The plugin checks the hash, not who built the file.** The hash and the
  binary come from one place. The hash shows the file is
  whole. It does not show who built it. `JARGONLINT_RELEASE_URL` can change
  where the plugin will get it from.
- **No crate audit in CI.** CI does not run `cargo deny` or `cargo audit`.
  No release has a record of how we built it.
- **Some data has no version.** The `cmudict` file does not name its release.
  The file type map is from GitHub Linguist, and has no notice yet.
