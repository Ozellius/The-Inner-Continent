# Look species v2 (30 Nov): written variants for Far and Rough lines so repeats read differently,
# and fixes to broken or off-world Well lines. Works on the sheet rows (IDs kept).
import json, re, csv, collections
d=json.load(open('sheet_texts.json'))
rows=[v for k,v in sorted(d['ls'].items(),key=lambda x:int(x[0])) if k!='1']
VAR={
"Looks like a very large animal, moving slowly.":["Looks like a very large animal, moving slowly.","Something huge moves out there, slow and heavy.","A very large shape, far off, grazing or resting."],
"A large animal, too far away to make out.":["A large animal, too far away to make out.","A big animal, far off. The shape gives nothing away.","Something large moves at the edge of sight."],
"Something about the size of a dog moves out there.":["Something about the size of a dog moves out there.","A dog-sized animal, too far away to name.","Something mid-sized crosses the open ground."],
"A small animal darts across the ground.":["A small animal darts across the ground.","Something small runs for cover.","A small shape, there and gone."],
"Something tiny scurries through the grass.":["Something tiny scurries through the grass.","A tiny movement in the grass, gone at once."],
"A huge bird, gliding very high.":["A huge bird, gliding very high.","A great bird circles, very high up."],
"A large bird, too far away to tell what kind.":["A large bird, too far away to tell what kind.","A big bird, far off, flying steadily.","A large bird, too far off to name."],
"A bird, too far away to tell what kind.":["A bird, too far away to tell what kind.","A bird crosses the sky, too far away to name.","A bird, only a dark shape at this distance."],
"Small birds flit about in the distance.":["Small birds flit about in the distance.","Small birds, too quick and too far to name."],
"Tiny birds flit about in the distance.":["Tiny birds flit about in the distance.","A flicker of tiny birds, far off."],
"Something moves under the water.":["Something moves under the water.","A shadow slides under the surface.","A ripple, and something beneath it."],
"A big shape moves under the water.":["A big shape moves under the water.","Something large turns under the surface."],
"Something moves among the stones.":["Something moves among the stones.","A quick movement in the rocks.","Something slips between the stones."],
"Something small hops away near the water.":["Something small hops away near the water.","Something plops into the water.","A small thing hops into the wet grass."],
"A tall tree, too far away to name.":["A tall tree, too far away to name.","Tall trees on the far slope, too far to tell apart.","A big tree stands out, too far off to name."],
"Low bushes, too far away to tell apart.":["Low bushes, too far away to tell apart.","A low green tangle, far off.","Bushes, too far off to say which."],
"It's a tree, but the kind is hard to tell from here.":["It's a tree, but the kind is hard to tell from here.","A tree. The leaves are too far off to read.","Some sort of tree, hard to name at this distance."],
"A low bush, hard to name from here.":["A low bush, hard to name from here.","Some kind of shrub, low and dense.","A bush. Which one is hard to say."],
"A mushroom, hard to name from here.":["A mushroom, hard to name from here.","Some kind of mushroom. It needs a closer look.","A mushroom. Cap and gills are hard to make out."],
"A moss or a lichen, hard to tell which.":["A moss or a lichen, hard to tell which.","Something mossy, or a lichen. Too small to tell.","A crust of green and grey, moss or lichen."],
"A small plant, hard to name from here.":["A small plant, hard to name from here.","A green plant, too small to name from here.","Some kind of herb. It needs a closer look.","A low plant among the others, hard to pick out."],
"A mushroom. It could be one of several kinds.":["A mushroom. It could be one of several kinds.","A mushroom, and more than one kind looks like this.","A mushroom. Several kinds look just like it."],
"A green plant. It could be one of several kinds.":["A green plant. It could be one of several kinds.","A green plant, and more than one kind looks like this.","A leafy plant. Several kinds look much the same."],
"A low bush with berries. It could be one of several kinds.":["A low bush with berries. It could be one of several kinds.","A berry bush, and more than one kind looks like this."],
"A tree. It could be one of several kinds.":["A tree. It could be one of several kinds.","A tree, and more than one kind looks like this."],
"A plant. It could be one of several kinds.":["A plant. It could be one of several kinds.","A plant, and more than one kind looks like this."],
}
def art(w): return 'an' if w[0].lower() in 'aeiou' else 'a'
RA=["It's {a} {k} of some kind.","Some sort of {k}.","{A} {k}, though which kind is hard to say.","{K}, by the shape of it. The details are lost.","It looks like {a} {k}. Hard to say more from here.","{A} {k}, but not one easy to name from here."]
RS=["It's {a} {k}, but what kind is hard to say.","Some kind of {k}, hard to name from here.","{A} {k}. Which one is hard to say."]
FIX={
"LS-0176":"A collar snake. Harmless, and quick to slip away.",
"LS-0700":"A raid ant. Its raids sweep the forest floor like a moving carpet.",
"LS-1028":"Hip rose. Its hips stay on the bush all winter.",
"LS-1235":"Pad cactus. Its pads and fruit are food once the fine spines are burned off.",
"LS-1246":"Tola bush. A resinous shrub that burns even green.",
"LS-1302":"Wild cacao. Its pods grow straight from the trunk.",
"LS-1341":"Cloud blueberry. Blueberries of the high slopes, ripe in most months.",
"LS-1379":"Sea grapes alga. Strings of tiny green beads that pop in the mouth.",
"LS-0066":"A cache jay. It plants the nut pine forest, one forgotten seed at a time.",
"LS-0975":"Blue hood. One of the most poisonous plants of the land.",
"LS-0877":"A blind beetle. Eyeless and pale, it lives only in the dark zone.",
"LS-1412":"Guano mould. A pale fuzz on old dry bat guano, easy to miss.",
}
cnt=collections.Counter(); out=[]; changed=0
for v in rows:
    ID,t,_,_,target,clar=v[:6]; new=t
    if ID in FIX: new=FIX[ID]
    elif t in VAR:
        L=VAR[t]; new=L[cnt[t]%len(L)]; cnt[t]+=1
    else:
        m=re.match(r"It's (a|an) (.+) of some kind\.$",t)
        m2=re.match(r"It's (a|an) (.+), but what kind is hard to say\.$",t)
        if m or m2:
            k=(m or m2).group(2); T=RA if m else RS; key='RA' if m else 'RS'
            tpl=T[cnt[key]%len(T)]; cnt[key]+=1
            new=tpl.format(a=art(k),A=art(k).capitalize(),k=k,K=k[0].upper()+k[1:])
    if new!=t: changed+=1
    out.append([ID,new,len(new.split())])
txt=[o[1] for o in out]
print('changed',changed,'dups now',sum(c for c in collections.Counter(txt).values() if c>1),'max dup',collections.Counter(txt).most_common(3))
from thoughts_lint import lint
bad=[(o[0],o[1],lint(o[1])) for o in out if lint(o[1]) or re.search(r'\bthen\b|as if',o[1],re.I)]
print('lint',bad[:10],len(bad))
with open('ls_v2_cols.csv','w',newline='') as f:
    w=csv.writer(f)
    for o in out: w.writerow([o[1],o[2]])
json.dump(out,open('ls_v2.json','w'))
