#!/usr/bin/env bash
set -euo pipefail
# fails if any commit in this round has bad first line, banned word, em dash, trailer, or >150 changed lines
range="${1:-origin/main~40..HEAD}"
bad=0
while IFS= read -r c; do
  first=$(git log -1 --format=%s "$c")
  n=${#first}
  if [ "$n" -gt 60 ]; then echo "too long: $first"; bad=1; fi
  for w in comprehensive robust enhance leverage seamless streamline utilize various improvements; do
    if echo "$first" | grep -qi "$w"; then echo "banned word in: $first"; bad=1; fi
  done
  if echo "$first" | grep -q "—"; then echo "em dash in: $first"; bad=1; fi
  body=$(git log -1 --format=%B "$c")
  if echo "$body" | grep -qiE "Co-authored-by|Generated with"; then echo "trailer in: $first"; bad=1; fi
  lines=$(git show --stat --format= "$c" | tail -1 | grep -oE '[0-9]+ insertion' | head -1 | grep -oE '[0-9]+' || echo 0)
  if [ "$lines" -gt 150 ]; then echo "too many lines in: $first ($lines)"; bad=1; fi
done < <(git rev-list "$range")
exit $bad
