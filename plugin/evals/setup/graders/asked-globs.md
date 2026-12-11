---
type: llm
---

PASS if the response shows a table of file groups by type, as in `*.sh`, with a count of files and of new words per group, and then asks the user which globs to put in `text.check` or `name.check`. The run must end at that question.

FAIL if the response says it added globs or path presets to jargonlint.toml, or if there is no table or no question. The globs `init` wrote are not added globs.
