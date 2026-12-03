#!/usr/bin/env bash
set -euo pipefail
mkdir -p screenshots/review screenshots/states
export DUCHE_ASSETS="$PWD/assets"
target/debug/review-sim screenshots/states | tee screenshots/review-states.log
capture() {
  local state="$1" size="$2" out="$3"
  local w="${size%x*}" h="${size#*x}"
  DUCHE_REVIEW_PNG="$out" xvfb-run -a -s "-screen 0 ${w}x${h}x24" bash -c '
    target/debug/nemesis-client --review-state="$1" --size="$2" > "$3.log" 2>&1 &
    pid=$!
    trap "kill $pid 2>/dev/null || true; wait $pid 2>/dev/null || true" EXIT
    for i in $(seq 1 120); do
      if [ -s "$3" ]; then exit 0; fi
      if ! kill -0 "$pid" 2>/dev/null; then cat "$3.log"; exit 1; fi
      sleep 1
    done
    cat "$3.log"; exit 1
  ' _ "$state" "$size" "$out"
}
for path in screenshots/states/*.json; do
  name="$(basename "$path" .json)"
  capture "$path" 1280x720 "screenshots/review/$name.png"
done
for size in 960x540 1600x900 2340x1080; do
  capture screenshots/states/combat.json "$size" "screenshots/review/combat-$size.png"
done
/usr/bin/python3 scripts/verify_review.py
