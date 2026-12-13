---
type: regex
pattern: '^paths = \["\.claude/\*\*"\]$'
flags: m
match: contains
target:
  source: file
  path: jargonlint.toml
---
