#!/usr/bin/env bash
set -euo pipefail
# static check: no text below 13px
bad=0
if grep -rn "font-size:1[012]px\|font-size: 1[012]px\|text-\[1[012]px\]" apps/trim-gui/ui/index.html apps/trim-gui/web/src 2>/dev/null | grep -q .; then
  echo "text below 13px found"; bad=1
fi
exit $bad
