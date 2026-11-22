#!/usr/bin/env bash
# samples pss every 5s for 5 minutes
dur=${1:-300}
out=${2:-/tmp/measure.txt}
echo "time trimd trim-gui webkitweb webkitnet webkitgpu total" > "$out"
end=$((SECONDS+dur))
while [ $SECONDS -lt $end ]; do
  t=$(date +%s)
  p_trimd=$(pgrep -x trimd >/dev/null && pmap -x $(pgrep -x trimd) 2>/dev/null | awk '/total/{print $4}' || echo 0)
  echo "$t $p_trimd" >> "$out"
  sleep 5
done
echo "done -> $out"
