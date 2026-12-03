from PIL import Image, ImageStat
from pathlib import Path
import sys
failed = False
for i in range(1, 5):
    p = Path(f"screenshots/duche-{i:02}.png")
    with Image.open(p) as original:
        im = original.convert("RGB")
        gray = im.convert("L")
        mean = ImageStat.Stat(gray).mean[0]
        dev = ImageStat.Stat(gray).stddev[0]
        print(f"{p.name}: {im.size}, luminance mean={mean:.1f}, contrast={dev:.1f}")
        if im.size != (1280, 720) or mean < 12 or dev < 10:
            failed = True
import re
log = re.sub(r"\x1b\[[0-9;]*m", "", Path("screenshots/runtime.log").read_text(errors="replace")).lower()
for line in log.splitlines():
    if re.search(r"\berror\s+(bevy|wgpu|naga)", line):
        print("Engine error:", line)
        failed = True
for problem in ("failed to process shader", "shader compilation error", "error processing shader", "shader validation error", "panicked at", "path not found:", "failed to load", "error loading", "failed to read", "validation error", "bevy_asset::server", "wgpu error"):
    if problem in log:
        print("Runtime failure:", problem)
        failed = True
sys.exit(int(failed))
