import math, random
random.seed(1)
# 1. clearance of voxelised axis-aligned cylinder, centre metric: dist(point,nearest solid voxel centre)-h/2
def clear(D,h):
    ox,oy=random.random()*h,random.random()*h
    n=int(D/h)+4
    air=[];sol=[]
    for i in range(-n,n+1):
        for j in range(-n,n+1):
            x=(i+.5)*h-ox;y=(j+.5)*h-oy
            (air if x*x+y*y<=(D/2)**2 else sol).append((x,y))
    if not air: return 0
    best=0
    # sample points in open cross-section
    m=12
    for a in range(-m,m+1):
        for b in range(-m,m+1):
            x=a/m*D/2;y=b/m*D/2
            if x*x+y*y>(D/2)**2: continue
            d=min(math.hypot(x-p,y-q) for p,q in sol)-h/2
            best=max(best,d)
    return best
for h in (1,.5,.25):
    for D in (.5,.6,.8,1.2,1.7,2,2.5,3):
        v=sorted(clear(D,h) for _ in range(120))
        f=sum(x>=.47 for x in v)/len(v); q1=sum(x>=1.0 for x in v)/len(v); q2=sum(x>=1.5 for x in v)/len(v)
        print(f"h={h} D={D}: max inscribed r min {v[0]:.2f} med {v[60]:.2f} max {v[-1]:.2f} | worker fits {f:.0%} queen r1.0 {q1:.0%} r1.5 {q2:.0%}")
