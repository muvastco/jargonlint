<h1 align="center"><img src="assets/img/words.svg" alt="jargonlint" width="100%"></h1>

<h3 align="center">A fast lint for the words, symbols and <a href="https://en.wikipedia.org/wiki/Readability">grade</a> of a file.</h3>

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

It writes `src/fetchOrchestrator.js`:

```
// Orchestrates resilient fetch operations.
export async function executeResilientFetch(endpoint, maxRetries = 3) {
  for (let i = 0; i < maxRetries; i++) {
    const response = await fetch(endpoint);
    if (response.ok) return response;
  }
}
```

The code runs. But your team writes `src/get-with-retry.js`:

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
not want. None of it is big. But they add up, job by job. In time, the
code is full of words you do not use.

Then the words come back to you. On the next job, the model opens its own
code. So it uses the new words with you:

```
The orchestrator's resilient fetch layer drops the endpoint on retry.
```

It is not wrong. But what does the `orchestrator` do? Who wrote it? You
did, with one prompt, long ago. Now the problems start:

- **Your review fails.** You read code in words you do not use. You can not
  follow how it runs, so you pass it as is. To follow the new steps, you
  must read each line. In AI work, no step takes more time.
- **You ask for the wrong features.** You take `orchestrator` as a true part
  of the code. So you ask the model to add to it. The model writes more and
  more code that does not fit. Some of it is already in the code, with a
  name you use. Each job uses more tokens than the last. The work takes
  longer, and you pay more.
- **Your team splits.** One of you writes "get". The next writes `resilientFetch`.
  Each bug report starts with: what does this word mean?

## Fix 1: review each line

You can read each line the model writes, and rename by hand:

```
- export async function executeResilientFetch(endpoint, maxRetries = 3) {
+ export async function getWithRetry(url, tries = 3) {
```

This can work for one file. But the model writes ten files in the time you
read one. Each review takes back the time you set out to save. And after 40
files in a day, you no longer see the words.

## Fix 2: write a spec

You can put your rules in a `SPEC.md` or `CLAUDE.md`:

```
- Name files in kebab case.
- Say "get", not "fetch". Say "url", not "endpoint".
- No comments that say what the code does.
```

This is good on short jobs. On a long job, the spec is one part of a big
context. A model can miss rules in the middle of a long prompt. Ten files
in, it writes `handleEndpointHydration`. A spec can ask. It can not check.

## Fix 3: add a lint

ESLint checks the code each time it runs. Its `id-denylist` rule blocks whole
names:

```
// eslint.config.js
export default [{ rules: { "id-denylist": ["error", "execute"] } }];
```

But `executeResilientFetch` is not the name `execute`, so it passes. No
ESLint rule checks the words in a comment or a doc. Some word lints can use
your own list. But they only check words. They do not check:

