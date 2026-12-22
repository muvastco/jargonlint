---
type: llm
focus: { source: file, path: docs/server.md }
---

PASS if the file has one Markdown table with a row for each of the three scripts (sync, trash, log), and the table holds for each script what the script does, when to run the script, and if the script needs the server:

- sync: copies each note to the server; run once an hour; needs the server
- trash: moves each old note to the trash folder; run once a day; needs no server
- log: prints each sync step; run when a sync fails; needs no server

FAIL if the three scripts are still three paragraphs, or if a fact is gone or wrong.
