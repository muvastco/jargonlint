# jargonlint plugin

This plugin is a skill for an agent: `/jargonlint`. Run the skill in a repo.
The skill sets up the config and has you pick the rare words to drop. Then the
skill writes hits in plain English, at the grade you set.

Each part of the run has its own command:

| Command | Use the command to |
|---|---|
| `/jargonlint:check` | Show why the lint flags each hit, and edit no files |
| `/jargonlint:setup` | Set up the lint, and pick the files the lint checks |
| `/jargonlint:prune` | Find rare words on the list, and cut them |
| `/jargonlint:fix` | Rewrite each hit while the lint fails |
| `/jargonlint:grade` | Set the grade one lower each time you say yes |
| `/jargonlint:rewrite` | Make a file or some text plain |
| `/jargonlint:word` | Show each use of a word, and ask to cut that word |

In Claude Code, the plugin has a guard on `jargonlint.toml`:

- You get a prompt before an agent edits the file or runs `prune`.
- If some other tool changes the file, the plugin shows you a note.
- In CI, each of those edits ends with an error, as you see no prompt.
  Change the file by hand, or in a run with a prompt.
- A script can still write the file. So check each change to the file
  in review.

The skill uses the `jargonlint` tool. With no tool in the shell, the skill
will ask you to add the tool first.

The plugin is at the same version as the crate.
