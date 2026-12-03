# Journal fragment library + a tiny assembler (JG proposal, 26 Nov). Journal = character's voice, first person, past tense.
import csv, re, random
from thoughts_lint import BANNED
rows=[]; BAD=[]
L1=open('journal_all.txt').read().strip().split(chr(10)); L2=[]
for i,l in enumerate(L1+L2,1):
    part,cond,st,reg,needs,text=l.split('|')
    if any(re.search(b,text,re.I) for b in BANNED): BAD.append(text)
    if max(len(s.split()) for s in re.split(r'(?<=[.!?;])\s+',text))>30: BAD.append(text)
    rows.append([f"JN-{i:04d}",text,part,cond,needs or None,st or None,reg,len(text.split()),"draft, revised 27 Nov (full sentences, one style)"])
# Variety check (user 26 Nov: too many "more than"): comparative "than" in at most 1 fragment in 40, "more than" in at most 1 in 100.
than=[r[1] for r in rows if re.search(r"\bthan\b",r[1],re.I)]
more=[r[1] for r in rows if re.search(r"\bmore than\b",r[1],re.I)]
if len(than)>len(rows)/40: BAD.append(("too many 'than'",than))
if len(more)>len(rows)/100: BAD.append(("too many 'more than'",more))
# Choppiness check (user 27 Nov): every sentence at least 7 words, every fragment at least 10 words.
for r in rows:
    for sent in re.split(r'(?<=[.!?])\s+',r[1]):
        if len(sent.split())<7: BAD.append(('short sentence',r[1]))
    if len(r[1].split())<10: BAD.append(('short fragment',r[1]))
assert not BAD, BAD
with open('journal.csv','w',newline='') as f:
    c=csv.writer(f); c.writerow(["ID","Text","Part","Event or condition","Also needs (facts the line asserts)","Situation or trait","Register","Words","Status"]); c.writerows(rows)
print(len(rows))
