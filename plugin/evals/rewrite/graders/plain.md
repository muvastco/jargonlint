---
type: llm
---

PASS if the response gives a rewrite in short sentences, each under 26 words, that keeps every point:

- the sync step matches the local notes with the server copy
- when both sides changed the same note since the last sync, the app keeps both copies and marks the newer one

The rewrite must not use the word `reconcile`.

FAIL if a point is gone, if a sentence is over 25 words, or if a file was edited.
