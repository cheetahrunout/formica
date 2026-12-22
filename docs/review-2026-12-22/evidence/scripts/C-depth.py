from math import cos,pi,exp,log
Y=365.; DD=2240.
def amb(d): return 16+9*cos(2*pi*(d+25)/Y)
def loc(z,d,wave=True):
    base = 16+9*exp(-z/DD)*cos(2*pi*(d+25)/Y-z/DD) if wave else amb(d)
    return base+6*exp(-z/35)-.8
def act(T): return min(1.25,max(.25,.25+.75*(T-10)/15))
def term(T): return .6 if T<1 else 1. if T<=6 else max(.10,exp(-(T-6)/5))
days=[i/4 for i in range(1460)]
print("depth  min   max   meanact  life(3400/meanact)  DD>12/yr  first day>=14 after wake 222  last day>=14 (autumn, yr1)")
for w in (True,False):
  print("wave",w)
  for z in (5,25,50,70,100,200,500,1000):
    T=[loc(z,d,w) for d in days]; m=sum(map(act,T))/len(T)
    dd=[sum(max(0,x-l) for x in T)/4 for l in (12,11,13)]
    f=next((d for d in days if d>=222 and loc(z,d,w)>=14),None)
    l=next((d for d in days if d>=20 and loc(z,d,w)<14),None)
    print(f"{z:5d} {min(T):5.1f} {max(T):5.1f}  {m:.3f}  {3400/m:6.0f}   egg {dd[0]:.0f} larva {dd[1]:.0f} pupa {dd[2]:.0f}  gap {None if f is None else f-222}  stop day {l}")
m=sum(act(amb(d)) for d in days)/len(days); print("ambient mean act",round(m,3),"life",round(3400/m))
print("\narena min",min(amb(d)+6 for d in days))
print("\nday-182.5-25 (thermal minimum) profile:", [(z,round(loc(z,157.5),2)) for z in (0,5,25,50,100,150,200,500,1000)])
print("\nchill if it read LOCAL T: day chill>=55 and local>=12, from onset day 52 (doy) [417-365]")
for z in (25,100,200,500,1000):
    ch=0;wk=None
    for i in range(400*24):
        d=52+i/24; ch+=term(loc(z,d))/24
        if ch>=55 and loc(z,d)>=12: wk=d;break
    print(z,"wake doy",wk,"chill",round(ch,1))
print("\nthermal bias: |dT/dz| from the static term *carry vs DT 0.4C")
for c in (3.5,14,23): 
    z=35*log(6/35*c/.4); print("carry",c,"mm: fires only above z=",round(z,1))
print("mean winter activity over dormancy day 52->222 at 25 mm / ambient / 200 /1000:",[round(sum(act(g(d)) for d in range(52,222))/170,3) for g in (lambda d:loc(25,d),amb,lambda d:loc(200,d),lambda d:loc(1000,d))])
