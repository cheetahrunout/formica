import math
r=.47;L=4;s=L-2*r
print('segment',s)
# rigid capsule through 90deg bend of width W: min over theta clear seg length
def maxseg(Wa,Wb,r):
    best=1e9
    for k in range(1,900):
        t=k*math.pi/1800
        # line at angle t, distance r from inner corner (Wa,Wb); outer walls x=0,y=0 ; endpoints at x=r and y=r
        # line: x sin t + y cos t = Wa sin t + Wb cos t - r
        c=Wa*math.sin(t)+Wb*math.cos(t)-r
        # intersections with x=r: y=(c-r sin t)/cos t ; with y=r: x=(c-r cos t)/sin t
        y=(c-r*math.sin(t))/math.cos(t);x=(c-r*math.cos(t))/math.sin(t)
        if y<r or x<r: l=0
        else: l=math.hypot(x-r,y-r)
        best=min(best,l)
    return best
for W in (1.0,1.2,1.5,1.7,1.88,2,2.14,2.5,3,3.7): print(W,round(maxseg(W,W,r),2), maxseg(W,W,r)>=s)
print('queen shaft3->chamber6 r1', maxseg(3,6,1.0),'need 7; r1.25',maxseg(3,6,1.25),'need',9-2.5,'r1.5',maxseg(3,6,1.4999),'need 6')
# founding chamber: sagitta over half segment
a,c=8,3
print('floor centre sagitta', c*(1-math.sqrt(1-(s/2/a)**2)))
print('equator meridional k',a/c**2,'sag',(s/2)**2/2*(a/c**2),'equator circumferential sag',(s/2)**2/2/a)
# pellets touched on a flat bed
R=r+1
d=r
seg=R*R*math.acos(d/R)-d*math.sqrt(R*R-d*d)
hcap=R-d
V=seg*s+math.pi*hcap**2*(3*R-hcap)/3
print('bed volume within 1mm of capsule resting on bed',V,'n',V/.25, 'drop rate',.025+.11*V/.25,'pickup',.029*V/.25)
# cone sizes
for n in (1,2,3,4,10):
    v=.25*n; rr=(3*v/(math.pi*math.tan(math.radians(40))))**(1/3); print(n,'cone h',round(rr*math.tan(math.radians(40)),2),'r',round(rr,2),'gap in 1.7:',round(1.7-rr*math.tan(math.radians(40)),2))
# use mark
tau=15
for dens in (.068,.266,1): print(dens,[round(dens*(1-math.exp(-t/tau)),4) for t in (.1,.25,.5,1,4.43)])
print('days to .068 at .266',-tau*math.log(1-.068/.266)); print('density needed for .068 at .25,.5 d',.068/(1-math.exp(-.25/15)),.068/(1-math.exp(-.5/15)))
print('per tick deposit',1/3.76/(15*180000),'u16 lsb if full scale 1:',1/65535)
S=2*math.pi*64*(1+(9/64)/math.sqrt(1-9/64)*math.atanh(math.sqrt(1-9/64)));print('chamber S',S)
# wander
var=60*(2.3*4/60)**2/12; print('var/s',var,'sigma',var**.5,'persist len',22/(var/2))
P=22/(var/2); lam=880
# RMS displacement of persistent walk killed at rate 1/lam per mm: <r2>=2*P*lam^2/(P+lam)... 
print('rms', math.sqrt(2*P*lam*lam/(P+lam)))
for Rr in (5,7,10): print(Rr,(6+4*Rr)**3/(6+4*5)**3)
print('nest density even',5000/217000,'vol/worker at .068',1/.068/(217000/289000))
