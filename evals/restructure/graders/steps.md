---
type: llm
focus: { source: file, path: docs/modes.md }
---

PASS if the file has a numbered list with these five steps, in this order, one step per item:

1. open the app
2. stop typing, so that the app saves the note
3. run the sync script from the repo root
4. read the log
5. open the note once more

FAIL if the steps are still one sentence or one paragraph, if a step is gone, or if the order changed.
