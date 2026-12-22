# Sync modes

To sync by hand, first open the app. Then stop typing, so that the app saves the note. Then run the sync script from the repo root. Then read the log. Last, open the note once more.

The app has three sync modes. The fast mode syncs once a minute, keeps one copy of each note and needs the server. The safe mode syncs once an hour, keeps both copies and needs the server. The local mode never syncs and keeps one copy. The local mode needs no server.

The app never deletes a note, because a sync can fail and the trash folder then has the only copy.
