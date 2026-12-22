"""Eggs (and larvae) followed by the written rules of doc 13/09 with unlimited food; which wake twice / need two winters?"""
import importlib.util
from math import *
s=importlib.util.spec_from_file_location("d","/dev/null") if 0 else None
exec(open(__import__("os").path.join(__import__("os").path.dirname(__import__("os").path.abspath(__file__)),"C-depth.py")).read().split("days=[")[0])
L=(12,11,13);S=(130,160,140)
def follow(t0,g0,z,dt=1/12):
    st=0;dd=0.;g=g0;ch=0.;dia=False;t=t0;win=0;log_=[]
    while t<t0+1500:
        T=loc(z,t)
        if st==1 and not dia and g>148.2: dia=True;log_.append(('halt',round(t)))
        if dia:
            ch+=dt*term(amb(t))
            if ch>=55 and amb(t)>=12: dia=False;g=ch=0.;log_.append(('wake',round(t)))
        else:
            g+=dt; dd+=max(0,T-L[st])*dt
            if dd>=S[st]:
                dd=0;st+=1; log_.append((('','larva','pupa','adult')[st],round(t)))
                if st==3: return log_
        t+=dt
    return log_
for z in (25,200,1000):
  print("depth",z)
  for lab,rng,g in (("founding yr, glass 80+t",range(0,116,3),lambda t:80+t),("yr2 active 222..417, glass t-222",range(222,418,5),lambda t:t-222)):
    bad=[]
    n=0
    for t in rng:
        if loc(z,t)<14: continue   # she cannot lay
        n+=1; r=follow(t,g(t),z)
        # winters crossed: number of thermal minima between lay and adult
        ad=[x[1] for x in r if x[0]=='adult']; ad=ad[0] if ad else 1e9
        wm=[157.5+365*k for k in range(5)]; w=sum(t<m<ad for m in wm)
        if w>=2: bad.append((t,r))
    print(" ",lab,"laying days sampled",n,"needing >=2 winters",len(bad),"lay days",[b[0] for b in bad]); 
    if bad: print("    example",bad[0])
