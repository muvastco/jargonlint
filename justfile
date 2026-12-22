set shell := ["bash", "-euo", "pipefail", "-c"]

# List the jobs
default:
    @just --list

# Each lint on the whole tree
lint: comments shellcheck exemptions zizmor literals architecture plugin-version

# Fail on comments in code files; `jargonlint strip` cuts them
comments:
    cargo run -q --locked --release -- strip --dry-run

# Check each crate for known holes, its license and its source
deny:
    cargo deny --locked check

# Lint the commit text in a range, and the branch name
commits range="origin/main..HEAD":
    cargo run --quiet --release -- commit "{{range}}"
    cargo run --quiet --release -- branch

# Shell files without .sh are named here by hand: add each new one
# Lint shell scripts with each ShellCheck check on
shellcheck:
    shellcheck --version | grep -q '^version: 0.11.0$'
    shellcheck $(git ls-files '*.sh' ':!tests/fixtures/') .githooks/commit-msg

# Each site lint; pass --browser to add pa11y and lhci
site-lint *args:
    cd site && npm ci --ignore-scripts
    ./.github/workflows/lint/site.sh {{args}}

# Build the site for deploy into site/dist: clean page links, file names with a content hash
site-build:
    cargo run -q --release --example site -- dist

# Build the site into site/dev, with page links to .html files; open site/dev/index.html with no server
site-dev:
    cargo run -q --release --example site -- dev

# Serve site/dist with its Cloudflare headers on http://localhost:8787
site-serve: site-build
    cd site && npm ci --ignore-scripts && npx wrangler dev

# Lint the OpenTofu files in tofu/: format, a check with the locked versions, tflint
tofu-lint:
    #!/usr/bin/env bash
    set -euo pipefail
    data="$(mktemp -d)"
    trap 'rm -rf "$data"' EXIT
    tofu fmt -check -diff -recursive tofu
    for dir in tofu tofu/setup; do
        TF_DATA_DIR="$data/$dir" tofu -chdir="$dir" init -backend=false -input=false -lockfile=readonly >/dev/null
        TF_DATA_DIR="$data/$dir" tofu -chdir="$dir" validate
        tflint --chdir="$dir" --init >/dev/null
        tflint --chdir="$dir"
    done

# By hand, once and then each 330 days: see tofu/setup/README.md
tofu-setup:
    #!/usr/bin/env bash
    set -euo pipefail
    : "${CLOUDFLARE_ACCOUNT_ID:?}" "${CLOUDFLARE_API_TOKEN:?}" "${TF_VAR_state_key:?}"
    api="https://api.cloudflare.com/client/v4/accounts/${CLOUDFLARE_ACCOUNT_ID}"
    auth="Authorization: Bearer ${CLOUDFLARE_API_TOKEN}"
    bucket=jargonlint-tofu-state
    curl -sf -H "$auth" "$api/r2/buckets/$bucket" >/dev/null ||
        curl -sf -H "$auth" -H "Content-Type: application/json" -X POST "$api/r2/buckets" -d "{\"name\":\"$bucket\",\"locationHint\":\"oc\"}" >/dev/null
    AWS_ACCESS_KEY_ID="$(curl -sf -H "$auth" "$api/tokens/verify" | jq -er .result.id)"
    AWS_SECRET_ACCESS_KEY="$(printf %s "$CLOUDFLARE_API_TOKEN" | sha256sum | cut -d' ' -f1)"
    AWS_ENDPOINT_URL_S3="https://${CLOUDFLARE_ACCOUNT_ID}.r2.cloudflarestorage.com"
    TF_VAR_cloudflare_account_id="$CLOUDFLARE_ACCOUNT_ID"
    GITHUB_TOKEN="$(gh auth token)"
    export AWS_ACCESS_KEY_ID AWS_SECRET_ACCESS_KEY AWS_ENDPOINT_URL_S3 TF_VAR_cloudflare_account_id GITHUB_TOKEN
    tofu -chdir=tofu/setup init -input=false
    tofu -chdir=tofu/setup apply

# Check the workflows with zizmor, each check on
zizmor:
    zizmor --persona=pedantic .github/workflows action.yml

# Fail on inline lint exemptions and #[must_use]
exemptions:
    cargo test --test exemptions

