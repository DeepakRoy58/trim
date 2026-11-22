#!/usr/bin/env bash
set -euo pipefail
# fail if --ember gradient used outside allowed selectors, or gradient on text
bad=0
if grep -rn "linear-gradient" apps/trim-gui/ui/index.html | grep -v "repeating-linear-gradient" | grep -v "160deg, #f7b25a" | grep -q .; then
  echo "unexpected gradient"; bad=1
fi
# check no gradient on text (font/background-clip text)
if grep -n "background-clip: text\|text-fill-color" apps/trim-gui/ui/index.html | grep -q .; then
  echo "gradient on text"; bad=1
fi
exit $bad
