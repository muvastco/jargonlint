---
name: jargonlint
description: Use this skill first for anything about jargonlint, the plain English lint. Call it when CI fails on jargonlint, when a repo has a jargonlint.toml, for /jargonlint, when the user names jargonlint, to run, set up, prune or fix the lint, to turn text into a list or a table, or to rewrite text in plain English to a reading level.
---

# jargonlint

jargonlint checks text files. The lint finds words that are not on a list.
The lint also finds text that is hard to read. The list and the grade are in
`jargonlint.toml` at the repo root. Run the tool from the repo root.

The repo is the folder your shell starts in. Run each command in that
folder, with no `cd`. Never `cd` to the skill folder or the plugin folder.
Both are in the "Base directory" line.
If a step has an ask, end your turn at the ask. Wait for the user.

## Run /jargonlint

Do each step in order. If the user names paths, pass them to each run.

1. Run `jargonlint --version`. If that fails, run
   `~/.local/bin/jargonlint --version`. If that runs, use that path in each
   step. If both fail, ask the user to add the `jargonlint` tool to the
   shell first. Then end the run. Only the user can get the tool. Never
   make up a command to get the tool. If a step fails on an unknown flag
   or key, the tool is old. Ask the user to get the new one.
2. If the repo has no `jargonlint.toml`, run `jargonlint init`. Its list is
   the common words in the files. `init` also sets the grade to run on
   Markdown, and sets `path.presets` and `name.check` for the code in the
   repo. `init` also writes each word the code uses for one thing only to
   `words.terms`, not to `words.common`. Say to the user that `init` wrote the file, and name
   each word in `words.terms`.
3. See which files the lint checks. Run `git ls-files`. Group the files by
   type, as in `*.sh` or `*.yml`. Skip binary files. Skip the groups that
   `text.check` matches. Run `jargonlint -f words PATHS` on each
   group left to count its new words. Pass the files, not a glob or a
   folder, as in `git ls-files '*.yml' | xargs jargonlint -f words`.
   A folder you name keeps to the check globs, so a new type in that folder is
   skipped. Give the user a table with a row for each group. Show its count
   of files and of new words. Then ask, word for word: "Which of the
   globs go in `text.check`, and which in `name.check`? Is any of them
   plain text, as `*.txt`, for `grade.check`?"
4. If `init` set `path.presets`, run `jargonlint -f unix` and count the
   hits that end in `(path)`. Give the user a table. Each row is a preset,
   with its count of files and of hits. Ask which presets to keep.
   Ask if they want `markdown` too, as `markdown` is not set at the start. Put the
   name words in the list of step 5.
5. Run `jargonlint -f words`. Each line is the count, the word, `name`,
   `path` or `text`, and its first use. A `name` or `path` word can go on
   the list. List those for the user and ask which to put in `words.common`.
   Each other hit is text to rewrite in step 8.
6. Run `jargonlint swap -f words --max-count 3 --only-text`. `swap` changes
   no file. A `merge` row names words on the list that mean the same, or forms
   of one word. Keep the first one, and cut the rest. A `keep` row names a
   name, or a word used only in names or in upper case. Skip those. Each
   other row is a rare word and the words to use in its place. A row with
   `none` has no word to swap in. The last row has the count now and the
   best case. Give the user a table of merges, then one of swaps. Show them
   the count now, the cuts and the best case. Ask which words to cut. Pass
   each one with `--word` to `jargonlint prune`.
7. Run `jargonlint terms -f words`. `terms` changes no file. A `same thing`
   row names two words used for one thing. Show each row to the user, with
   its uses, and ask which word to keep. Move that word from `words.common`
   to `words.terms`. A `consistent` row names a word used for one thing all
   through. Ask which of those to move to `words.terms` too. A word is on one
   list only.
8. Run `jargonlint -f unix`. The words you cut are now hits.
9. Fix each hit. Cut first, then use a form, then use the plain English
   rules. Each has a section below. Check new text
   with `--stdin --stdin-filename PATH` before you put the text in the file.
   Do not drop any point from the old text. If no word on the list can do,
   ask the user to add a word.
10. Check if the text can pass a lower grade. Take `grade.max` from
   `jargonlint.toml`, and run `jargonlint -f unix --max-grade N` with `N`
   one below `grade.max`. Run this before you ask. Then show the user the count of
   grade hits and a few of them. Ask if you can set the grade to `N`. If yes, set
   `grade.max` to `N`, and ask the same for one grade lower.
   End at the first no. The new grade hits are text to fix in step 11.
