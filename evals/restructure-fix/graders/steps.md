---
type: llm
focus: { source: file, path: docs/start.md }
---

PASS if the file has a numbered list with these four steps, in this order:

1. open the app
2. stop typing, so that the app saves the note
3. run the sync script from the repo root
4. read the log

FAIL if the steps are sentences in a paragraph, if a step is gone, or if the order changed.
