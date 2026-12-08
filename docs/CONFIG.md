# Config

Each key has a default in `assets/defaults.toml`. A key in `jargonlint.toml`
is used in place of the default. A flag is used in place of both. With no
`jargonlint.toml`, each word of 4 to 30 letters is a hit, so run
`jargonlint init` first.

| Key | Default | Range | Flag |
| --- | --- | --- | --- |
| `threads` | `8` | 1 or more | |
| `skip.paths` | none | | |
| `skip.gitignored` | `true` | | |
| `skip.smaller_than_bytes` | `1` | 1 or more | |
| `skip.larger_than_bytes` | `1_048_576` | 1 or more | |
| `text.check` | `**/*.md` | | |
| `text.skip` | none | | |
| `name.check` | none | | |
| `name.skip` | none | | |
| `words.allowed` | none | | |
| `words.skip_shorter_than` | `4` | | `--skip-words-shorter-than` |
| `words.skip_longer_than` | `30` | 1 or more | `--skip-words-longer-than` |
| `symbols.allowed` | none | | |
| `grade.check` | `**` | | |
| `grade.max` | `9` | | `--max-grade` |
| `grade.formulas_over` | `3` | 1 to 5 | `--formulas-over-grade` |
| `grade.max_file_bytes` | `15_000` | 1 or more | |
| `grade.max_words` | `25` | 1 or more | |
| `grade.max_negative_words` | `1` | 0 means none | |
| `grade.skip_sentences_shorter_than` | `5` | | `--skip-sentences-shorter-than` |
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
| `rules.words.sentence_ends` | | not empty | |

The negative words are in `rules.words.negative_words`. Set
`skip.gitignored = false` to lint what git ignores. Each check skips the
globs in `skip.paths`.

The grade check uses the kinds in `syntax.grade`. They are the
comments, strings and text in each file type. A tag in a sentence stays in
it, like `<em>` in HTML. So does a hole in a string, like `${total}`. The
code in it does not count as words.

## Text patterns

In `[rules.words]`, a regex finds the words, and the text to grade. They apply to
the text of each file. The `markdown` parser finds code in `.md` files.

| Key | Use |
| --- | --- |
| `hide` | Text to drop first |
| `markup` | Text to drop from each line; text in `()` is kept |
| `word` | One word; a match that starts with `\` is skipped |
