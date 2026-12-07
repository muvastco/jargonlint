# Names

To lint the name of each file and folder, add a `[path]` table:

```toml
[path]
check = ["**"]
skip = ["target/**", "LICENSE"]
presets = ["rust", "markdown"]
files = "kebab"
folders = "kebab"

[path.in."src/hooks"]
ends = { ts = { case = "camel", prefix = ["use"] } }
```

With it, each name is checked.

- `files` and `folders` set the case of each name.
- `ends` sets the case for a file end, as `rs` or `d.ts`. An end is used first, then
  `files`.
- `in` sets keys for one folder and all below it.
- `skip` lists globs of names to skip. In `in`, it is for that folder.
- `forbid` lists file ends to fail.
- `presets` picks a set of keys for a language. The keys you set are used first.

A case is a key of `[rules.path.cases]`, as `snake`, `kebab`, `camel` or
`pascal`. To add a case, add a key, with no code. In a list of cases, any one
can pass.

A rule can be a table too. `prefix` and `suffix` add a word at one end, so
`{ case = "pascal", prefix = ["i"] }` wants `IReader.cs`. `first`, `last`
and `each` list the kinds a word can be: `noun`, `verb`, `adjective` or
`plural`. This wants `UserCard.java`, but not `Users.java`:

```toml
[path.in."src/main/java"]
ends = { java = { case = "pascal", last = ["noun", "verb"] } }
```

A word can be more than one kind, as `test` is a noun and a verb. Each kind
of the word must be on the list. The kinds come from the 12dicts list. So
`parsed` and `parsing` are each a verb. A word off the list, or a number, has
no kind. It can pass any list.

To set the kind of one word, add it here. This kind is used first:

```toml
[rules.path.kinds_of]
error = ["noun"]
```

A list can name a set of words too. The sets are in
`[rules.path.word_sets]`, as `predicate` (`is`, `has`, `can`) or `container`
(`list`, `map`). A word in the set passes, of any kind. This
wants `is_empty.rs`, but not `empty.rs`:

```toml
[path]
ends = { rs = { case = "snake", first = ["predicate"] } }
```

To add a set, add a key. This wants `Runnable.java`, but not `Table.java`:

```toml
[rules.path.word_sets]
able = ["runnable", "parsable", "comparable"]

[path.in."src/main/java/api"]
ends = { java = { case = "pascal", last = ["able"] } }
```

`path.word_kinds` lists the kinds that each word in a name can be. All kinds
are on at the start. To ban a kind, cut it from the list:

```toml
[path]
word_kinds = ["adjective", "noun", "verb"]
```

A tool picks a name that starts with a dot, so it is skipped. To check it,
set `skip = []` in `[rules.path]`.

Each word in the name of a file must be on the `words.allowed` list. The
same is true for a folder.

A name fails if it can break a checkout:

- `aux.c`, as Windows can not use it
- `Foo.md` and `foo.md` in one folder
- chars like `:` or `?`, and names or paths that are too long

To skip one of the checks, cut it from the `path.portable` list.
