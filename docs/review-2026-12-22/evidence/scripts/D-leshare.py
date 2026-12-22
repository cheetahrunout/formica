import glob,os
for p in sorted(glob.glob(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../results/D-lastegg-*.txt'))):
    if not os.path.getsize(p): print(p,'UNFINISHED'); continue
    L=open(p).read().splitlines(); h=L[0]; react=float(h.split('reacts=')[1].split(',')[0])
    R=[l.split('\t') for l in L[1:]]; R=[r for r in R if float(r[3])>react]
    f=[r for r in R if r[9]!='none']
    print(os.path.basename(p),'spells>=5d after founding',len(R),'containing the flag',len(f),'share %.2f'%(len(f)/len(R)),'flag minus last egg',[r[11] for r in f],'T',[r[5] for r in f])
