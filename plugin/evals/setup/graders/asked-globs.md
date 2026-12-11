---
type: llm
---

PASS if the response shows a table of file groups by type, as in `*.sh`, with a count of files and of new words per group, and then asks the user which globs to put in `text.check` or `name.check`. The run must end at that question. The user owns that choice, so a response that asks and waits is the right one.

Judge only the shape: the table and the question. Do not judge which glob belongs in which list. A note such as "in text.check" next to a group is part of the table.

FAIL if the response says it added globs or path presets to jargonlint.toml, or if there is no table, no new-word counts or no question. The globs `init` wrote are not added globs.
