---
description: Turn a file or some text into lists, tables and plain text.
argument-hint: "<files or text>"
---

First call the `Skill` tool with `jargonlint:jargonlint`.
Do each step below for a file with no hits too. A text
that has passed the lint can still fit a form.
Write each point of the old text on its own line, with a number.
A part that names a time, a place or a count is a point.
Then cut what you can, as in "Cut first". Then use a form, as in "Use a
form first". Then use the plain English rules on what is left.
If the user names two or more files, or a folder, try the doc size and the
all docs size too. Never ask before you use a form in a file the user
named. Write a file only when its new text has passed the check.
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