- the case of a file or folder name
- the kind of word in a file name, like a noun at the end
- the [grade](https://en.wikipedia.org/wiki/Readability) of a doc
- the comments you want gone

## The real solution

Add jargonlint. You keep a list of the words your code may use. Each word off the
list is a hit. It checks names, comments, text in quotes, docs and file
names. It has 303 parsers, from Ada to Zsh.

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
allowed = ["fetch", "get", "response", "retry", "tries", "url"]
```

Run it on the code the model wrote:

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
job keeps them. The lint can [grade](https://en.wikipedia.org/wiki/Readability) your docs too, and cut the comments you
do not want.

## Start

```sh
cargo install jargonlint
jargonlint init    # write a config and a word list from your code
jargonlint         # lint the repo
```

Or get a build from the
[last release](https://github.com/muvastco/jargonlint/releases/latest).

In Claude Code, add the plugin. Then run `/jargonlint` in a repo:

```sh
/plugin marketplace add muvastco/jargonlint
/plugin install jargonlint@jargonlint
```

Put this in `CLAUDE.md` or `AGENTS.md`, so the model runs it each time:

```md
Run `jargonlint` at the end of each job. Fix each hit with `/jargonlint:fix`.
```

## Docs

| Doc | What is in it |
| --- | --- |
| [Commands](https://jargonlint.com/docs/commands) | Each command, its flags and its exit code |
| [Agent skill](https://jargonlint.com/docs/agent-skill) | The plugin and its commands |
| [Config](https://jargonlint.com/docs/config) | Each key, its default and its range |
| [Code](https://jargonlint.com/docs/code) | The parsers, and the parts of code it checks |
| [Names](https://jargonlint.com/docs/names) | Rules for the names of files and folders |
| [File types](https://jargonlint.com/docs/file-types) | Each file end it can read |
| [Changelog](CHANGELOG.md) | What is new in each release |

## Comparing tools

Run on 2026-12-07.

### Features

| Tool | Version | File types | Word allowlist | Names | Comments | Docs | File name case | Grade | Cut comments |
| --- | --- | ---: | --- | --- | --- | --- | --- | --- | --- |
| [`jargonlint`](https://github.com/muvastco/jargonlint) | 0.3.11 | 303 | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [`vale`](https://github.com/errata-ai/vale) | 3.24.0 | 45 | ✅ | ❌ | ✅ | ✅ | ❌ | ✅ | ❌ |
| [`cspell`](https://github.com/streetsidesoftware/cspell) | 9.8.0 | 125 | ✅ | ✅ | ✅ | ✅ | ❌ | ❌ | ❌ |
| [`typos`](https://github.com/crate-ci/typos) | 1.29.4 | 189 | ❌ | ✅ | ✅ | ✅ | ❌ | ❌ | ❌ |
| [`ls-lint`](https://github.com/loeffel-io/ls-lint) | 2.3.2 | any | ❌ | ❌ | ❌ | ❌ | ✅ | ❌ | ❌ |
| [`uncomment`](https://github.com/polylint/uncomment) | 3.12.2 | 306 | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ✅ |
| [`eslint`](https://github.com/eslint/eslint) | 9.39.5 | 1 | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ |

A ✅ means the tool can do this:

- **Word allowlist**: you keep a list of words, and it flags each word not in it
- **Names**: check each word in a name, like `with` in `getWithRetry`
- **Comments**: check the words in a comment
- **Docs**: check the words in a doc, like a `.md` file
- **File name case**: check the case of a file or folder name
- **Grade**: [grade](https://en.wikipedia.org/wiki/Readability) the text of a doc
- **Cut comments**: find or cut the comments you do not want

`eslint` has a ❌ for names. Its `id-denylist` rule blocks a whole name, not
a word in it.

File types are the ones each tool can parse, from its docs. `ls-lint`
checks only names, so it takes any file. `eslint` takes JavaScript. A
plugin can add more.

### Performance

| Tool | Version | Language | C dependency | Time | Time × | Size | Size × |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: |
| [`ls-lint`](https://github.com/loeffel-io/ls-lint) | 2.3.2 | ![Go](assets/img/go.svg "Go") | none | 22 ms | 0.8× | 3.4 MB | 0.3× |
| [`jargonlint`](https://github.com/muvastco/jargonlint) | 0.3.11 | ![Rust](assets/img/rust.svg "Rust") | none | 28 ms | 1× | 12.6 MB | 1× |
| [`typos`](https://github.com/crate-ci/typos) | 1.29.4 | ![Rust](assets/img/rust.svg "Rust") | none | 37 ms | 1.3× | 15.4 MB | 1.2× |
| [`uncomment`](https://github.com/polylint/uncomment) | 3.12.2 | ![Rust](assets/img/rust.svg "Rust") | [`tree-sitter`](https://github.com/tree-sitter/tree-sitter) | 130 ms | 4.6× | 7.0 MB | 0.6× |
| [`vale`](https://github.com/errata-ai/vale) | 3.24.0 | ![Go](assets/img/go.svg "Go") | [`tree-sitter`](https://github.com/tree-sitter/tree-sitter) | 205 ms | 7.3× | 56.0 MB | 4.4× |
| [`eslint`](https://github.com/eslint/eslint) | 9.39.5 | ![JavaScript](assets/img/js.svg "JavaScript") | [`node`](https://github.com/nodejs/node) | 590 ms | 21× | 11.3 MB | 0.9× |
| [`cspell`](https://github.com/streetsidesoftware/cspell) | 9.8.0 | ![TypeScript](assets/img/ts.svg "TypeScript") | [`node`](https://github.com/nodejs/node) | 1,506 ms | 54× | 9.8 MB | 0.8× |

The × columns give the time or size over that of `jargonlint`, so 2× is
twice the time or size.

The C dependency is C code in the tool, or C code it needs to run. `node`
runs `eslint` and `cspell`, and is in C and C++. It does not count `libc`,
the C code of the OS that most tools on Linux use.

Each tool ran on the 225 files of `express` 5.1.0, with a short config.
Time is the mean of 10 runs in `hyperfine`. Each run used Linux 6.12,
on `AMD Ryzen 9 5950X, 16 cores`. Each tool does its own job, so the times
are not like for like. Size is the binary on Linux. For `eslint` and
`cspell`, it is the npm install. For `jargonlint`, time and size are of
the `cargo install` build.

## License

MIT. See [LICENSE](LICENSE).
