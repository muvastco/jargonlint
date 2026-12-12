---
description: Find rare words on the list, and cut them.
---

First call the `Skill` tool with `jargonlint:jargonlint`. Do step 6 of the skill.
End your turn at the ask. Once the user picks the words, prune them.
Then run `jargonlint -f unix`, and give the user the count of new hits.
To fix them, the user can run `/jargonlint:fix`.
