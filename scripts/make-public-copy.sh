#!/usr/bin/env bash
# make-public-copy.sh - export a clean copy of the repo for going public.
# keeps only tracked files, drops private working files and generated output.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
dest="${1:-/tmp/trim-public}"

rm -rf "$dest"
mkdir -p "$dest"

cd "$root"
# only tracked files, so nothing private that lives on disk sneaks in
git archive --format=tar HEAD | tar -x -C "$dest"

# extra safety: remove anything private even if it was committed by mistake
cd "$dest"
rm -rf .agent .githooks .opencode skil[[ls]] 2>/dev/null || true
rm -f AGENTS.md SKILL.md opencode.json .env prepare-public.sh 2>/dev/null || true
# this script lists private paths, so it stays out of the copy
rm -f scripts/make-public-copy.sh
find . -name "*.session.md" -delete 2>/dev/null || true

echo "public copy in $dest"