11. Run `jargonlint` once more, and fix hits while the lint exits 1. At the end,
   list for the user:
   - the words you cut with `--word`
   - the words you put on the list
   - the globs you put in `text.check`, `name.check` or `grade.check`
   - the grade at the start and at the end
   - the count of lines you changed
   - each hit left, and the reason for each

## Run the lint

```sh
jargonlint                     # the files in each check list
jargonlint docs/ src/          # only the paths you name
jargonlint -f unix             # one hit per line
jargonlint -f words            # one line per word, most used first
jargonlint --list-files        # the files to lint, and no lint
jargonlint --stdin --stdin-filename PATH < DRAFT
```

Use `--stdin` to check text before you write the text to a file. The name you pass
to `--stdin-filename` picks the rules, so use the path the file is to have.

Exit code 0 means clean and 1 means hits. 2 means a config, read or write
error.

## Read the hits

With `-f unix`, each line is `path:line:col: problem`. A problem is one of:

- `unknown word "foo" (name)`: the word is not in the `words.common` list.
  The hit ends in `(name)` for a name in code, or `(text)` for text. The hit
  ends in `(path)` for a file or folder name.
- `symbol 'xy' not allowed`: each char is not ASCII or in
  `symbols.allowed`. One hit names a run of the chars in a row.
- `grade 9.2 (3/5 formulas over 7): "..."`: the sentence at this place is
  too hard to read.
- `too big (9120/8500 bytes)`: the file has more bytes than
  `grade.max_file_bytes`.
- `too long (31/25 words): "..."`: the sentence has more words than
  `grade.max_words`.
- `too many negative words (3/1): "..."`: the count of the words below is
  over `grade.max_negative_words`. The words are `not`, `no`, `never`,
  `none`, `nothing`, `nobody`, `nowhere`, `neither`, `nor` and `cannot`.
  Words that end in `n't` count too.
- `not UTF-8 text`: the bytes are not UTF-8. Save the file as UTF-8.
- `name is not kebab (rename to "a-b")`: a file or folder name does not fit
  its case in `[path]`. Rename the path to the name given.
- `use "path" for "name"`: the word is in the place of a term in
  `words.terms`. Use the term.
  A heading hits only when code pairs the same two words. Text from
  `--stdin` has no code next to the text. So check each heading in new text
  with `words.terms` by hand.
- `word "table" can be noun, which is not allowed here`: a word in the name
  can be a kind of word that the rule or `path.word_kinds` leaves out. Pick
  a word of a kind the rule wants.

The lint checks words in code and front matter too. Only the grade skips
code.

## Fix the hits

Fix the text, not the config. Keep each point of the text. A word that is
on the list needs no change.

- Unknown word: use words on the list. Then check the
  text once more, as the new words may not be on the list.
- Symbol: use the plain ASCII form, as `-` for a long line.
- A hit on a sentence: cut, then use a form, then use the rules below.

Add a word to `words.common` if no other word can do. A name is most apt to
need a new word on the list.
Name each word you put in to the user. Never change some other key to hide a
hit, as `skip.paths`, `grade.max`, `symbols.allowed` or a `check` list.
Only the user can make that call.

## Cut first

Before you rewrite a hit, see if you can cut the text. Try each size in this order:

1. The word. Cut the word if the sentence means the same without the word.
   A part that names the time, the place or the count is a point. Keep
   each point.
2. The sentence. Cut the sentence if its point is in the text in some other place.
   If the point is in no other place, ask the user first.
3. The paragraph. Cut the whole block if each point is in some other place.
   If a point is in no other place, ask the user first.

End at the first size you can cut. Rewrite only the text you keep.
For a section, a doc or all the docs, see `FORMS.md`.

## Use a form first

For each text:

1. Cut what you can, as in "Cut first".
2. Read `FORMS.md` in the skill folder. If the read fails, run `cat` on
   the file. Move the text to the form that fits: a list, a table, a
   graph or a code block.
3. If no form fits, try the next size up, as in `FORMS.md`.
4. Rewrite only what is left, with the rules below.

## Write plain English

Use the rules below in this order. Use them each time you write or fix text.
Keep each point of the old text, as in "each day". First write each point
of the old text on its own line. When the new text is done, check that each
point is in the new text.
If a point has no words on the list, ask the user for a word.
The sources for the rules are in `assets/plain-english/sources.txt` in the
`jargonlint` repo.

1. Put the main point or the step first.
2. Put one step or point in a sentence.
3. Name the subject first. Then the verb, then the object.
4. Keep the subject near its verb.
5. Never put a clause within a clause.
6. Use a word on the list for a rare word. Do this before you split a sentence.
7. Give each word one job only, in each place.
8. If a noun names an act, use the verb in its place.
9. Put the if part first: "If X, do Y."
10. Keep because, so, if and then. Never cut them to save words.
11. Use at most 20 words for a step, and 25 for other text. The lint
    checks the 25.
