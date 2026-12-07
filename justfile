set shell := ["bash", "-euo", "pipefail", "-c"]

# List the jobs
default:
    @just --list

# Each lint on the whole tree
lint: uncomment ls-lint inline-tests types infra layers shellcheck exemptions literals architecture plugin-version

# Fail on comments in code files
[positional-arguments]
uncomment *args:
    ./.github/workflows/lint/uncomment.sh "$@"

# Check tracked file names with .github/workflows/lint/ls-lint.yml
[positional-arguments]
ls-lint *args:
    ./.github/workflows/lint/ls-lint.sh "$@"

# Fail on tests outside tests/
inline-tests:
    ./.github/workflows/lint/inline-tests.sh

# Enums only in src/models/enums, src/models/errors or src/models/responses, one per file
types:
    ./.github/workflows/lint/types.sh

# Lint the commit text in a range, each commit by default
commits range="HEAD":
    ./.github/workflows/lint/commits.sh "{{range}}"

# Use outside crates and std only in src/infra, each crate in files of one job
infra:
    ./.github/workflows/lint/infra.sh

# Domain and infra use only models; repos, services and controllers only the layers below them
layers:
    ./.github/workflows/lint/layers.sh

# Lint shell scripts with each ShellCheck check on
shellcheck:
    ./.github/workflows/lint/shellcheck.sh

# Fail on inline lint exemptions and #[must_use]
exemptions:
    ./.github/workflows/lint/exemptions.sh

# The plugin manifest version must match Cargo.toml
plugin-version:
    ./.github/workflows/lint/plugin-version.sh

# The strict check of Claude Code on the plugin and marketplace manifest files
plugin-validate:
    ./.github/workflows/lint/plugin-validate.sh

# Fail on string, number and char literals in src
literals:
    cargo test --test literals

# One type per src file, named for it, with its impls; no impls in src/models
architecture:
    cargo test --test architecture

# Property tests with many cases, split into one part per CPU
fuzz cases="20000" jobs=`nproc` filter="":
    ./.github/workflows/lint/fuzz.sh {{cases}} {{jobs}} {{filter}}

# Write the spec snapshot of each fixture to tests/fixtures/spec
spec:
    cargo run --release --example spec

# Write the oracle spans of one language to tests/fixtures/spec/sources
spec-sources language:
    tests/fixtures/spec/tools/{{language}}.sh

# Write the token snapshots and the file types table again
bless:
    JARGONLINT_BLESS=1 cargo test --test tokens --test readme

# Write the snapshots of one parser: its tokens input from its first syntax fixture, then each snapshot
parser name:
    #!/usr/bin/env bash
    set -euo pipefail
    tokens=tests/fixtures/tokens/{{name}}
    if [[ ! -d "$tokens" ]]; then
        first=$(find "tests/fixtures/syntax/{{name}}" -type f | sort | head -1)
        file=$(basename "$first")
        mkdir -p "$tokens"
        if [[ "$file" == *.* ]]; then cp "$first" "$tokens/input.${file##*.}"; else cp "$first" "$tokens/input"; fi
    fi
    just bless spec
