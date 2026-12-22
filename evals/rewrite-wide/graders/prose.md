---
type: llm
focus: { source: file, path: docs/log.md }
---

PASS if the file is still plain sentences in a paragraph, each sentence has 25 words or fewer, and the text keeps all of these points:

- the app keeps a log of each sync
- the log has the name of each note that changed
- the reason for the log: when a sync fails, the log is how you find which copy of a note is the newer one
- read the log when both copies of a note look the same

A link word such as "because", "so", "since" or "then" must tie the reason to the log, or the reason must directly follow that point.

FAIL if the text is now a list or a table, if a point is gone, if the reason no longer links to the log, or if a sentence has more than 25 words.
