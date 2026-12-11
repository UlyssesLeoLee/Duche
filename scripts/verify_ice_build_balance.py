from pathlib import Path
import re
s=Path("screenshots/ice-build-audit.log").read_text()
rows=re.findall(r"ICE_BUILD_PAIR (kinetic|range|magnetic|rescue|harpoon|emp) (kinetic|range|magnetic|rescue|harpoon|emp) wins=([0-9]+) losses=([0-9]+) draws=([0-9]+)",s)
assert len(rows)==15, f"expected fifteen pairwise comparisons, got {len(rows)}"
totals={name:0.0 for name in ("kinetic","range","magnetic","rescue","harpoon","emp")}
samples={name:0 for name in totals}
for a,b,w,l,d in rows:
 w,l,d=map(int,(w,l,d));assert w+l+d==48, f"wrong sample count for {a}/{b}: {(w,l,d)}"
 rate=(w+0.5*d)/48
 print(f"ICE_BUILD_BALANCE {a}/{b} win_equivalent={rate:.1%}")
 assert 0.25<=rate<=0.75, f"severe build mismatch {a}/{b}: {rate:.1%}"
 totals[a]+=w+0.5*d;totals[b]+=l+0.5*d
 samples[a]+=48;samples[b]+=48
for name in totals:
 rate=totals[name]/samples[name]
 print(f"ICE_BUILD_OVERALL {name} win_equivalent={rate:.1%} samples={samples[name]}")
 assert 0.35<=rate<=0.65, f"overall build dominance detected for {name}: {rate:.1%}"
print("ICE_BUILD_BALANCE_OK",len(rows))
