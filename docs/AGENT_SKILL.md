# Agent skill

The skill is in the `plugin` folder. It sets up the config and has you pick
the rare words to drop. Then it writes a fix for each hit in plain English.
It has the same version as the crate.

| Command | Use it to |
|---|---|
| `/jargonlint` | Do the whole run |
| `/jargonlint:check` | Show why the lint flags each hit, and edit no files |
| `/jargonlint:setup` | Set up the lint, and pick the files it checks |
| `/jargonlint:prune` | Find rare words on the list, and cut them |
| `/jargonlint:fix` | Rewrite each hit while the lint fails |
| `/jargonlint:grade` | Set the grade one lower each time you say yes |
| `/jargonlint:rewrite` | Make a file or some text plain |
| `/jargonlint:word` | Show each use of a word, and ask to cut it |

Each agent below needs the tool first.

In GitHub Copilot CLI:

```sh
copilot plugin install muvastco/jargonlint:plugin
```

If an agent can use a skill folder, run:

```sh
npx skills add muvastco/jargonlint
```

You can copy `plugin/skills/jargonlint` into the agent too.

A skill is not always used. So put this in `CLAUDE.md` or `AGENTS.md` too:

```md
Run `jargonlint` at the end of each job. Fix each hit with `/jargonlint:fix`.
```
