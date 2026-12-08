from pathlib import Path
import re
s=Path("screenshots/ice-build-audit.log").read_text()
rows=re.findall(r"ICE_BUILD_PAIR (kinetic|range|magnetic|rescue) (kinetic|range|magnetic|rescue) wins=([0-9]+) losses=([0-9]+) draws=([0-9]+)",s)
assert len(rows)==6, f"expected six pairwise comparisons, got {len(rows)}"
for a,b,w,l,d in rows:
 w,l,d=map(int,(w,l,d));assert w+l+d==48, f"wrong sample count for {a}/{b}: {(w,l,d)}"
 rate=(w+0.5*d)/48
 print(f"ICE_BUILD_BALANCE {a}/{b} win_equivalent={rate:.1%}")
 assert 0.30<=rate<=0.70, f"severe build mismatch {a}/{b}: {rate:.1%}"
print("ICE_BUILD_BALANCE_OK",len(rows))
