---
description: Make a file or some text plain, at the repo grade.
argument-hint: "<file or text>"
---

Use the jargonlint skill. First cut what you can, as in "Cut first".
Then use the plain English rules.
Use only words on the list. Keep each point of the old text.
Check new text with `jargonlint --stdin --stdin-filename PATH`.
Keep `jargonlint.toml` as it is.

Text: $ARGUMENTS

@${CLAUDE_PLUGIN_ROOT}/skills/jargonlint/SKILL.md
