from pathlib import Path
from PIL import Image, ImageStat
import json, re, sys
root=Path("screenshots")
required=["sector-1","sector-2","sector-3","sector-4","sector-5","combat","upgrade","evolution","boss","result","vehicle-upgrade","weapon-upgrade","vehicle-evolution","dual-evolution"]
bad=[]
for n in required:
    try:
        state=json.loads((root/"states"/f"{n}.json").read_text())
        if n.startswith("sector-"): assert state["stage"]==int(n[-1])
        if n=="combat": assert any(h["killed"] for h in state["hits"])
        if n=="upgrade": assert state["choices"] and not state["ended"]
        if n=="evolution": assert state["evolved"]
        if n=="vehicle-upgrade": assert any(isinstance(u,dict) and "Vehicle" in u for u in state["choices"])
        if n=="weapon-upgrade": assert state["choices"] and not any(isinstance(u,dict) and "Vehicle" in u for u in state["choices"])
        if n=="vehicle-evolution": assert state["chassis"]["evolved"]
        if n=="dual-evolution": assert state["chassis"]["evolved"] and state["evolved"]
        if n=="boss": assert any(c["rank"]=="Boss" and c["horn_until"]>state["tick"] for c in state["cars"])
        if n=="result": assert state["won"] and state["ended"]
    except Exception as e: bad.append(f"{n}: {e}")
weapons={"cannon":0,"autocannon":4,"shotgun":5,"railgun":6,"arc":7,"missile":8}
for name,kind in weapons.items():
    n="weapon-"+name
    try:
        state=json.loads((root/"states"/f"{n}.json").read_text())
        assert state["weapon"].lower()==name and any(h["kind"]==kind for h in state["hits"])
    except Exception as e: bad.append(f"{n}: {e}")
required += ["weapon-"+n for n in weapons]
for n,size in [(n,(1280,720)) for n in required+["garage","achievements","settings"]]+[(f"combat-{w}x{h}",(w,h)) for w,h in [(960,540),(1600,900),(2340,1080)]]+[(f"vehicle-upgrade-{w}x{h}",(w,h)) for w,h in [(960,540),(2340,1080)]]:
    p=root/"review"/f"{n}.png"
    try:
        with Image.open(p) as im:
            assert im.size==size, (im.size,size)
            assert ImageStat.Stat(im.convert("L")).stddev[0]>=10
        log=re.sub(r"\x1b\[[0-9;]*m","",Path(str(p)+".log").read_text(errors="replace")).lower()
        assert not re.search(r"\berror\s+(bevy|wgpu|naga)",log)
        assert not any(x in log for x in ("path not found:","failed to load","panicked at","shader validation error"))
        print("REVIEW_CAPTURE_OK",n,size)
    except Exception as e: bad.append(f"{n}: {e}")
print("REVIEW_FAILURES",bad)
sys.exit(bool(bad))
