"""Same as C-eggtrap but eggs also chill in winter and reset (proposed fix)."""
exec(open(__import__("os").path.join(__import__("os").path.dirname(__import__("os").path.abspath(__file__)),"C-depth.py")).read().split("days=[")[0])
L=(12,11,13);S=(130,160,140)
def adult(t0,g0,z,fix,dt=1/12):
    st=0;dd=0.;g=g0;ch=0.;dia=False;t=t0
    while t<t0+1500:
        T=loc(z,t)
        if st==1 and not dia and g>148.2: dia=True
        if dia or (fix and st==0):
            ch+=dt*term(amb(t)) if (dia or T<12) else 0
            if ch>=55 and amb(t)>=12: dia=False;g=ch=0.
        if not dia:
            g+=dt; dd+=max(0,T-L[st])*dt
            if dd>=S[st]:
                dd=0;st+=1
                if st==3: return t
        t+=dt
for z in (25,200,1000):
    lay=[t for t in range(20,116,2) if loc(z,t)>=14]
    for fix in (False,True):
        a=[(t,adult(t,80+t,z,fix)) for t in lay]
        print(z,"fix" if fix else "as written","eggs laid day 20..stop needing 2 winters:",sum(x>522 for t,x in a),"of",len(a),"adult days min/max",round(min(x for _,x in a)),round(max(x for _,x in a)))
# weight by laying rate (activity) founding year from day 36
z=25
W=[(t,act(loc(z,t))) for t in range(36,95)]
print("activity-weighted share of day 36-95 eggs laid from day 69 on:",sum(w for t,w in W if t>=69)/sum(w for t,w in W))
# clock: CHILL_WARM_FLOOR .25, same-autumn waking in long years
