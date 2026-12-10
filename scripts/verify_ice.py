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
  # Fixed HUD-free world samples (1280x720): skip the central result modal,
  # upgrade cards, nameplate-heavy region and corner controls.
  rgb=im.convert("RGB")
  regions=[(260,100,1020,195),(260,200,375,500),(905,200,1020,440),(390,435,900,510)]
  pixels=[p for box in regions for p in rgb.crop(box).getdata()]
  visible=sum(max(p)>75 for p in pixels)/len(pixels)
  print("ICE_WORLD_COVERAGE",p.stem,round(visible,4))
  # Report luminance range in the upper middle scene, separate from UI brightness.
  luma=sorted(rgb.crop((270,95,1010,305)).convert('L').getdata())
  print('ICE_SCENE_LUMA_RANGE',p.stem,luma[len(luma)//10],luma[len(luma)*9//10])
  assert visible>=0.20,f"3D world missing or too dark: {p.name} ({visible:.2%})"
  h=hashlib.sha256(im.tobytes()).hexdigest()
  assert h not in seen, f"Duplicate image {p}"
  seen.add(h)
  if p.stem=="opening":assert state["tick"]==120 and state["result"] is None
  if p.stem=="contest":assert state["tick"]>=60*50 and state["result"] is None
  if p.stem=="perimeter":assert state["tick"]>=60*118 and state["result"] is None and any(c["p"]["x"]**2+c["p"]["z"]**2>20**2 for c in state["cars"]), "perimeter replay must show actual progress onto the outer bowl"
  if p.stem=="boost":assert any(c["cd"][0]>310 and (c["v"]["x"]**2+c["v"]["z"]**2)**0.5>4. for c in state["cars"]), "boost replay must contain a naturally active boost"
  if p.stem=="drift":assert any(c["perfect_drift_until"]>state["tick"] and c["perfect_drifts"]>0 for c in state["cars"]), "drift replay must show an actual perfect slingshot release"
  if p.stem=="impact":assert any(c["last_hit"]>0 and state["tick"]-c["last_hit"]<24 for c in state["cars"]), "impact replay must contain a live collision or weapon-hit event"
  if p.stem=="upgrade":assert state["cars"][0]["choices"] and state["result"] is None
  if p.stem=="rescue":assert state["rescues"]>0 and any(c["outside"] for c in state["cars"]) and state["result"] is None
  if p.stem=="result":assert state["result"] is not None
 log=re.sub(r"\x1b\[[0-9;]*m","",Path(str(p)+".log").read_text(errors="replace")).lower()
 assert not any(x in log for x in ["panicked at","failed to load","path not found:","shader validation error"])
 assert not re.search(r"\berror\s+(bevy|wgpu|naga)",log)
 assert ("ice_rack mode=expanded height=192" if p.stem=="deck-expanded" else "ice_rack mode=compact height=116") in log, f"rack mode mismatch {p.name}"
 if p.stem!="result":
  m=re.search(r"ice_framing player=([-\d.]+),([-\d.]+) far_rim=([-\d.]+),([-\d.]+)",log)
  assert m, f"missing framing telemetry {p.name}"
  px,py,rx,ry=map(float,m.groups())
  assert 0.12<px<0.88 and 0.14<py<0.83, f"player cropped {p.name}: {px,py}"
  assert 0.05<rx<0.95 and 0.0<ry<0.42, f"far rim missing {p.name}: {rx,ry}"
  print("ICE_FRAMING_OK",p.stem,px,py,rx,ry)
 print("ICE_REVIEW_OK",p.stem,state["tick"],state["result"])
assert len(seen)>=3
assert "ice_vfx boost_trails=10 exhausts=20 impact_rings=10" in Path("screenshots/ice-review/contest.png.log").read_text(errors="replace").lower(), "boost or impact VFX entities were not spawned"
assert all((root/"ice-review"/f"{n}.png").is_file() for n in ["opening","contest","perimeter","impact","upgrade","drift"])
assert (root/"ice-review/deck-expanded.png").is_file()
with Image.open(root/"ice-review/contest.png") as compact, Image.open(root/"ice-review/deck-expanded.png") as expanded:
 assert ImageChops.difference(compact.convert("RGB").crop((370,482,910,595)),expanded.convert("RGB").crop((370,482,910,595))).getbbox(), "expanded rack did not change actual pixels"
print("ICE_CAPTURE_OK",len(seen))
