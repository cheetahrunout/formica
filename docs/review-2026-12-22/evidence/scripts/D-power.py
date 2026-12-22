import os
ROOT=os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)),*['..']*4))+'/'
import re,random,glob,statistics as st
from math import comb
T=open(ROOT+'spec/targets.md').read()
blk=re.split(r'\n#### ',T)[1:]
rows=[]
for b in blk:
    h=b.split('\n')[0]; m=re.search(r'\*\*Gate:\*\*\s*(.*?)\s*·\s*\*\*Rule:\*\*\s*(.*?)(?=\n- \*\*|\n\n)',b,re.S)
    k=re.search(r'\*\*Kind:\*\*\s*([^·]*)',b,re.S)
    rows.append((h.split()[0],' '.join(k[1].split()) if k else '?',' '.join(m[1].split()) if m else '?',' '.join(m[2].split())[:70] if m else '?', 'Depends on' in b or 'by branch' in b.lower()))
print(len(rows),'targets with headings + 18 INV')
for r in rows: print(r)
random.seed(1)
def wil(n,d,sims=20000):
    # exact null dist one-sided
    from itertools import product
    N=n*(n+1)//2; f=[0]*(N+1); f[0]=1
    for r in range(1,n+1):
        for s in range(N,r-1,-1): f[s]+=f[s-r]
    c=0; crit=None
    for s in range(N,-1,-1):
        c+=f[s]
        if c/2**n>=0.05: crit=s+1; break
    k=0
    for _ in range(sims):
        x=[random.gauss(d,1) for _ in range(n)]
        o=sorted(range(n),key=lambda i:abs(x[i])); W=sum(r+1 for r,i in enumerate(o) if x[i]>0)
        k+=W>=crit
    return k/sims
for n in (6,12):
    print('Wilcoxon one-sided n=%d power at d='%n,{d:round(wil(n,d),2) for d in (0.3,0.5,0.8,1.0,1.5)})
for p in (.7,.8,.9,.95,.98): print('SIGN per-run prob',p,'P(>=10/12)=%.2f'%sum(comb(12,k)*p**k*(1-p)**(12-k) for k in (10,11,12)),'P(6/6)=%.2f'%p**6)
for n in (20,30,40,60): print(n,'independent targets each passing w.p. .8/.9/.95/.98 -> all pass',[round(q**n,3) for q in (.8,.9,.95,.98)])
# EQV: two sets of n runs from the SAME distribution (v1.9.2 between-seed scatter)
R=ROOT+'experiments/reference-v192/lifetime/'
stat={}
for p in sorted(glob.glob(R+'formica-ref-seasonal-seed*.tsv')):
    if 'states' in p or 'brood' in p: continue
    L=[l.rstrip('\n').split('\t') for l in open(p) if l[0]!='#' and l.strip()]
    c=L[0]; X=[dict(zip(c,map(float,r))) for r in L[1:]]; X=[r for r in X if r['day']<=1100]
    live=[r for r in X if r['pop']>=10]
    def A(k,v): stat.setdefault(k,[]).append(v)
    A('mean workers d0-1100',st.mean(r['pop'] for r in X)); A('emerged by 1100',X[-1]['emerged']); A('digs by 1100',X[-1]['digs']); A('cells by 1100',X[-1]['cells'])
    A('cells/ant (ratio of sums)',sum(r['cells'] for r in live)/sum(r['pop'] for r in live)); A('fills/dig',X[-1]['fills']/max(1,X[-1]['digs']))
    A('stalled share',sum(r['stalled'] for r in X)/sum(r['larvae'] for r in X)); A('meals/emerged',X[-1]['meals']/X[-1]['emerged'])
for k,v in stat.items():
    cv=st.stdev(v)/st.mean(v)
    def P(n,lo,hi,N=20000): return sum(lo<=st.median(random.choices(v,k=n))/st.median(random.choices(v,k=n))<=hi for _ in range(N))/N
    print('%-28s CV %.2f | same-distribution pass: n=6 0.9-1.11: %.2f  0.8-1.25: %.2f | n=12 0.9-1.11: %.2f'%(k,cv,P(6,.9,1/.9),P(6,.8,1.25),P(12,.9,1/.9)))
