import os
ROOT=os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)),*['..']*4))+'/'
import glob,re,statistics as s
d={}
for p in sorted(glob.glob(ROOT+'experiments/reference-v192/thermal-year/*.spells.tsv')):
    b,y,sd=re.search(r'(current|v11)-year(\d+)-seed(\d+)',p).groups()
    L=[l.rstrip('\n').split('\t') for l in open(p) if l[0]!='#' and l.strip()]; R=[dict(zip(L[0],r)) for r in L[1:]]
    e=d.setdefault((b,int(y)),{'as':[],'fix':[],'ev':{}})
    for r in R:
        if int(r['spell'])<2: continue
        try: v=float(r['onToOn'])
        except: continue
        e['as'].append(v)
        if int(r['spell'])>=3: e['fix'].append(v)
    e['ev'][sd]=tuple((r['onDay'] if 'onDay' in r else r.get('on')) for r in R)
for k,e in sorted(d.items()): print(k,'as published',s.median(e['as']) if e['as'] else None,'spell>=3',(s.median(e['fix']),min(e['fix']),max(e['fix'])) if e['fix'] else None,'n',len(e['fix']),'distinct seed histories',len(set(e['ev'].values())),'of',len(e['ev']))
