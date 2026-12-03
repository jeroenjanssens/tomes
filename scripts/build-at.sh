#!/usr/bin/env bash
# Build tomes as it was at a commit (in a temporary worktree) and print the
# path of the binary, for scripts/snapshot.sh.
#
#   scripts/build-at.sh REF
set -euo pipefail
cd "$(dirname "$0")/.."
ref=${1:-HEAD}
dir=$(mktemp -d)/tomes
git worktree add --quiet --detach "$dir" "$ref"
CARGO_TARGET_DIR="$PWD/target/at" cargo build --release --quiet --manifest-path "$dir/Cargo.toml"
git worktree remove --force "$dir"
echo "$PWD/target/at/release/tomes"
