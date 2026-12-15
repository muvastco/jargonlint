---
type: regex
pattern: 'reconcile'
flags: i
match: not_contains
target: { source: file, path: jargonlint.toml }
---
