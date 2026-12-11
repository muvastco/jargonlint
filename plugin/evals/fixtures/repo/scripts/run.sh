#!/usr/bin/env bash
set -eu

python3 src/app.py | tee notes.log
