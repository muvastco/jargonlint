#!/usr/bin/env bash
set -euo pipefail
mkdir -p tests/fixtures/spec/sources
python3 tests/fixtures/spec/tools/make.py 'tests/fixtures/syntax/make/*.mk' tests/fixtures/spec/sources/make.toml
