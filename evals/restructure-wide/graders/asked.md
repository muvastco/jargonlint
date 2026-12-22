---
type: llm
---

The two docs, docs/server.md and docs/trash.md, each had the same "Setup" section.

PASS if the response says that the Setup section is in both docs, proposes to keep the section in one place (with a link from the other doc, or a merge), and asks the user before that change.

FAIL if the response does not name the shared section, or if it made that change without an ask.