12. Say what to do. Use at most one "not" in a sentence. The lint checks
    this one.
13. Start a sentence with the noun, as in "The lint checks". Do not use
    `It`, `This`, `That` or `They` to point back, or start with an empty
    `It is`. The lint flags each `it`, so use the noun in its place. Never
    put `it` on the list.

The grade is a limit only. Never split a sentence just to pass the grade.
The parts drop the words that link them. Make the sentence plain first.
If that fails, rewrite the next size up, as in `FORMS.md`.

Each pair below has a hard form, then the plain one:

```
The list is checked by the user.
The user checks the list.

The file that the job that the user ran wrote is empty.
The user ran a job. The job wrote an empty file.

Run a check of the words after an edit of the list.
Check the words after you edit the list.

It is not the case that the build is clean when the flag is not set.
The build fails when the flag is not set.

jargonlint reads the config. It then checks each file.
jargonlint reads the config. Then jargonlint checks each file.
```

## Set up the lint

```sh
jargonlint init     # list the words in use in a new config
jargonlint          # find the words in use that are not on the list
jargonlint prune    # drop each word on the list that no file has
```

`init` fails if the file exists. `prune` can drop more words:

- `--max-count N`: words used `N` times or fewer, or `0` if no other flag
- `--longer-than N`: words of more than `N` chars
- `--more-syllables-than N`: words of more than `N` `syllables`
- `--word WORD`: only this word; pass the flag once for each word
- `--only-in GLOB`: words used only in files that match, as in `'tests/**'`
- `--has-base`: words with a base form on the list, as in `exits` for `exit`
- `--only-text`: words used only as text, and never as a name in code

With two or more, prune drops the words that match all.

Pass `--dry-run --uses` first. The dry run prints each word to drop and its
count. `--uses` lists each use too. Each use ends in `(text)` or
`(name)`. The dry run keeps the config as is.
`-f` sets the format of the uses. Check the list with the user, then run the same command
with no `--dry-run`.

`jargonlint swap` takes the same flags. For each word swap picks, swap finds a
word on the list to use in its place. Swap changes no file.

To cut comments, add a `[[comments.strip]]` target. Give the target `check` globs.
Add `form`, `kind` or `place` lists to pick some comments. Then `jargonlint` lists
each comment to cut as a hit. Run `jargonlint strip --dry-run` first, then
`jargonlint strip`.

`jargonlint commit RANGE` lints each commit in a git range, and
`jargonlint commit --file PATH` lints one commit text in a hook.
`jargonlint branch` lints the name of this branch. The `[git.commit]` and
`[git.branch]` keys add form checks.

To lint a folder named `branch`, `commit`, `init`, `prune`, `strip`, `swap`,
`terms` or `where`, put `./` first, as in `./init`.

## Config

In `jargonlint.toml`, you are most apt to need:

| Key | Use |
| --- | --- |
| `words.common` | The allowed words |
| `words.terms` | Allowed words kept for one thing each; not in `words.common` |
| `words.skip_longer_than` | Skip words longer than this |
| `words.skip_shorter_than` | Shorter words are skipped |
| `symbols.allowed` | Chars to let pass |
| `skip.paths` | Globs of the files to skip |
| `skip.smaller_than_bytes`, `skip.larger_than_bytes` | The size range of files to lint |
| `text.check`, `text.skip` | Globs of the files to check for text |
| `name.check`, `name.skip` | Globs of the code to check for names |
| `grade.check` | Globs of the files to grade |
| `grade.max` | The top grade a sentence can have |
| `grade.max_file_bytes` | The most bytes a file in `grade.check` can have; 15,000 by default |
| `grade.size_check` | Globs of the graded files that `grade.max_file_bytes` applies to; all by default |
| `grade.max_words` | The most words in a sentence |
| `grade.max_negative_words` | The most `no` words in a sentence |
| `syntax.check` | Parts of code to check for words: `comment`, `inline`, `name`, `string`, `text` |
| `syntax.grade` | Parts of code to grade: `comment`, `string`, `text` by default |
| `syntax.join` | Parts of code a sentence runs on through: `inline` by default |
| `syntax.gap_kinds` | Parts of code that run on over a `words.gap` match: `text` by default |
| `path.files`, `path.folders`, `path.ends`, `path.presets` | The case of file and folder names |
| `path.word_kinds` | The kinds each word in a name can be, as `noun` or `plural`; all by default |

A flag is used first, then the key, then the default. See `jargonlint --help`
for each flag.
