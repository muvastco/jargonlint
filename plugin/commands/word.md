---
description: Show each use of a word, and ask to cut it or keep it.
argument-hint: "<word>"
---

Use the jargonlint skill. Run
`jargonlint prune --dry-run --uses -f words --word $ARGUMENTS`.
Show the user each use, and a word to use in its place.
Ask if you can cut the word. If yes, run it with no `--dry-run`.
Then fix the new hits as in step 9.

@${CLAUDE_PLUGIN_ROOT}/skills/jargonlint/SKILL.md
