import os
ROOT=os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)),*['..']*4))+'/'
"""Independent recomputation of REFERENCE.md headline figures (own parsing)."""
import csv,glob,re,statistics as st,sys
from itertools import groupby
R=ROOT+'experiments/reference-v192/'
def log(p):
    ev=[];rows=[];cols=None
    for l in open(p):
        l=l.rstrip('\n')
        if l.startswith('#'):
            m=re.match(r'# ([\d.]+)\t(.*)',l)
            if m: ev.append((float(m[1]),m[2]))
            continue
        if not l: continue
        f=l.split('\t')
        if cols is None: cols=f;continue
        rows.append({c:float(x) for c,x in zip(cols,f)})
    return ev,rows
def tab(p):
    L=[l.rstrip('\n').split('\t') for l in open(p) if not l.startswith('#') and l.strip()]
    return [{c:(float(x) if x else None) for c,x in zip(L[0],r)} for r in L[1:]]
def s(v,f='%.3f'): v=list(v); return (f+' ('+f+'..'+f+') n=%d')%(st.median(v),min(v),max(v),len(v)) if v else 'n/a'
for arm in ('seasonal','warm'):
    out={}
    def A(k,v):
        if v is not None: out.setdefault(k,[]).append(v)
    seeds=[]
    for p in sorted(glob.glob(R+f'lifetime/formica-ref-{arm}-seed*.tsv')):
        if 'states' in p or 'brood' in p: continue
        seed=re.search(r'seed(\d+)',p)[1]; seeds.append(seed)
        hdr=open(p.replace('.tsv','.states.tsv')).readline()
        A('header endDay',float(re.search(r'endDay=([\d.]+)',hdr)[1])); A('header peakPop(0.25d)',float(re.search(r'peakPop=(\d+)',hdr)[1]))
        ev,rows=log(p)
        # sampling regularity / truncation
        d=[r['day'] for r in rows]; gaps=[b-a for a,b in zip(d,d[1:])]
        A('max gap',max(gaps))
        A('last row day',d[-1])
        pk=max(rows,key=lambda r:r['pop']); A('peak 10d',pk['pop']); A('peakday',pk['day'])
        # 100-d mean peak
        byw={}
        for r in rows: byw.setdefault(int(r['day']//100),[]).append(r['pop'])
        w={k:st.mean(v) for k,v in byw.items()}; wm=max(w,key=w.get); A('peak of 100d mean',w[wm]); A('day of that window',wm*100)
        qd=next((a['day'] for a,b in zip(rows,rows[1:]) if b['qAge']<=a['qAge']),None); A('queen death',qd)
        live=[r for r in rows if r['pop']>0]; A('meanpop alive',st.mean(r['pop'] for r in live)); A('mean pop d0-1100',st.mean(r['pop'] for r in rows if r['day']<=1100)); A('meanpop whole run',st.mean(r['pop'] for r in rows))
        if qd: A('meanpop while queen alive',st.mean(r['pop'] for r in rows if r['day']<=qd))
        A('brood mean', st.mean(r['eggs']+r['larvae']+r['pupae'] for r in rows))
        def cpa(f,minp=10):
            v=[r for r in rows if f(r) and r['pop']>=minp]
            return (st.mean(r['cells']/r['pop'] for r in v), sum(r['cells'] for r in v)/sum(r['pop'] for r in v), len(v)) if v else (None,None,0)
        P=pk['day']
        for nm,f in (('early 0-730',lambda r:r['day']<730),('early 365-730',lambda r:365<=r['day']<730),('mid 730..peak',lambda r:730<=r['day']<=P and P>730),
                     ('late >peak+365',lambda r:r['day']>=P+365),
                     ('late, queen alive',lambda r:r['day']>=P+365 and (qd is None or r['day']<=qd)),
                     ('late, after queen death',lambda r:qd and r['day']>qd)):
            a,b,n=cpa(f); A('cpa '+nm+' mean of ratios',a); A('cpa '+nm+' ratio of sums',b); A('cpa '+nm+' samples',n)
        mid=cpa(lambda r:730<=r['day']<=P and P>730)[0]; 
        if mid and qd:
            A('ratchet late/mid all',cpa(lambda r:r['day']>=P+365)[0]/mid); A('ratchet late/mid queen alive',cpa(lambda r:P+365<=r['day']<=qd)[0]/mid)
        A('cpa in window pop 50-500 growth',cpa(lambda r:r['day']<=P and r['pop']<=500,50)[0])
        S=tab(p.replace('.tsv','.states.tsv'))
        def share(i,f): 
            W=[(x['st%d'%i] or 0,x['meanPop'],) for x in S if x['meanPop'] and f(x)]; t=sum(b for a,b in W)
            return sum(a*b for a,b in W)/t if t else None
        A('st6 life',share(6,lambda x:1)); A('st6 late',share(6,lambda x:x['from']>=P)); A('st6 pre',share(6,lambda x:x['to']<=P)); 
        if qd: A('st6 late queen alive',share(6,lambda x:x['from']>=P and x['to']<=qd))
        A('st6 worst>=20',max([x['st6'] for x in S if x['meanPop'] and x['meanPop']>=20] or [0]))
        ww=[x for x in S if x['meanPop'] and x['meanPop']>=20]
        if ww: A('worst window from day',max(ww,key=lambda x:x['st6'])['from'])
        A('st6 unweighted',st.mean([x['st6'] for x in S if x['meanPop']]))
        A('st2-5 life',sum(share(i,lambda x:1) for i in (2,3,4,5)))
        A('sum shares',sum(share(i,lambda x:1) for i in range(10)))
        B=tab(p.replace('.tsv','.brood.tsv'))
        q=[b for b in B if min(b['nEgg'],b['nLarva'],b['nPupa'])>=50 and None not in (b['rEgg'],b['rLarva'],b['rPupa'])]
        A('brood windows',len(q)); A('ordered e<p<l',sum(b['rEgg']<b['rPupa']<b['rLarva'] for b in q)); 
        A('all windows',len(B)); A('ordered frac',sum(b['rEgg']<b['rPupa']<b['rLarva'] for b in q)/len(q) if q else None)
        on=[x for x,t in ev if t.startswith('DORM')]; of=[x for x,t in ev if t.startswith('REACT')]
        for o in on:
            pr=[x for x in of if x<o]
            if pr: A('interval',round(o-pr[-1],2))
        A('n spells',len(on)); 
        A('fill/dig',rows[-1]['fills']/rows[-1]['digs'] if rows[-1]['digs'] else None)
        pre=[r for r in rows if r['day']<=P][-1]; 
        if rows[-1]['digs']>pre['digs']: A('fill/dig pre',pre['fills']/max(1,pre['digs'])); A('fill/dig post',(rows[-1]['fills']-pre['fills'])/(rows[-1]['digs']-pre['digs']))
        A('active all',1-st.mean(r['qDormant'] for r in rows if qd is None or r['day']<=qd))
        if len(of)>1: 
            cyc=[(b-a,o-a) for a,b in zip(of,of[1:]) for o in on if a<o<b]; A('active whole cycles',sum(x[1] for x in cyc)/sum(x[0] for x in cyc))
        A('fatcap',sum(r['fatMean']>=1.5995 for r in live)/len(live)); A('emerged',rows[-1]['emerged']); A('laid',rows[-1]['laid'])
        A('last worker',live[-1]['day']); A('digs',rows[-1]['digs']); A('meals',rows[-1]['meals'])
    print('=====',arm,len(seeds))
    for k,v in out.items(): print('%-42s %s'%(k,s(v)))
    if arm=='seasonal': print('ordered total',sum(out['ordered e<p<l']),'/',sum(out['brood windows']),'per seed', list(zip(out['ordered e<p<l'],out['brood windows'])))
print('===== thermal')
for y in (200,250,300,365,450,550):
    P=[];AA=[];AW=[];F=[]
    for p in sorted(glob.glob(R+f'thermal-year/logs/formica-year{y}-*.tsv')):
        ev,rows=log(p); P.append(st.mean(r['pop'] for r in rows)); AA.append(1-st.mean(r['qDormant'] for r in rows))
        on=[x for x,t in ev if t.startswith('DORM')]; of=[x for x,t in ev if t.startswith('REACT')]
        cyc=[(b-a,o-a) for a,b in zip(of,of[1:]) for o in on if a<o<b]
        if cyc: AW.append(sum(x[1] for x in cyc)/sum(x[0] for x in cyc))
        F.append(sum(1 for r in rows if r['pop']>0)/len(rows))
    print(y,'meanpop',s(P,'%.1f'),'| active',s(AA),'| active whole cycles after founding',s(AW),'| 195/y %.3f'%(195/y),'| frac samples with workers',s(F,'%.2f'))
