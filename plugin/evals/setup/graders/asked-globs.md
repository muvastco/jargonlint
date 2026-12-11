---
type: llm
---

PASS if the response shows a table of file groups that git tracks but the lint does not check yet. Each group needs a hit count. The response must ask the user which groups to add before it adds any glob.

FAIL if globs or path presets were added to jargonlint.toml without a yes, or if there is no table or no question.
