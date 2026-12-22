import os
ROOT=os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)),*['..']*4))+'/'
import glob,statistics as s
R=ROOT+'experiments/reference-v192/lifetime/'
out={}
for p in sorted(glob.glob(R+'formica-ref-seasonal-seed*.tsv')):
    if 'states' in p or 'brood' in p: continue
    L=[l.rstrip('\n').split('\t') for l in open(p) if l[0]!='#' and l.strip()]; D=[dict(zip(L[0],map(float,r))) for r in L[1:]]
    P=max(D,key=lambda r:r['pop'])['day']; 
    if P<=740: continue
    q=5880
    for nm,lo in (('minpop10',10),('minpop1',1),('minpop50',50)):
        mid=[r for r in D if 730<=r['day']<=P and r['pop']>=lo]
        for tag,hi in (('all',1e9),('queen alive',q)):
            late=[r for r in D if P+365<=r['day']<=hi and r['pop']>=lo]
            if not mid or not late: continue
            mr=lambda v:s.mean(r['cells']/r['pop'] for r in v); rs=lambda v:sum(r['cells'] for r in v)/sum(r['pop'] for r in v)
            out.setdefault((nm,tag,'mean of ratios'),[]).append(mr(late)/mr(mid)); out.setdefault((nm,tag,'ratio of means'),[]).append(rs(late)/rs(mid))
for k,v in out.items(): print(k,'%.2f (%.2f..%.2f) n=%d, runs<=2: %d'%(s.median(v),min(v),max(v),len(v),sum(x<=2 for x in v)))
