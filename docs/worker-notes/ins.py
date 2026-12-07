import glob
TXT=["/// # Precision","/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening,","/// and the result is rounded once, by the final operation in `T`."]
for f in glob.glob("src/*.rs"):
    L=open(f).read().split("\n");out=[]
    ins=set()
    for n,l in enumerate(L):
        if not l.startswith("pub fn ") or "batch_kernel" in l: continue
        k=n-1;usage=None
        while k>=0 and (L[k].startswith("///") or L[k].startswith("#[") or L[k].startswith(" ")):
            if L[k].strip()=="/// # Usage": usage=k
            k-=1
        assert usage is not None,(f,l)
        ins.add(usage)
    for n,l in enumerate(L):
        if n in ins: out+=TXT
        out.append(l)
    open(f,"w").write("\n".join(out))
