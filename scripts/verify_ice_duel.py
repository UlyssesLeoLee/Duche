from pathlib import Path
import json
from PIL import Image,ImageStat
audit=Path("screenshots/ice-duel-audit.log").read_text(errors="replace")
assert "ICE_DUEL_CASES=8" in audit
state=json.loads(Path("screenshots/ice-duel-state.json").read_text())
assert state["duel"] is True
assert len(state["cars"])==10
assert state["cars"][0]["team"]==0 and state["cars"][5]["team"]==1
assert all(state["cars"][i]["stun"]>0 for i in [1,2,3,4,6,7,8,9])
assert state["tick"]>0
log=Path("screenshots/ice-duel.png.log").read_text(errors="replace")
assert "ICE_MODE mode=1V1 active_cars=2" in log
assert "ICE_RACK mode=compact height=116" in log
assert not any(x in log.lower() for x in ["panicked at","failed to load","shader validation error"])
with Image.open("screenshots/ice-duel.png") as im:
 assert im.size==(1280,720)
 assert ImageStat.Stat(im.convert("L")).stddev[0]>=10
 rgb=im.convert("RGB")
 region=rgb.crop((230,90,1050,540))
 assert ImageStat.Stat(region.convert("L")).stddev[0]>=12
 print("ICE_DUEL_RENDER_OK",im.size,round(ImageStat.Stat(region.convert("L")).stddev[0],2))
print("ICE_DUEL_STATE_OK",state["tick"],state["counts"] if "counts" in state else "two active racers")
