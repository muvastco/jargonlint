---
description: Make a file or some text plain, at the repo grade.
argument-hint: "<file or text>"
---

First call the `Skill` tool with `jargonlint:jargonlint`.
Write each point of the old text on its own line, with a number.
A part that names a time, a place or a count is a point.
Then cut what you can, as in "Cut first". Then use the plain English rules.
The list is `words.common` in `jargonlint.toml`. Read the list first.
Use only words on the list. Each point must be in the new text, by its
number. Cut words, never a point. The first point counts too. Keep a
`when` or `if` part in one sentence with what that part rules. Check new text
with `jargonlint --stdin --stdin-filename PATH`. Only the check can say if a
word is on the list. Keep each word the check does not print. If the
check prints a word, swap that word for one on the list and check once
more. Show only text that passed the check. Keep `jargonlint.toml` as
is.

Text: $ARGUMENTS
