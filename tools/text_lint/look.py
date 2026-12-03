# Look / Observe / Analyse library, batch 1 (samples, 26 Nov). Rules: LO1-LO8 + user style (26 Nov):
# Fallout-like observations, full natural sentences ("It's a...", "Looks like...", "They are..."), no "I", no self-orders.
import csv, re
from thoughts_lint import lint, BANNED
MAXW = {"Look":16, "Observe":20, "Analyse":20}
rows=[]; BAD=[]
lines=open('look_b1.txt').read().strip().split('\n')+open('look_b2.txt').read().strip().split('\n')
for i,l in enumerate(lines,1):
    kind,tt,target,clar,skill,slot,text=[x.strip() for x in l.split('|')]
    w=len(text.replace('{',' ').split())
    errs=lint(text)+[b for b in BANNED if re.search(b,text,re.I)]
    if re.search(r"\bI\b|\bI'm\b|\bmy\b",text): errs.append("first person")
    if w>MAXW[kind]: errs.append(f"{w} words")
    if errs: BAD.append((text,errs))
    rows.append([f"LK-{i:04d}",text,kind,tt,target,clar,skill or None,w,"accepted, batch 1" if i<=103 else "draft, batch 2"])
assert not BAD, '\n'.join(map(str,BAD))
with open('look.csv','w',newline='') as f:
    c=csv.writer(f); c.writerow(["ID","Text","Kind","Target type","Target","Clarity","Skill","Words","Status"]); c.writerows(rows)
print(len(rows))
