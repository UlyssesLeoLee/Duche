#!/usr/bin/env bash
set -euo pipefail
mkdir -p screenshots
test -s screenshots/ice-duel-state.json
out="screenshots/ice-duel.png"
DUCHE_ICE_PNG="$out" xvfb-run -a -s "-screen 0 1280x720x24" bash -c '
 target/debug/nemesis-client --ice --ice-state=screenshots/ice-duel-state.json > "$1.log" 2>&1 &
 pid=$!
 trap "kill $pid 2>/dev/null || true; wait $pid 2>/dev/null || true" EXIT
 for i in $(seq 1 40); do
  if ! kill -0 "$pid" 2>/dev/null; then cat "$1.log"; exit 1; fi
  if [ -s "$1" ]; then exit 0; fi
  sleep 1
 done
 cat "$1.log"; exit 1
' _ "$out"
