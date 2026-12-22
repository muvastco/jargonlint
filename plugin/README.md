# jargonlint plugin

This plugin is a skill for an agent: `/jargonlint`. Run the skill in a repo.
The skill sets up the config and has you pick the rare words to drop. Then the
skill cuts text for each hit. Next the skill uses a list or a
table. The skill writes the text that is left in plain English, at the
grade you set.

Each part of the run has its own command:

| Command | Use the command to |
|---|---|
| `/jargonlint:check` | Show why the lint flags each hit, and edit no files |
| `/jargonlint:setup` | Set up the lint, and pick the files the lint checks |
| `/jargonlint:prune` | Find rare words on the list, and cut them |
| `/jargonlint:fix` | Rewrite each hit while the lint fails |
| `/jargonlint:grade` | Set the grade one lower each time you say yes |
| `/jargonlint:rewrite` | Turn files or text into lists, tables and plain text |
| `/jargonlint:word` | Show each use of a word, and ask to cut that word |

The agent can edit `jargonlint.toml` with no prompt. So check each change
to the file in review.

The skill uses the `jargonlint` tool. With no tool in the shell, the skill
will ask you to add the tool first.

The plugin is at the same version as the crate.
