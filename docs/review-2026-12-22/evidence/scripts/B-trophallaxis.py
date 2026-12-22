import random
R=random.Random(2)
def ready(hp): return .1+.9*(1-hp)
def cluster(m,n=20,T=6000.,troph=2.2,mode='spec'):
    c=[m+R.uniform(-.01,.01) for _ in range(n)]; s=m*n/sum(c); c=[x*s for x in c]
    t=0;H=0;b=0;W=1000
    while t<T:
        dt=R.expovariate(troph*n)
        if t>W:
            for x in c:
                if x<.3: H+=1.1*(1-x/.3)*dt; b+=dt
        t+=dt; d=R.randrange(n)
        if c[d]<=.02: continue
        r=R.randrange(n-1); r+= r>=d
        if c[d]>c[r]:
            g=min(c[d],(1-c[r])*.45)
            if mode=='capped': g=min(g,(c[d]-c[r])/2)
            c[d]-=g;c[r]+=g
    k=n*(T-W); import statistics
    return b/k,H/k,statistics.pstdev(c)
for mode in('spec','capped'):
    for m in(.2,.3,.4,.5,.6,.7,.8,.9):
        f,h,s=cluster(m,mode=mode); print(mode,m,'frac<.30 %.3f'%f,'hazard(ready=1) %.4f/s'%h,'leaves/ant/sim-day hp1 %.0f hp0 %.0f'%(h*300,h*3000),'sd %.2f'%s)
# small groups
print('n=3',[tuple(round(x,3) for x in cluster(m,n=3)[:2]) for m in(.4,.5,.6,.7)])
