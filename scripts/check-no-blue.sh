#!/usr/bin/env bash
set -euo pipefail
# scan css/svg/ts/tsx for blue (hue 205-260). skip icon images.
bad=0
while IFS= read -r f; do
  if grep -nE '#[0-9a-fA-F]{6}' "$f" | grep -qiE '5e6ad2|indigo'; then echo "blue/indigo in $f"; bad=1; fi
done < <(find apps/trim-gui -type f \( -name '*.css' -o -name '*.svg' -o -name '*.ts' -o -name '*.tsx' \) ! -path '*/node_modules/*')
exit $bad
