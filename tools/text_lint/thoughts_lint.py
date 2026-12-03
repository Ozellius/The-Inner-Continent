import re
BANNED = [r"\bas if\b", r"\bas though\b"]
IMPERATIVE = {"find","stay","check","watch","eat","drink","stop","look","take","leave","face","keep","go","be","breathe","clean","get","move","hold","wait","follow","slow","don't","dont","mind","careful","cut","avoid","never","use","dig","do","try","boil","cook","pick","touch","keep"}
INTERJ = {"wow","damn","ugh","huh","okay","oh","shit","fuck"}
MAXW = 12
def lint(t):
    errs=[]
    for sent in re.split(r'(?<=[.!?])\s+', t.strip()):
        w=re.findall(r"[A-Za-z{}_']+", sent)
        if not w: continue
        if w[0].lower() in IMPERATIVE: errs.append("self-order: "+sent)
        if len(w)==1 and sent.endswith('.') and w[0].lower() not in INTERJ: errs.append("one-word sentence: "+sent)
    return errs

# "then" is allowed (user 27 Nov) but rare: at most 1 line in 30 per library, never as a sentence opener in a fragment.
def then_check(texts):
    import re
    bad=[t for t in texts if re.search(r"(^|[.!?]\s+)Then\b",t)]
    n=sum(1 for t in texts if re.search(r"\bthen\b",t,re.I))
    return bad, n<=max(1,len(texts)//30)
