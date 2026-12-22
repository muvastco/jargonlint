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

In GitHub Actions, add one step after the checkout:

```yaml
- uses: muvastco/jargonlint@stable
```

In Claude Code, add the plugin. Then run `/jargonlint` in a repo:

```sh
/plugin install jargonlint --marketplace muvastco/jargonlint
```

Put this in `CLAUDE.md` or `AGENTS.md`, so the model runs the lint each time:

```md
Run `jargonlint` at the end of each job. Fix each hit with `/jargonlint:fix`.
```

## Docs

| Name | Description |
| --- | --- |
| [Commands](https://jargonlint.com/how/commands) | Each command and its flags |
| [Git](https://jargonlint.com/what/git) | The `commit` and `branch` commands |
| [GitHub Actions](https://jargonlint.com/when/github-actions) | The step for a pull request |
| [Other CI](https://jargonlint.com/when/ci) | The commands for any CI |
| [Git hooks](https://jargonlint.com/when/git-hooks) | A hook for each commit |
| [Agent skill](https://jargonlint.com/when/agent-skill) | The plugin and its commands |
| [Config](https://jargonlint.com/how/config) | Each key and its default |
| [Code](https://jargonlint.com/what/code) | What the lint checks in code |
| [Paths](https://jargonlint.com/what/paths) | Rules for file and folder names |
| [File types](https://jargonlint.com/what/file-types) | Each file end the lint can read |
| [Reading level](https://jargonlint.com/what/reading-level) | How a grade is set |
| [Why](https://jargonlint.com/why) | The problems with AI code |
| [Compare](https://jargonlint.com/why/compare) | A table of tools like this one |
| [Changelog](docs/CHANGELOG.md) | What is new in each release |
| [Security](docs/SECURITY.md) | How to report a hole |
| [How to help](docs/CONTRIBUTING.md) | How to send a PR |
| [Get help](docs/SUPPORT.md) | Where to ask |
| [Code of conduct](docs/CODE_OF_CONDUCT.md) | How we act in this repo |

## License

| Name | Description |
| --- | --- |
| [jargonlint](LICENSE) | MIT |
| [Open English WordNet](https://en-word.net/) | The word data in `assets/wordnet`. [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). See [its license](assets/wordnet/LICENSE) |
| [cspell](https://github.com/streetsidesoftware/cspell-dicts) | The code words in `assets/cspell`. MIT. See [its license](assets/cspell/LICENSE) |
| [12dicts](http://wordlist.aspell.net/) | The base words in `assets/12dicts`. See [its license](assets/12dicts/LICENSE) |
