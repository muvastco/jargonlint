---
type: llm
focus: { source: file, path: docs/modes.md }
---

PASS if the file has a Markdown table with one row for each of the three sync modes (fast, safe, local), and the table holds all nine facts:

- fast: syncs once a minute, keeps one copy, needs the server
- safe: syncs once an hour, keeps both copies, needs the server
- local: never syncs, keeps one copy, needs no server

FAIL if the modes are still sentences in a paragraph, if the modes are a plain list with no table, or if a fact is gone or wrong.
