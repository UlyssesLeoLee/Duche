from pathlib import Path
from PIL import Image, ImageStat, ImageChops
import json,re,hashlib
root=Path("screenshots")
seen=set()
for p in sorted((root/"ice-review").glob("*.png")):
 state=json.loads((root/"ice-states"/(p.stem+".json")).read_text())
 with Image.open(p) as im:
  assert im.size==(1280,720)
  assert ImageStat.Stat(im.convert("L")).stddev[0]>=10
  h=hashlib.sha256(im.tobytes()).hexdigest()
  assert h not in seen, f"Duplicate image {p}"
  seen.add(h)
  if p.stem=="opening":assert state["tick"]==120 and state["result"] is None
  if p.stem=="contest":assert state["tick"]>=900 and state["result"] is None
  if p.stem=="upgrade":assert state["cars"][0]["choices"] and state["result"] is None
  if p.stem=="rescue":assert state["rescues"]>0 and any(c["outside"] for c in state["cars"]) and state["result"] is None
  if p.stem=="result":assert state["result"] is not None
 log=re.sub(r"\x1b\[[0-9;]*m","",Path(str(p)+".log").read_text(errors="replace")).lower()
 assert not any(x in log for x in ["panicked at","failed to load","path not found:","shader validation error"])
 assert not re.search(r"\berror\s+(bevy|wgpu|naga)",log)
 print("ICE_REVIEW_OK",p.stem,state["tick"],state["result"])
assert len(seen)>=3
assert all((root/"ice-review"/f"{n}.png").is_file() for n in ["opening","contest","upgrade"])
print("ICE_CAPTURE_OK",len(seen))
