# Code

[This list](SUPPORTED_FILE_TYPES.md) has each file end it can read.

In code, it checks three parts:

- names
- text in quotes
- comments

It checks text in the files in `text.check`. It checks names in the files in
`name.check`. Code words like `fn` are not checked. If the end of a file is not in
`rules.syntax.files`, it uses the end in `rules.syntax.default`. That end is
`txt`, so the whole file is text.

| Key | Default | Use |
| --- | --- | --- |
| `syntax.check` | `comment`, `name`, `string`, `text` | Parts to check for words |
| `syntax.grade` | `comment`, `string`, `text` | Parts to grade in `grade.check` |

In a JSON file, the grade is for quotes, not for names. Add `**/*.json` to
`grade.check` to grade them.

## Parsers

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
