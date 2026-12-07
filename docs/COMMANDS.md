# Commands

## Run it

```sh
jargonlint                        # lint the files in each check list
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

An unknown word ends in `(name)` if code uses it as a name. It ends in
`(path)` if it is in the name of a file. If not, it ends in `(text)`. In the `-f words` form, the line has the count, the word,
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

`init` writes a config. It has each key below, at its default. It writes
`[name]` and `[path]` only if it finds code.

| Table | Key |
| --- | --- |
| `[skip]` | `paths` and the two byte settings |
| `[text]` | `check` and `skip` |
| `[grade]` | `check`, set to the files in `text.check`; `max`, `max_words`, `max_negative_words` and `max_file_bytes` |
| `[symbols]` | an empty `allowed` list |
| `[name]` | `check`, set to the ends of the code it finds |
| `[path]` | `check` and the `presets` of the code it finds, but not `markdown` |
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
check = ["src/**/*.rs"]
skip = ["src/gen/**"]
form = ["line", "block"]
kind = ["plain"]
place = ["own_line", "trailing"]
keep = ['^// SAFETY:']
```

You can leave out each key but `check`. A list left out has each value.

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
