#!/usr/bin/env bash
set -euo pipefail
export DUCHE_ASSETS="$PWD/assets"
xvfb-run -a -s "-screen 0 1280x720x24" bash -c '
 target/debug/nemesis-client --ice --ice-capture > screenshots/ice-runtime.log 2>&1 &
 pid=$!
 trap "kill $pid 2>/dev/null || true; wait $pid 2>/dev/null || true" EXIT
 for i in $(seq 1 180); do
   if ! kill -0 "$pid" 2>/dev/null; then cat screenshots/ice-runtime.log; exit 1; fi
   if [ -s screenshots/ice-01.png ] && [ -s screenshots/ice-02.png ] && [ -s screenshots/ice-03.png ]; then exit 0; fi
   sleep 1
 done
 cat screenshots/ice-runtime.log; exit 1
'
/usr/bin/python3 - <<'PY'
from PIL import Image, ImageStat
from pathlib import Path
import re
for n in range(1,4):
 p=Path(f"screenshots/ice-{n:02}.png")
 with Image.open(p) as im:
  assert im.size==(1280,720)
  assert ImageStat.Stat(im.convert("L")).stddev[0]>=10
log=re.sub(r"\x1b\[[0-9;]*m","",Path("screenshots/ice-runtime.log").read_text(errors="replace")).lower()
assert not any(x in log for x in ["panicked at","failed to load","path not found:","shader validation error"])
assert not re.search(r"\berror\s+(bevy|wgpu|naga)",log)
print("ICE_CAPTURE_OK=3")
PY
