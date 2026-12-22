"""Sand-glass clock ALONE: no ants, brood, food or nest. Uses only GLASS_LEN, CHILL_*, WAKE_T, SEASON.
If this reproduces the reference table, the T-3h targets are arithmetic of the parameters."""
from math import cos,pi,exp
def amb(d,Y): return 16+9*cos(2*pi*(d+25)/Y)
def term(T):
    if T<1: return .6
    if T<=6: return 1.
    return max(.10,exp(-(T-6)/5))
def run(Y,g0,pause,days=1500,dt=1/24,end=None):
    g,ch,dor=g0,0.,False; ev=[]; active=0; t=0.; n=int(days/dt)
    for i in range(n):
        t=i*dt
        if t<pause: continue
        if dor:
            ch+=dt*term(amb(t,Y))
            if ch>=55 and amb(t,Y)>=12: dor=False;g=ch=0.;ev.append(('wake',t,amb(t,Y)))
        else:
            g+=dt
            if g>=195: dor=True;ev.append(('on',t,amb(t,Y)))
    return ev
from statistics import median
def tab(g0,pause,lab):
    print(lab)
    for Y in (200,250,300,365,450,550):
        ev=run(Y,g0,pause); on=[e for e in ev if e[0]=='on']; w=[e for e in ev if e[0]=='wake']
        ivs=[]; Ts=[]
        for a,b in zip(ev,ev[1:]):
            if a[0]=='wake' and b[0]=='on': ivs.append(b[1]-a[1]);Ts.append(b[2])
        o2o=[b[1]-a[1] for a,b in zip(on,on[1:])]
        # active fraction after first wake
        t0=ev[0][1]; act=0
        s=[(e[0],e[1]) for e in ev]+[('end',1500)]
        for a,b in zip(s,s[1:]):
            if a[0]=='wake': act+=b[1]-a[1]
        print(f" Y={Y} interval {median(ivs) if ivs else None} onsetT median {median(Ts):.2f} [{min(Ts):.2f},{max(Ts):.2f}] onset-to-onset {median(o2o):.1f} {[round(x) for x in o2o]} active frac {act/(1500-t0):.3f} 195/Y={195/Y:.3f}")
tab(150,36,"v1.9.2: glass 150, paused to day 36")
tab(80,0,"v2: Q_GLASS0 80, running from day 0")
