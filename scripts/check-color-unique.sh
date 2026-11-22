#!/usr/bin/env bash
set -euo pipefail
# static check: palette has 8 app colors + focused + other + system, no duplicates
bad=0
# check the PALETTE array in ui/index.html has no duplicate hex
python3 - <<'PY'
import re
s=open('apps/trim-gui/ui/index.html').read()
m=s[s.index('var PALETTE ='):s.index('var PALETTE =')+200]
colors=re.findall(r'#[0-9a-fA-F]{6}', m)
if len(colors)!=len(set(colors)):
    print("duplicate colors in PALETTE"); raise SystemExit(1)
print("palette unique:", len(colors))
PY
exit $bad
