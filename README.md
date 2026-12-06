<h1 align="center"><img src="assets/img/words.svg" alt="jargonlint" width="100%"></h1>

<h3 align="center">A fast lint for the words, symbols and <a href="https://en.wikipedia.org/wiki/Readability">grade</a> of a file.</h3>

<p align="center">
<a href="https://github.com/muvastco/jargonlint/actions/workflows/ci.yml"><img src="https://github.com/muvastco/jargonlint/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
<a href="https://github.com/muvastco/jargonlint/actions/workflows/release-plz.yml"><img src="https://github.com/muvastco/jargonlint/actions/workflows/release-plz.yml/badge.svg?branch=main" alt="release-plz"></a>
</p>

&nbsp;

AI models put jargon in code and docs. This lint keeps text to a word list
and a top grade.

<p align="center"><img src="assets/img/output.svg" alt="jargonlint flags a sentence of jargon: its grade and ten rare words. The rewrite, We build what you need, is clean" width="757"></p>

It lints this repo in 65 ms.

```sh
cargo install jargonlint
```

Get the tool with `cargo`, or get a build from the
[last release](https://github.com/muvastco/jargonlint/releases/latest).

In Claude Code, add the skill, then run `/jargonlint` in a repo. The
plugin can get the tool for you:

```sh
/plugin marketplace add muvastco/jargonlint
/plugin install jargonlint@jargonlint
```

## Agent skill

The skill is in the `plugin` folder. It sets up the config and has you pick
the rare words to drop. Then it writes a fix for each hit in plain English.
It has the same version as the crate.

| Command | Use it to |
|---|---|
| `/jargonlint` | Do the whole run |
| `/jargonlint:check` | Show why the lint flags each hit, and edit no files |
| `/jargonlint:setup` | Set up the lint, and pick the files it checks |
| `/jargonlint:prune` | Find rare words on the list, and cut them |
| `/jargonlint:fix` | Rewrite each hit while the lint fails |
| `/jargonlint:grade` | Set the grade one lower each time you say yes |
| `/jargonlint:rewrite` | Make a file or some text plain |
| `/jargonlint:word` | Show each use of a word, and ask to cut it |

Each agent below needs the tool first.

In GitHub Copilot CLI:

```sh
copilot plugin install muvastco/jargonlint:plugin
```

If an agent can use a skill folder, run:

```sh
npx skills add muvastco/jargonlint
```

You can copy `plugin/skills/jargonlint` into the agent too.

A skill is not always used. So put this in `CLAUDE.md` or `AGENTS.md` too:

```md
Run `jargonlint` at the end of each job. Fix each hit with `/jargonlint:fix`.
```

## Run it

```sh
jargonlint                        # lint the files in include
jargonlint docs/ src/main.rs      # lint only the paths you name
jargonlint --stdin < file.md      # lint text from stdin
jargonlint --list-files           # list the files to lint, and lint none
jargonlint -f words               # one line per unknown word
```

| Option | Use |
| --- | --- |
| `-c, --config PATH` | Config file, `jargonlint.toml` by default |
| `-f, --format FORMAT` | `stylish` (default), `compact`, `unix` or `words` |
| `--ignore-pattern GLOB` | Skip more files; may repeat |
| `--list-files` | List the files to lint, one per line, and lint none |
| `-o, --output-file PATH` | Write the report to a file |
| `--stdin` | Lint text from stdin |
| `--stdin-filename PATH` | Name for stdin text in the report |

An unknown word ends in `(name)` if code uses it as a name. If not, it ends
in `(text)`. In the `-f words` form, the line has the count, the word,
`name` or `text`, and the first use. The most used words come first. The rest
of the hits come next, in `unix` form.

| Exit code | Means |
| --- | --- |
| `0` | No hits |
| `1` | Hits |
| `2` | An error: config, read or write |

A value out of range is an error too. The message is
`settings have invalid values`, and it names each bad key.

## Init

```sh
jargonlint init [-c PATH]
```

`init` writes a config. It has each key below, at its default:

| Table | Key |
| --- | --- |
| `[files]` | `include`, `exclude` and the two byte skip settings |
| `[readability]` | `include`, set to the files it lints; `max_grade`, `max_words`, `max_negative_words` and `max_file_bytes` |
| `[symbols]` | an empty `allowed` list |
| `[words]` | the two skip settings; an `allowed` list of the common words in the files |

If the file exists, `init` fails and keeps it as it was. If it fails to read a
file, it writes nothing. Then run `jargonlint` to find the other words you
need.

The base list is the top 2,807 words of 12dicts. It has each form of those
words. Alan Beale wrote 12dicts. See `assets/12dicts/LICENSE` for its license.

To lint a folder named `init`, pass it as `./init`.

## Prune

```sh
jargonlint prune [--max-count COUNT] [--longer-than LENGTH] [--more-syllables-than COUNT]
                [--word WORD]... [--only-in GLOB]... [--has-base] [--only-text]
                [--uses] [-f FORMAT] [--dry-run] [-c PATH] [PATH...]
```

`prune` counts the uses of each word in `words.allowed`, in the files it
lints. It prints each word and its count. The fewest come first. Then it
drops words from `words.allowed`:

| Flag | Drops |
| --- | --- |
| `--max-count COUNT` | Each word with `COUNT` uses or fewer; `0` by default |
| `--longer-than LENGTH` | Each word of more than `LENGTH` chars, used or not |
| `--more-syllables-than COUNT` | Each word of more than `COUNT` `syllables`, used or not |
| `--word WORD` | Only this word; pass it once for each word |
| `--only-in GLOB` | Words used only in files that match, as in `'tests/**'` |
| `--has-base` | Each word with a base form on the list, as in `exits` for `exit` |
| `--only-text` | Each word not used as a name |

With more than one flag, a word must match each one to go.

- `--has-base` cuts each end in `rules.prune.suffixes` from the word. It only
  cuts the end, so `dropped` finds no base.
- A file with no parser uses the `txt` one. It is all text. A word used as a
  name in code is kept.
- `--uses` lists each use of each word it drops. The uses come last, in the
  `-f` form. Each use ends in `(text)` or `(name)`.
- `--dry-run` counts and lists, and keeps the config as it is.

Then run `jargonlint` to find each use of a word you cut.

To lint a folder named `prune`, pass it as `./prune`.

## Strip

```sh
jargonlint strip [-f FORMAT] [--dry-run] [-c PATH] [PATH...]
```

No comment is cut by default. To cut some, add a target:

```toml
[[comments.strip]]
include = ["src/**/*.rs"]
exclude = ["src/gen/**"]
form = ["line", "block"]
kind = ["plain"]
place = ["own_line", "trailing"]
keep = ['^// SAFETY:']
```

You can leave out each key but `include`. A list left out has each value.

| Key | Values |
| --- | --- |
| `form` | `line` (`// x`) or `block` (`/* x */`) |
| `kind` | `doc` (`/// x`) or `plain` |
| `place` | `own_line`, or `trailing` after code |
| `keep` | Regex for the comments to keep |

The first target to fit a file is the one used. A comment is cut when its
form, kind and place are on the lists. And `comments.keep` is a list of
regex to keep in each file.

Then `jargonlint` lists each comment to cut as a hit, in the files it lints.
`jargonlint strip` opens the files a target names. It cuts the comments:

- A comment on its own line is cut with its line.
- One after code is cut with the space in front of it.
- A cut that changes the code leaves the file as it was. Then strip
  exits 1.
- A file that is not UTF-8 text is skipped.
- A file it fails to open is skipped. Then strip exits 2.
- `--dry-run` lists them and does not write.
- With `--stdin`, it prints the new text.

A parser names its comments, like `Comment` or `BlockDocComment`.
`rules.comments.tokens` sets the form and kind for each name. For doc
comments, add a region with a doc name.

A tool needs some comments, like `#!`, `//go:build` or `# noqa`. Each
parser keeps them. Its `keep` table has a regex for each one. Code in a
string keeps its comments. See `rules.comments.keep_inside`.

To lint a folder named `strip`, pass it as `./strip`.

## Config

Each key has a default in `assets/defaults.toml`. A key in `jargonlint.toml`
is used in place of the default. A flag is used in place of both. With no
`jargonlint.toml`, each word of 4 to 30 letters is a hit, so run
`jargonlint init` first.

| Key | Default | Range | Flag |
| --- | --- | --- | --- |
| `files.include` | `**/*.md` | | |
| `files.exclude` | none | | |
| `files.skip_gitignored` | `true` | | |
| `files.skip_smaller_than_bytes` | `1` | 1 or more | |
| `files.skip_larger_than_bytes` | `1_048_576` | 1 or more | |
| `words.allowed` | none | | |
| `words.skip_shorter_than` | `4` | | `--skip-words-shorter-than` |
| `words.skip_longer_than` | `30` | 1 or more | `--skip-words-longer-than` |
| `symbols.allowed` | none | | |
| `readability.include` | none | | |
| `readability.max_grade` | `9` | | `--max-grade` |
| `readability.formulas_over_grade` | `3` | 1 to 5 | `--formulas-over-grade` |
| `readability.max_file_bytes` | `15_000` | 1 or more | |
| `readability.max_words` | `25` | 1 or more | |
| `readability.max_negative_words` | `1` | 0 means none | |
| `readability.skip_sentences_shorter_than` | `5` | | `--skip-sentences-shorter-than` |
| `output.format` | `stylish` | | `-f, --format` |
| `output.cut_quotes_longer_than` | `60` | 1 or more | `--cut-quotes-longer-than` |
| `rules.rounding_scale` | | 1 or more | |
| `rules.formulas.smog_sample` | | 0 or more | |
| `rules.formulas.min_words` | | 1 or more | |
| `rules.formulas.polysyllable` | | 1 or more | |
| `rules.syllables.min_per_word` | | 1 or more | |
| `rules.syllables.vowels` | | not empty | |
| `rules.syntax.default` | `txt` | a key of `rules.syntax.files` | |
| `rules.syntax.nesting` | | 0 to 1,024 | |
| `rules.text.sentence_ends` | | not empty | |

The negative words are in `rules.text.negative_words`. Set
`files.skip_gitignored = false` to lint what git ignores.

### Code

It has 223 parsers, from Ada to Zsh.
[This list](SUPPORTED_FILE_TYPES.md) has each file end it can read.

In code, it checks three parts:

- names
- text in quotes
- comments

Code words like `fn` are not checked. If the end of a file is not in
`rules.syntax.files`, it uses the end in `rules.syntax.default`. That end is
`txt`, so the whole file is text.

| Key | Default | Use |
| --- | --- | --- |
| `syntax.check` | `comment`, `name`, `string`, `text` | Parts to check for words |
| `syntax.grade` | `comment`, `string`, `text` | Parts to grade in `readability.include` |

In a JSON file, the grade is for quotes, not for names. Add `**/*.json` to
`readability.include` to grade them.

### Parsers

Each parser is a table in `assets/defaults.toml`. Set a key of a table in
`jargonlint.toml` to use a new value. This skips the comments in Rust:

```toml
[rules.syntax.parsers.rust.tokens]
Comment = "none"
```

A token is `comment`, `name`, `string`, `text`, `inline` or `none`. Words in
an `inline` token are not checked. The text on both ends is one sentence.

Each parser starts from the keys in `[rules.syntax.parser]`. A key you set
in it is used by each parser.

To add a parser, add a new table. Then map a file end to it in
`[rules.syntax.files]`. Copy a table from `assets/defaults.toml` to start.

It checks the file name, then each end. So for `a.blade.php` it checks
`blade.php`, then `php`.

Each key you set is used in place of its default, a list too. So to add one
item to a list, copy the whole list.

A broken parser you set ends the run with code `2`. The error names it.

An end like `.h` can be in more than one language. For it, add a list to
`[rules.syntax.sniff]`. Each item is `[regex, parser]`. It picks the first
item found in the file. An item can add one more regex, `[regex, parser, not]`.
It skips the item when `not` is found too. If none is found, it uses `rules.syntax.files`.

### Text patterns

In `[rules.text]`, a regex finds the words, and the text to grade. They apply to
the text of each file. The `markdown` parser finds code in `.md` files.

| Key | Use |
| --- | --- |
| `hide` | Text to drop first |
| `markup` | Text to drop from each line; text in `()` is kept |
| `word` | One word; a match that starts with `\` is skipped |
