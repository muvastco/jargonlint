---
description: Rewrite each hit while the lint fails.
argument-hint: "[paths]"
---

First call the `Skill` tool with `jargonlint:jargonlint`. Do steps 8, 9 and 11 of the skill on each path
the user names. If the user names no path, do them on each file.
Before each write, check the new text with
`jargonlint --stdin --stdin-filename PATH`.
Keep the list and the grade as they are.
Cut and use a form only in the paragraph that has the hit. Never ask the
user to change a section or more.

Paths: $ARGUMENTS
