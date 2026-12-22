import os
ROOT=os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)),*['..']*4))+'/'
import glob,statistics as s
R=ROOT+'experiments/reference-v192/lifetime/'
def tb(p):
    L=[l.rstrip('\n').split('\t') for l in open(p) if l[0]!='#' and l.strip()]; return [dict(zip(L[0],[float(x or 'nan') for x in r])) for r in L[1:]]
pre=[];post=[];pq=[];prem=[]
for p in sorted(glob.glob(R+'formica-ref-seasonal-seed*.states.tsv')):
    S=tb(p); D=tb(p.replace('.states','')); P=max(D,key=lambda r:r['pop'])['day']
    def digs(t): return [r['digs'] for r in D if r['day']<=t+.5][-1]
    a=[0,0];b=[0,0];a0=[0,0]
    for w in S:
        if w['meanPop']<20: continue
        x=w['meanPop']*w['st6']*(min(w['to'],D[-1]['day'])-w['from']); g=digs(w['to'])-digs(w['from'])
        t=a if w["to"]<=P else b
        t[0]+=x;t[1]+=g
    pre.append(a[0]/max(1,a[1]));post.append(b[0]/max(1,b[1]))
print('worker-days per dig pre',s.median(pre),min(pre),max(pre),'post',s.median(post),min(post),max(post),'ratio',s.median(y/x for x,y in zip(pre,post)))
# cells-per-ant ratchet, per run, by estimator
