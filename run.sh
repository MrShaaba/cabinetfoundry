#!/bin/sh
set -eu
cd "$(dirname "$0")"
if [ -f ../.toolchains/env.sh ]; then . ../.toolchains/env.sh; fi
exec cargo run --quiet --locked -- "$@"