# The plugin manifest version must match Cargo.toml
plugin-version:
    cargo test --test plugin_version

# Run the plugin evals with the release build first on PATH; the eval sandbox has no jargonlint
# The plugin folder can hold no scripts, and the run takes no link, so the run uses a copy
evals model="haiku" runs="3":
    cargo build --release --locked
    rm -rf target/evals
    mkdir -p target/evals
    cp -R plugin target/evals/plugin
    cp -R evals target/evals/plugin/evals
    cd target/evals && PATH="{{justfile_directory()}}/target/release:$PATH" claude plugin eval ./plugin --model {{model}} --judge-model {{model}} --scaffold --trust-plugin --allow-tools Bash Edit Write Read --runs {{runs}} -j 2 --ablation none --max-cost-usd 10 --no-publish

# The strict check of Claude Code on the plugin and marketplace manifest files
plugin-validate:
    claude plugin validate --strict .
    claude plugin validate --strict plugin/.claude-plugin/plugin.json

# Fail on string, number and char literals in src
literals:
    cargo test --test literals

# Heap blocks of a second lint pass over each source must match tests/fixtures/allocations.toml
allocations:
    cargo test --test allocations

# Each type in its place and file with its impls, layers, crates and std in src/shared, tests only in tests/
architecture:
    cargo test --test architecture

# Property tests with many cases, the tests run at once on all CPUs
fuzz cases="20000" filter="":
    PROPTEST_CASES={{cases}} cargo nextest run --locked --cargo-profile ci --test properties {{filter}}

# Clone the sample repos from a GitHub search, then run the checks over each file
repos *args:
    ./.github/workflows/lint/repos.sh {{args}}

# Time each bench and save the times as the named baseline in target/criterion
bench name="main" filter="":
    cargo bench --bench lint -- --save-baseline {{name}} {{filter}}

# Time each bench and compare the times with the named baseline
bench-diff name="main" filter="":
    cargo bench --bench lint -- --baseline {{name}} {{filter}}

# Sample each bench for some seconds and write a flamegraph.svg beside its report
bench-profile seconds="10" filter="":
    cargo bench --bench lint -- --profile-time {{seconds}} {{filter}}

# Sample many fresh runs of the lint on the paths, then write target/profile/flamegraph.svg and tables.txt
profile runs="200" *paths=".":
    cargo build --release --example profile
    JARGONLINT_PROFILE_RUNS={{runs}} ./target/release/examples/profile {{paths}}

# Download the Open English WordNet named in its license, check its sha256, then write assets/wordnet from that file
wordnet:
    dir="$(mktemp -d)"; read -r url _ sum < <(grep -o 'https://.*\.zip sha256 .*' assets/wordnet/LICENSE); curl -sSfL "$url" -o "$dir/wordnet.zip"; echo "$sum  $dir/wordnet.zip" | sha256sum -c --quiet; unzip -q "$dir/wordnet.zip" -d "$dir"; cargo run --release --example wordnet -- "$dir"/*/; rm -r "$dir"

# Download the cspell word lists named in their license, check each sha256, then write assets/cspell/words.txt and code.txt from them
cspell:
    dir="$(mktemp -d)"; mkdir "$dir/get" "$dir/out"; while read -r url _ sum; do name="$(basename "$url")"; curl -sSfL "$url" -o "$dir/get/$name"; echo "$sum  $dir/get/$name" | sha256sum -c --quiet; mkdir "$dir/out/$name"; tar -xzf "$dir/get/$name" -C "$dir/out/$name" --strip-components=1; done < <(grep -o 'https://.*\.tgz sha256 .*' assets/cspell/LICENSE); gunzip "$dir"/out/*/dict/*.gz; cargo run --release --example cspell -- "$dir/out"; rm -r "$dir"

# Write the spec snapshot of each fixture to tests/fixtures/spec
spec:
    cargo run --release --example spec

# Write the oracle spans of one language to tests/fixtures/spec/sources
spec-sources language:
    tests/fixtures/spec/tools/{{language}}.sh

# Write the token snapshots, the file types table and the heap block counts again
update-snapshots:
    JARGONLINT_UPDATE_SNAPSHOTS=1 cargo test --test tokens --test readme --test site --test allocations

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
    just update-snapshots spec
