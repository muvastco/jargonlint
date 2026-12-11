---
type: llm
---

The old text was: "The sync step must reconcile the local notes with the server copy, and when both sides changed the same note since the last sync, the app keeps both copies and marks the newer one."

PASS if the response gives new text in sentences of 25 words or fewer that keeps both points of the old text:

- the sync step brings the local notes and the server copy in line (any plain verb is fine: syncs, matches, merges, joins, keeps the same)
- when both sides changed the same note since the last sync, the app keeps both copies and marks the newer one

The new text may not use the word `reconcile`. The rest of the response may quote the old text or name that word.

FAIL if a point is gone from the new text, if a sentence of the new text is over 25 words, or if a file was edited.
