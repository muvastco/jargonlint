<h1 align="center"><img src="assets/img/words.svg" alt="jargonlint" width="100%"></h1>

<h3 align="center">A fast lint for the words, symbols and <a href="https://jargonlint.com/what/reading-level">grade</a> of <a href="https://jargonlint.com/what/file-types">any</a> file.</h3>

<p align="center">
<a href="https://github.com/muvastco/jargonlint/actions/workflows/ci.yml"><img src="https://github.com/muvastco/jargonlint/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
<a href="https://github.com/muvastco/jargonlint/actions/workflows/release-plz.yml"><img src="https://github.com/muvastco/jargonlint/actions/workflows/release-plz.yml/badge.svg?branch=main" alt="release-plz"></a>
</p>

&nbsp;

## Start

```sh
curl -fsSL https://jargonlint.com/install.sh | bash
jargonlint init    # write a config and a word list from your code
jargonlint         # lint the repo
```

After the first line, the tool is in `~/.local/bin`. Run that line again to
update. Or run `cargo install jargonlint`, or get a build from the
[last release](https://github.com/muvastco/jargonlint/releases/latest).

In GitHub Actions, add one step after the checkout:

```yaml
- uses: muvastco/jargonlint@stable
```

The step will get the last pinned build and run the lint. Each hit shows on its
line in the pull request. Set `args` to pass paths, flags or a command. Each space or new line in
`args` starts a new word, so a path with a space will not work.

In Claude Code, add the plugin. Then run `/jargonlint` in a repo:

```sh
/plugin install jargonlint --marketplace muvastco/jargonlint
```

Put this in `CLAUDE.md` or `AGENTS.md`, so the model runs the lint each time:

```md
Run `jargonlint` at the end of each job. Fix each hit with `/jargonlint:fix`.
```

## Docs

| Doc | What the doc holds |
| --- | --- |
| [Commands](https://jargonlint.com/how/commands) | Each command, its flags and its exit code |
| [Git](https://jargonlint.com/what/git) | The `commit` and `branch` commands, and their keys |
| [GitHub Actions](https://jargonlint.com/when/github-actions) | The step, and a job for each pull request |
| [Other CI](https://jargonlint.com/when/ci) | The commands for any CI |
| [Git hooks](https://jargonlint.com/when/git-hooks) | A hook for each commit, and the git config key |
| [Agent skill](https://jargonlint.com/when/agent-skill) | The plugin and its commands |
| [Config](https://jargonlint.com/how/config) | Each key, its default and its range |
| [Code](https://jargonlint.com/what/code) | The parsers, and the parts of code the lint checks |
| [Paths](https://jargonlint.com/what/paths) | Rules for the names of files and folders |
| [File types](https://jargonlint.com/what/file-types) | Each file end the lint can read |
| [Reading level](https://jargonlint.com/what/reading-level) | How a grade is set, and why a model can miss one |
| [Why](https://jargonlint.com/why) | The problems with AI code, and the studies on each one |
| [Changelog](docs/CHANGELOG.md) | What is new in each release |
| [Security](docs/SECURITY.md) | How to report a hole, and what the tool can read, write and send |
| [How to help](docs/CONTRIBUTING.md) | How to set up the repo, check a change and send a PR |
| [Get help](docs/SUPPORT.md) | Where to ask, and where to report a bug |
| [Code of conduct](docs/CODE_OF_CONDUCT.md) | How we act in this repo |

## Compare tools

See the [tool table](https://jargonlint.com/why/compare) on the site.

## License

MIT. See [LICENSE](LICENSE).

The word data in `assets/wordnet` is from [Open English WordNet](https://en-word.net/), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). See [its license](assets/wordnet/LICENSE).

The code words in `assets/cspell` are from [cspell](https://github.com/streetsidesoftware/cspell-dicts). They are MIT. See [their license](assets/cspell/LICENSE).

The base words in `assets/12dicts` are from [12dicts](http://wordlist.aspell.net/). See [their license](assets/12dicts/LICENSE).

The syllable data in `assets/cmudict` is from [`CMUdict`](https://github.com/cmusphinx/cmudict), BSD style. See [its license](assets/cmudict/LICENSE).

We check the file type map with [GitHub Linguist](https://github.com/github-linguist/linguist). Linguist is MIT. See [its license](assets/linguist/LICENSE).
