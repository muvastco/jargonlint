<h1 align="center"><img src="assets/img/words.svg" alt="jargonlint" width="100%"></h1>

<h3 align="center">A fast lint for the words, symbols and <a href="https://jargonlint.com/what/reading-level">grade</a> of <a href="https://jargonlint.com/what/file-types">any</a> file.</h3>

<p align="center">
<a href="https://github.com/muvastco/jargonlint/actions/workflows/ci.yml"><img src="https://github.com/muvastco/jargonlint/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
<a href="https://github.com/muvastco/jargonlint/actions/workflows/release-plz.yml"><img src="https://github.com/muvastco/jargonlint/actions/workflows/release-plz.yml/badge.svg?branch=main" alt="release-plz"></a>
</p>

&nbsp;

## The problem

You ask an AI model for a short change:

```
Add a function to get a URL. If it fails, try again.
```

The model writes `src/fetchOrchestrator.js`:

```js
// Orchestrates resilient fetch operations.
export async function executeResilientFetch(endpoint, maxRetries = 3) {
  for (let i = 0; i < maxRetries; i++) {
    const response = await fetch(endpoint);
    if (response.ok) return response;
  }
}
```

The code runs. But you write `src/get-with-retry.js`:

```js
export async function getWithRetry(url, tries = 3) {
  for (let i = 0; i < tries; i++) {
    const response = await fetch(url);
    if (response.ok) return response;
  }
}
```

The model added new words: `orchestrate`, `resilient`, `execute` and
`endpoint`. The file name is in the wrong case. The comment is one you did
not want. None of the changes is big. But the changes add up, job by job. In time,
the code is full of words you do not use.

Then the words come back to you. On the next job, the model opens its own
code. So the model uses the new words with you:

```
The orchestrator's resilient fetch layer drops the endpoint on retry.
```

The sentence is not wrong. But what does the `orchestrator` do? Who wrote that code? You
did, with one prompt, long ago. Now the problems start:

- **Your review fails.** You read code in words you do not use. You can not
  follow how the code runs, so you pass the code as is. To follow the new steps, you
  must read each line. In AI work, no step takes more time.
- **You ask for the wrong features.** You take `orchestrator` as a true part
  of the code. So you ask the model to add to that part. The model
  writes more and more code that does not fit. Some of that code is already
  in the repo, with a name you use. Each job uses more tokens than the last. The work takes
  longer, and you pay more.
- **Your code splits.** One file uses "get". The next uses `resilientFetch`.
  Each bug report starts with: what does this word mean?

The [Why](https://jargonlint.com/why) page has the studies on each problem.

## Fix 1: review each line

You can read each line the model writes, and rename by hand:

```
- export async function executeResilientFetch(endpoint, maxRetries = 3) {
+ export async function getWithRetry(url, tries = 3) {
```

A review by hand can work for one file. But the model writes ten files in the time you
read one. Each review takes back the time you set out to save. And after 40
files in a day, you no longer see the words.

## Fix 2: write a spec

You can put your rules in a `SPEC.md` or `CLAUDE.md`:

```
- Name files in kebab case.
- Say "get", not "fetch". Say "url", not "endpoint".
- No comments that say what the code does.
```

A spec is good on short jobs. On a long job, the spec is one part of a big
context. A model can miss rules in the middle of a long prompt. Ten files
in, the model writes `handleEndpointHydration`. A spec can ask, but only a
lint can check.

## Fix 3: add a lint

ESLint checks the code each time ESLint runs. Its `id-denylist` rule blocks whole
names:

```
// eslint.config.js
export default [{ rules: { "id-denylist": ["error", "execute"] } }];
```

But `executeResilientFetch` is not the name `execute`, so the name passes. No
ESLint rule checks the words in a comment or a doc. Some word lints can use
your own list. But those lints only check words, and miss:

- the case of a file or folder name
- the kind of word in a file name, like a noun at the end
- the [grade](https://jargonlint.com/what/reading-level) of a doc
- the comments you want gone

## The fix

Add jargonlint. You keep a list of the words your code may use. The lint
reports each word off the list. The lint checks names, comments, text in quotes,
docs and file names. The lint has 303 parsers, from Ada to Zsh.

```toml
# jargonlint.toml
[text]
check = ["src/**/*.js"]

[name]
check = ["src/**/*.js"]

[path]
check = ["src/**"]
files = "kebab"

[words]
common = ["fetch", "get", "response", "retry", "tries", "url"]
```

Run the lint on the code the model wrote:

```
$ jargonlint src
src/fetchOrchestrator.js
  1:1   error  name is not kebab (rename to "fetch-orchestrator.js")
  1:4   error  unknown word "orchestrates" (text)
  1:17  error  unknown word "resilient" (text)
  1:33  error  unknown word "operations" (text)
  2:23  error  unknown word "execute" (name)
  2:30  error  unknown word "resilient" (name)
  2:45  error  unknown word "endpoint" (name)
  2:58  error  unknown word "retries" (name)
  3:26  error  unknown word "retries" (name)
  4:34  error  unknown word "endpoint" (name)

10 problems
```

The model can fix each hit. The rules are in a file, so a long
job keeps them. The lint can [grade](https://jargonlint.com/what/reading-level) your docs too, and cut the comments you
do not want.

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

Lint your commit text and branch names too:

```sh
jargonlint commit main..HEAD    # each commit in a range
jargonlint commit --file "$1"   # in a commit-msg hook
jargonlint branch               # the name of this branch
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
