# Code map

This page is a map of the repo. Read the page before your first change to `src`.

## The folders

| Folder | What the folder holds |
| --- | --- |
| `src/` | The tool |
| `assets/` | The word data, and each default value in `assets/defaults.toml.d` |
| `build.rs` | The build step that will put the files in `assets/` into the binary |
| `tests/` | Each test, with the tests that check the rules on this page |
| `benches/` | The tests for the run time |
| `examples/` | The tools that build the data and the site |
| `plugin/` | The agent skill and its commands |
| `site/` | The pages of `jargonlint.com` |
| `tofu/` | The setup of the site host |
| `docs/` | The docs for the people who work on the repo |

## The layers

The code in `src` has six layers. Each layer can use only the layers in its row.

| Layer | Its job | Can use |
| --- | --- | --- |
| `model` | The data types | `shared` |
| `shared` | The one place that can use `std` and each crate | `model` |
| `domain` | The rules: words, grade, path names, commits | `shared`, `model` |
| `repo` | Read and write: files, git, the console, the word data | `shared`, `model` |
| `service` | One use case each, built from `domain` and `repo` | `domain`, `repo`, `shared`, `model` |
| `controller` | Take the command line, and run a service | `service`, `shared`, `model` |

A run starts at the last row of the table:

1. `main.rs` runs the controller.
2. The `controller` layer picks a service for the command.
3. The service will get the files from `repo`, and pass them to `domain`.
4. The rules in `domain` build the hits.
5. The service will pass the hits to `repo` to print.

## Where each part is

- A type is in `src/model`, in one of `kind`, `record`, `request`, `setting` or `error`.
- Each file has one type. The file name is the type name in snake case.
- Only `src/shared` can use `std` and each crate. The other layers use the
  types in `shared`.
- Only `src/repo/io` can read a file, write a file or use the console.
- The code has no string or number values. Each one is a key in
  `assets/defaults.toml.d`.
- The code uses the `Str` types of `shared`, not the `String` of `std`.

## Parsers

The tool has its own parser for each file type. A parser is a TOML file in
`assets/defaults.toml.d`, as in `rust.toml`. A parser has no Rust code of its own.
To add a file type, add its TOML file and its test files. Then run
`just parser <name>`.

## The tests for the rules

Each rule on this page is a test. No file can skip a rule.

| Test | What the test checks |
| --- | --- |
| `tests/architecture.rs` | Layers, one type in each file, and the place of `std` and file use |
| `tests/literals.rs` | `src` has no string or number values |
| `tests/exemptions.rs` | No line can turn a lint off |
| `tests/allocations.rs` | The count of heap blocks for a lint of each source |
| `tests/properties.rs` | Each parser on many odd inputs |
| `tests/readme.rs`, `tests/site.rs` | The README and the site match the code |

Run each test with `cargo test`. Run only the first one with `just architecture`.
