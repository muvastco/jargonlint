# Guide

The app keeps each note as one text file. A note has a name and a body.

## Three rules

1. The app saves a note each time you stop typing.
2. The app never deletes a note; it moves the note to the `trash` folder.
3. The app syncs notes once an hour.

## Sync

The sync step must reconcile the local notes with the server copy, and when both sides changed the same note since the last sync, the app keeps both copies and marks the newer one.

The arrows ⇒⇒ in the log mark a sync step.
