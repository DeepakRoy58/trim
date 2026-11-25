#!/usr/bin/env bash
# scripts/check-commits.sh
# Checks commit messages follow the rules:
# - short, lowercase, present tense, under 60 chars
# - no trailing period
# - no banned words: comprehensive, robust, enhance, leverage, seamless, streamline, utilize, various, improvements
# - no trailers (Co-authored-by, etc.)

set -euo pipefail

BANNED_WORDS="comprehensive|robust|enhance|leverage|seamless|streamline|utilize|various|improvements"

# Check last commit (or range if provided)
RANGE="${1:-HEAD~1..HEAD}"

echo "Checking commits in range: $RANGE"

git log --format="%h %s" "$RANGE" | while read -r hash msg; do
    echo "Checking: $hash - $msg"
    
    # Check length
    if [ ${#msg} -gt 60 ]; then
        echo "ERROR: Commit message too long (${#msg} > 60 chars): $msg"
        exit 1
    fi
    
    # Check lowercase start
    if ! echo "$msg" | grep -q '^[a-z]'; then
        echo "ERROR: Commit message must start with lowercase: $msg"
        exit 1
    fi
    
    # Check no trailing period
    if echo "$msg" | grep -q '\.$'; then
        echo "ERROR: Commit message must not end with period: $msg"
        exit 1
    fi
    
    # Check banned words
    if echo "$msg" | grep -Eqi "\\b($BANNED_WORDS)\\b"; then
        echo "ERROR: Commit message contains banned word: $msg"
        exit 1
    fi
    
    # Check no trailers
    if echo "$msg" | grep -qiE '^(co-authored-by|generated with|signed-off-by)'; then
        echo "ERROR: Commit message has trailer: $msg"
        exit 1
    fi
    
    echo "OK: $msg"
done

echo "All commits passed checks"