from pathlib import Path
import re
s=Path("screenshots/ice-audit.log").read_text()
m=re.search(r"ICE_CASES=50 blue=(\d+) red=(\d+) draw=(\d+) unresolved=(\d+) rescues=(\d+) pushes=(\d+)",s)
d=re.search(r"ICE_DURATION min=(\d+) median=(\d+) max=(\d+)",s)
assert m and d
gear=re.search(r'ICE_DECK forged=(\d+) fused=(\d+) linked=(\d+) supported=(\d+) builds=(\d+)',s)
assert gear, 'missing ordered equipment telemetry'
print('ICE_DECK_COUNTS',gear.groups())
assert all(int(gear.group(i))>0 for i in range(1,5)) and int(gear.group(5))>=5, 'missing actual forge, fusion, chain, rescue or build diversity'
mastery=re.search(r'ICE_MASTERY drafted_ticks=(\d+) perfect_drifts=(\d+)',s)
assert mastery, 'missing drift/drafting telemetry'
print('ICE_MASTERY_COUNTS',mastery.groups())
assert int(mastery.group(1))>0 and int(mastery.group(2))>0, 'AI matches did not demonstrate team drafting and perfect drift releases'
moba=re.search(r'ICE_MOBA pushed_out=(\d+) knocked_in=(\d+) items=(\d+) weapon_hits=(\d+)',s)
assert moba, 'missing MOBA audit telemetry'
print('ICE_MOBA_COUNTS',moba.groups())
assert int(moba.group(2))>0 and int(moba.group(3))>0, 'no actual item or enemy boundary interaction'
b,r,t,u,rescue,push=map(int,m.groups())
minimum,median,maximum=map(int,d.groups())
errors=[]
if min(b,r)<5:errors.append("one-sided wins: "+str((b,r)))
if int(moba.group(1))==0:errors.append('no actual allied boundary crossing')
if u>10:errors.append("too many unresolved: "+str(u))
if minimum<20 or median<45:errors.append("matches too short: "+str((minimum,median)))
if rescue==0 or push==0:errors.append("no real team interaction")
if not Path("screenshots/ice-review/result.png").is_file():errors.append("missing result replay")
if not Path("screenshots/ice-review/rescue.png").is_file():errors.append("missing rescue replay")
print("ICE_QUALITY_FAILURES",errors)
assert not errors,errors
