---
description: Show each use of a word, and ask to cut or keep that word.
argument-hint: "<word>"
---

First call the `Skill` tool with `jargonlint:jargonlint`. In the folder
you start in, with no `cd`, run
`jargonlint prune --dry-run --uses -f words --word $ARGUMENTS`.
Show the user each use, and a word to use in its place.
Ask if you can cut the word, and end your turn at the ask. If yes, run the same command with no `--dry-run`.
Then fix the new hits as in step 9.
