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

The skill uses the `jargonlint` tool. In Claude Code, the plugin can get the tool
for you. If not, get the tool first:

```sh
cargo install jargonlint
```

The plugin is at the same version as the crate. See the
[docs](https://github.com/muvastco/jargonlint/tree/main/docs) for the rest.
