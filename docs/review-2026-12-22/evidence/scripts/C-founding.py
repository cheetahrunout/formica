"""Formica 2 founding, integrated from the v2 rules (spec 09, 11, 12, 13; values from spec/parameters.toml).
Best case for the queen: every item is always in contact with her, no walking cost, no lost ticks.
Stores in one unit ('1:1'), or fat/muscle worth K crop units (D26, K=4)."""
import random, sys
from math import cos,pi,exp
from statistics import median
LTT=(12,11,13); SET=(130,160,140)
def act(T): return min(1.25,max(.25,.25+.75*(T-10)/15))
def amb(d,Y=365): return 16+9*cos(2*pi*(d+25)/Y)
def loc25(d): 
    from math import e
    z=25.; dd=2240.; return 16+9*exp(-z/dd)*cos(2*pi*(d+25)/365-z/dd)+6*exp(-z/35)-.8
def run(Tf,seed=0,eff=1.0,K=1.0,basal='crop',g0=80,hunger='asis',days=90,meal=.0207,dt=1/480,feed_q=None,glass=True,v1cannib=None):
    R=random.Random(seed)
    fat,mus,crop=1.,.55,0.; lay=0.; g=g0; t=0.
    items=[] # [kind, stage, dd, hunger, glass, meals, trophic, stall]
    laid=troph=eaten=0; tfed=0; first=None; emerged=[]; rec={}; starv=0; halted=0; starvel=None; larv_eaten=0; estab=False;recyc=0
    cohort_t=[]
    while t<days:
        T=Tf(t); a=act(T)
        m=mus*.045*dt; mus-=m; crop+=m*K
        b=.006*a*dt*K
        if basal=='crop' and crop>=b: crop-=b
        elif fat*K>=b: fat-=b/K
        elif starvel is None: starvel=t
        g+=dt
        # queen behaviour
        L=[i for i in items if i[1]==1 and i[3]>=.85 and not i[7]]
        done=False
        if L:
            if crop>=meal: crop-=meal; x=R.choice(L); x[3]-=1; x[5]+=1; done=True
            else:
                tr=[i for i in items if i[6]]
                if tr: items.remove(tr[0]); x=R.choice(L); x[3]-=1; x[5]+=1; tfed+=1; done=True
            if not done and crop<.015:
                pick=None
                for f in (lambda i:i[6], lambda i:i[1]==0, lambda i:i[1]==1):
                    c=[i for i in items if f(i)]
                    if c: pick=c[0]; break
                if pick:
                    items.remove(pick); eaten+=1
                    if pick[1]==1: larv_eaten+=1
                    if v1cannib: c=v1cannib
                    else: c=(.0125*K+pick[5]*meal)*eff
                    crop+=c; recyc+=c; done=True
        if not done and T>=14 and fat>.30 and len(items)<22:
            lay+=6*a*dt
            if lay>=1:
                lay-=1; fat-=.0125; laid+=1; tro=R.random()<.18; troph+=tro
                items.append([0,0,0.,0.,g,0,tro,False])
        for i in items[:]:
            i[4]+=dt
            if i[6]: continue
            s=i[1]
            if s==1 and glass and not i[7] and i[4]>148.2: i[7]=True; halted+=1
            if i[7]: continue
            d=max(0,T-LTT[s])*dt
            if s==1:
                st=i[3]>=1.
                if hunger=='asis':
                    if not st: i[2]+=d; i[3]+=.023*d
                else:
                    i[3]+=.023*d
                    if not st: i[2]+=d
                    if i[3]>=6 and R.random()<.10*dt: items.remove(i); starv+=1; continue
            else: i[2]+=d
            if i[2]>=SET[s]:
                i[2]=0; i[1]+=1
                if i[1]==3:
                    items.remove(i); emerged.append(t)
                    if first is None:
                        first=t; rec=dict(fat=fat,mus=mus,crop=crop,laid=laid,eaten=eaten,pup=sum(j[1]==2 for j in items),lar=sum(j[1]==1 for j in items),egg=sum(j[1]==0 for j in items))
        t+=dt
    return dict(first=first,n=len(emerged),em=emerged,rec=rec,laid=laid,troph=troph,eaten=eaten,larv_eaten=larv_eaten,tfed=tfed,starv=starv,halted=halted,starve_t=starvel,stuck=sum(i[1]==1 and i[3]>=1 and not i[7] for i in items),recyc=recyc)
def show(lab,Tf,**k):
    rs=[run(Tf,s,**k) for s in range(5)]
    f=[r['first'] for r in rs if r['first']]
    md=lambda q: median([r[q] for r in rs])
    n30=[sum(1 for e in r['em'] if e<=r['first']+30) if r['first'] else 0 for r in rs]
    r0=rs[0]['rec']
    print(f"{lab:52s} first {median(f) if f else float('nan'):5.1f} (n={len(f)}/5) workers<=+30d {n30} total90 {[r['n'] for r in rs]} laid {md('laid')} eaten {md('eaten')} (larvae {md('larv_eaten')}) troph-fed {md('tfed')} starved {md('starv')} halted {md('halted')} stuck {md('stuck')} | at first: "+(", ".join(f"{a} {b:.2f}" if isinstance(b,float) else f"{a} {b}" for a,b in r0.items())))
C=lambda x:(lambda d:x)
if __name__=="__main__":
    print("== v2 as written, eff 1, 1:1 currency")
    for lab,T in (("20 local",C(20)),("24 local",C(24)),("20 ambient (22.14 at 25 mm)",C(22.14)),("24 ambient (26.14)",C(26.14)),("seasonal at 25 mm",loc25)): show(lab,T)
    print("== Q_CANNIB_EFF sweep, 20 / 24 local")
    for e in (0.,.5,1.): show(f"eff {e} 20",C(20),eff=e); show(f"eff {e} 24",C(24),eff=e)
    print("== v1.x cannibalism 0.030 per egg (2.4x cost); then also basal from fat")
    show("20 v1 cannib",C(20),v1cannib=.03); show("24 v1 cannib",C(24),v1cannib=.03)
    show("20 v1 cannib, basal fat",C(20),v1cannib=.03,basal='fat'); show("24 v1 cannib, basal fat",C(24),v1cannib=.03,basal='fat')
    show("20 eff 1 basal fat",C(20),basal='fat')
    print("== D26 4:1 with Q_MEAL_CROP 0.0207 left alone; and x4 = 0.083")
    show("20 K4 meal .0207",C(20),K=4); show("24 K4 meal .0207",C(24),K=4)
    show("20 K4 meal .083",C(20),K=4,meal=.083); show("24 K4 meal .083",C(24),K=4,meal=.083)
    print("== hunger accrues while stalled (v1.9.2 behaviour)")
    show("20 fixed hunger",C(20),hunger='fix'); show("24 fixed hunger",C(24),hunger='fix'); show("season fixed hunger",loc25,hunger='fix')
    print("== Q_GLASS0 sweep, 20 C local (halted = larvae halted within 90 d)")
    for g in (0,60,80,95,100,110,143): show(f"glass0 {g}",C(20),g0=g)
