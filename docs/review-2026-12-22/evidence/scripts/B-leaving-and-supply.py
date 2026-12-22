import random, math
R=random.Random(1)
def ready(hp): return .1+.9*(1-hp)
# A: well mixed idle cluster at fixed mean crop: time-averaged sugar leaving hazard (departures suppressed, only counted)
def cluster(m,n=20,T=3000.,troph=2.2,maxread=True):
    # start all at the mean (most favourable)
    c=[m]*n; hp=[(i+.5)/n for i in range(n)]
    t=0; H=[0]*n; below=0
    rate=troph*n
    while t<T:
        dt=R.expovariate(rate)
        for i in range(n):
            if c[i]<.3:
                h=1.1*(1-c[i]/.3); H[i]+=h*dt; below+=dt
        t+=dt
        d=R.randrange(n)
        if c[d]<=.02: continue
        r=R.randrange(n-1); r+= r>=d
        if c[d]>c[r]:
            g=min(c[d],(1-c[r])*.45); c[d]-=g; c[r]+=g
    base=sum(H)/n/T
    return base, below/n/T, sum(H[i]*ready(hp[i]) for i in range(n))/n/T
print('A mean crop | frac time below .30 | hazard at ready=1 /motion-s | dep/ant/sim-day hp=0 | hp=1')
for m in (.2,.3,.4,.5,.6,.7,.8,.9):
    b,f,h=cluster(m); print(f'{m:.1f} {f:.3f} {b:.4f} {b*3000:.0f} {b*300:.0f}')
# B: isolated ant, burn only
print('B crop at departure, isolated, activity 1')
for name,DS in(('v1 14',14),('v2 3000',3000)):
    for hp in (0,.5,1):
        xs=[]
        for _ in range(4000):
            # integrated hazard: k*a t^2/(2*.3)=E, a=.018/DS per s, k=1.1*ready
            E=R.expovariate(1); a=.018/DS; k=1.1*ready(hp)
            t=math.sqrt(E*.6/(k*a)); xs.append((t/DS,a*t))
        xs.sort(); print(name,hp,'median delay sim-days %.2f'%xs[2000][0],'median crop deficit below .30: %.4f'%xs[2000][1])
print('empty crop wait, motion-s:',[round(1/(1.1*ready(h)),1) for h in(0,.5,1)],'mean over hp of 1/(1.1 ready)=',math.log(10)/.9/1.1)
# C: honeydew supply per year, ring
area=math.pi*(.165**2-.1175**2)
def vig(x): return x/.18 if x<.18 else 1 if x<.72 else max(0,(1-x)/.28)
def year(dens,estab=.5):
    target=dens*area; Y=365; dt=.1; t=-.17*Y; ps=[]; tot=0; st=0;cnt=0
    while t<.29*Y:
        if t<-.02*Y and len(ps)<target and R.random()<estab*dt: ps.append([0,R.uniform(7,17),R.uniform(14,70)]);cnt+=1
        for p in ps: tot+=p[1]*vig(p[0]/p[2])*dt; p[0]+=dt
        ps=[p for p in ps if p[0]<=p[2]]; t+=dt
    return tot,cnt
for d in (71,130,190):
    v=[year(d) for _ in range(200)]; s=sum(x[0] for x in v)/200
    print('C density',d,'standing target %.1f'%(d*area),'honeydew crop-loads/yr %.0f'%s,'patches/yr %.1f'%(sum(x[1] for x in v)/200),'workers fed at mean activity .62: %.0f'%(s/(.018*365*.62)))
# v1.9.2 yearly
tot=0
for day in range(365):
    amb=16+9*math.cos(2*math.pi*(day+25)/365); w=min(1,max(0,(amb-10)/16)); tot+=round(3+5*w)*12*.77*(.35+.65*w)
print('v1.9.2 approx honeydew/yr',round(tot))
# prey
def amb(d): return 16+9*math.cos(2*math.pi*(d+25)/365)
dd=[sum(max(0,amb(d-k)-10) for k in range(30)) for d in range(365)]; mx=max(dd)
meals=sum(8.6*area*(.3+1.4*x/mx)*17.5*3 for x in dd); print('prey meals/yr %.0f larvae at 3.7 meals %.0f'%(meals,meals/3.7))
