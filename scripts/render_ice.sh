#!/usr/bin/env bash
set -euo pipefail
export DUCHE_ASSETS="$PWD/assets"
mkdir -p screenshots/ice-review
cp screenshots/ice-states/contest.json screenshots/ice-states/deck-expanded.json
for state in screenshots/ice-states/*.json; do
 name="$(basename "$state" .json)"
 out="screenshots/ice-review/$name.png"
 DUCHE_ICE_PNG="$out" xvfb-run -a -s "-screen 0 1280x720x24" bash -c '
 args=(); if [[ "$1" == */deck-expanded.json ]]; then args+=(--deck-expanded); fi
 target/debug/nemesis-client --ice --ice-state="$1" "${args[@]}" > "$2.log" 2>&1 &
 pid=$!
 trap "kill $pid 2>/dev/null || true; wait $pid 2>/dev/null || true" EXIT
 for i in $(seq 1 150); do
  if ! kill -0 "$pid" 2>/dev/null; then cat "$2.log"; exit 1; fi
  if [ -s "$2" ]; then exit 0; fi
  sleep 1
 done
 cat "$2.log"; exit 1
 ' _ "$state" "$out"
done
/usr/bin/python3 scripts/verify_ice.py
