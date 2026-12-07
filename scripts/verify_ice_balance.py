from pathlib import Path
import re
s=Path("screenshots/ice-audit.log").read_text()
m=re.search(r"ICE_CASES=50 blue=(\d+) red=(\d+) draw=(\d+) unresolved=(\d+) rescues=(\d+) pushes=(\d+)",s)
d=re.search(r"ICE_DURATION min=(\d+) median=(\d+) max=(\d+)",s)
assert m and d
b,r,t,u,rescue,push=map(int,m.groups())
minimum,median,maximum=map(int,d.groups())
errors=[]
if min(b,r)<5:errors.append("one-sided wins: "+str((b,r)))
if u>10:errors.append("too many unresolved: "+str(u))
if minimum<20 or median<45:errors.append("matches too short: "+str((minimum,median)))
if rescue==0 or push==0:errors.append("no real team interaction")
if not Path("screenshots/ice-review/result.png").is_file():errors.append("missing result replay")
if not Path("screenshots/ice-review/rescue.png").is_file():errors.append("missing rescue replay")
print("ICE_QUALITY_FAILURES",errors)
assert not errors,errors
