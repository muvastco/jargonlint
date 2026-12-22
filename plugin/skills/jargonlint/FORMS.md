# Forms

A form is a list, a table, a graph or a code block. A reader finds a point
in a form with less work than in a block of text. You move each point to an
item or a row with few new words. So a form drops less than a rewrite does.

## Pick the form

Check one paragraph at a time. Write each point of the paragraph on its own
line, with a number. One sentence can hold more than one point. Then see
what each point holds. Use the first row of this table that fits. Next
check each section. Blocks with the same parts make one table.

| The text holds | Use | Keep as text when |
| --- | --- | --- |
| 3 or more steps in order | A list with numbers, one act per item | The text has 2 steps |
| 3 or more items of one kind | A list | A "because" links the items |
| The same kind of data for 2 or more items | A table, one row per item | - |
| 3 or more names, each with a meaning | A table with two columns | - |
| 2 or more "if" parts that set one result | A table: one column per "if", the result last | The text has one "if" |
| Branches that loop or join | A Mermaid graph | A table can hold them |
| A command, a config, or an input and its output | A code block | - |
| A reason, a cause or a cost | Text, with the plain English rules | - |

## Rules for each form

- Keep "if", "because" and "so" in the same item as the words they link.
  If an item is too long with its link, keep the text as text.
- Put one plain sentence before each table or graph. Say what the form
  shows.
- A graph is Mermaid text in a code block. Never make an image file. Never
  make a graph from ASCII chars.
- Use a Mermaid graph only where the host shows the graph. Use a table or a
  list in `README.md` and in HTML.
- Never make a list of two. Two steps or two items stay as text.
- Add a form only for a point of the old text.
- Put `-` in a table entry when the old text has no data for the entry.
- Keep each form small:
  - at most 9 items in a list, then split the list with a heading per part
  - at most one nested list in a list
  - at most 10 labels in a graph
  - at most 5 words in a label
  - at most 25 words in a table entry
- In Markdown, use each form. In HTML, use a list or a table, and no
  graph. Use the tags the page has now.
- In a code comment, a commit or a string, use no form. Go to the rewrite.
- Use the plain English rules in each item and label.
- Check the new text with `jargonlint --stdin --stdin-filename PATH`. The
  lint checks each item, entry and label.

## Try the next size up

A sentence may hold no list on its own. The next sentences may fill the
rest of a table. So each step tries each size in this table, from the top.
End at the first size that fits.

| Size | Cut if | Use a form if | Rewrite so that |
| --- | --- | --- | --- |
| Word | The sentence means the same with the word gone | - | A word on the list takes its place |
| Sentence | Its point is in some other place | The sentence holds steps, items or branches | The 13 rules hold, with each point and link kept |
| Paragraph | Each point is in some other place | Each sentence is a step, an item or a case | The main point is first, and each sentence has one point |
| Section | Some other heading has each point | Each block has the same parts | The first sentence has what each hard sentence needs |
| Doc | Some other doc has each point | The whole doc is steps, or one table | One word names one thing, and its meaning is at the first use |
| All docs | Two docs can be one, so each shared point has one home | Two or more docs hold rows of one table | The docs name each thing the same way, as in step 7 |

Rules for each size from the section up:

- Try the next size up for a sentence that fails the grade. Never split the
  sentence where the parts drop their link.
- "Some other place" is a file in the same repo. Keep that place. Leave a
  link if a reader may search for the point here.
- Ask the user before each change in this list. End your turn at the ask:
  - a cut of a section or more
  - a change to a file the user did not name
  - a move of text from one doc to the next
  - a merge of two docs
- In the ask, list what you move, what you cut and which links change.
- A host or a tool finds some files by name. Never merge or rename one.
  You can still cut from each one the text some other file has.
  - `README`, `LICENSE`, `SECURITY`, `CONTRIBUTING`, `CODE_OF_CONDUCT`
  - `CHANGELOG`, `SUPPORT`, `GOVERNANCE`, `CODEOWNERS`
  - `AGENTS.md`, `CLAUDE.md`, `SKILL.md`
  - a form for a pull request or an issue
- Keep a doc you merge below `grade.max_file_bytes`.
- When you move or merge text, run `git grep` for the old file name and
  the old heading. Fix each link.
- If no size has a form, use the plain English rules. If the rewrite
  fails at the last size too, ask the user for a word.

## See each form

Each old text is in a code block. The new form is next.

Steps:

```
To set up, first run the tool once, then read the list that the tool
wrote, then cut the words you do not want, and run the tool once more.
```

1. Run the tool once.
2. Read the list that the tool wrote.
3. Cut the words you do not want.
4. Run the tool once more.

The same kind of data for three items:

```
The words format has one line per word and is best for a prune, while the
unix format has one line per hit and is best for an edit, and the default
format groups the hits by file and is best to read.
```

This table shows each format, its lines and its best use.

| Format | Lines | Best for |
| --- | --- | --- |
| `words` | One per word | A prune |
| `unix` | One per hit | An edit |
| default | Hits by file | A read |

Two "if" parts that set one result:

```
If the word is a name and the user wants the word, add the word to the
list. If the user does not, or if the word is no name, write a plain word
in its place.
```

This table shows what to do with an unknown word.

| The word is a name | The user wants the word | Do |
| --- | --- | --- |
| Yes | Yes | Add the word to the list |
| Yes | No | Write a plain word |
| No | - | Write a plain word |

Branches that loop:

```
Run the lint. If the lint finds hits, fix them and run the lint once more.
When the lint is clean, commit.
```

This graph shows the fix loop.

```mermaid
graph TD
    run[Run the lint] --> hits{Hits?}
    hits -- yes --> fix[Fix the hits]
    fix --> run
    hits -- no --> done[Commit]
```

A reason stays as text:

```
The grade skips code, because a formula counts the words in a sentence and
code has no sentences.
```

The grade skips code. The grade counts the words in each sentence. Code has
no sentence for the grade to count.
