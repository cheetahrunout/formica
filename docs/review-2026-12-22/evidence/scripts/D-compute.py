"""Compute committed by spec/targets.md, as written. All inputs stated. Estimates."""
TPD=180_000            # ticks per sim-day at DAY_SECONDS 3000, 60 Hz
TPD_RT=5_184_000       # at 86,400
# aggregate ant-ticks/s on 16 threads. Study 4.6: 5000 ants, 205-385 ticks/s @0.5 mm one run; x9.7 for 16 runs (measured, Node)
AGG={0.5:(9.7*5000*134, 9.7*5000*218), 1.0:(9.7*5000*147,9.7*5000*239), 0.25:(8*5000*120, 9*5000*198)} # Node 126 (0.5 mm) x 1.6-2.25 measured, /1.5..1.3 behaviour
P3=1100; P3pop=169.2; LIFEd=6666; LIFEpop=153.7; TYpop={200:0.4,250:137,300:392,365:247,450:161,550:78}
EXTRA=10  # queen/brood/fixed overhead in ant-equivalents
L=[]      # phase, what, runs, sim-days/run, mean workers (v1.9.2-like), res, scales with colony size?, ticks/day
def add(ph,what,n,d,pop,res=0.5,scale=True,t=TPD): L.append((ph,what,n,d,pop,res,scale,t))
steps=['3b','3c','3d','3e','3f','3g','3h','3i']
add('1','movement fixtures (T-1-01..07)',60,1,100,.5,False)
add('3a','FOUND20+24 S12, C6 sweep of Q_GLASS0 (5 values x 6 x 2), 2 controls',24+60+48,75,8,.5,False)
add('3a','CV-CLK founding 86,400 (T-CV-01)',12,75,8,.5,False,TPD_RT)
for s in steps:
    add(s,'STD P3 S12',12,P3,P3pop)
    add(s,'SLAB P3 S12, wave off (T-CV-08)',12,P3,P3pop)
    add(s,'CV-RES 0.25 S6 (T-CV-04), default rules only',6,P3,P3pop,.25)
    add(s,'CV-RES 1 mm S6',6,P3,P3pop,1.0)
for s in ('3c','3g','3h'): add(s,'OFF P3 S12',12,P3,P3pop)
ctl={'3b':['global store STD','global store SLAB','fixed-volume bouts','pick_emptiest'],
 '3c':['TRAIL_BASE=0','erasable trails','uniform deposition','no route memory','known entrance','no forager mark','no turn-back','activity_input=ambient','activity=1','one threshold for all','prey x2','honeydew x2','steady protein','temperature food','v1.x field'],
 '3d':['no_contact_signal','no_queen_signal','no_fetch','place_memory_off','junction_marks_off','prey halved','prey halved + no_stall','uniform_adults'],
 '3e':['dig_random','dig_noninteracting','no_obstruction_digging','hazard only'],
 '3f':['fill_free','fill_fast_signal','fill_guarded','free spoil'],
 '3g':['type_blind_carry STD','type_blind_carry SLAB','drop_on_brood_contact','no_isolation_bias','known pile','brood odour on','uniform leaving'],
 '3h':['no reserve','chamber chilling OFF','queen-read diapause/orphan','lean year']}
for s,v in ctl.items(): add(s,'%d control arms x S12 x P3'%len(v),12*len(v),P3,P3pop)
add('3b','HUNGER windows, 4 levels x (STD,SLAB,store) from snapshots',144,10,300)
add('3e','CV-CLK early digging 86,400 (T-CV-02)',6,82,15,.5,False,TPD_RT)
add('3e','LAYER 86,400: 50, 300, 100, 50+50, 2 controls, S12',72,3,200,.5,False,TPD_RT)
add('3e','LAYER 3,000 + 15/30 C fixture',48,3,200,.5,False)
add('3f','COLUMN 3 surfaces S6 0.25 mm',18,100,250,.25,False)
for y,p in TYpop.items():
    add('3h','TY %d: 2 builds x (OFF,STD) x S6'%y,24,1500,p)
    add('3h','TY %d: food_phenology arm S6'%y,6,1500,p)
    if y>=365: add('3h','TY %d SLAB, 2 builds'%y,12,1500,p)
add('3i','LAB22 cohorts (T-3i-04), 2 x S12',24,1130,60,.5,False)
add('5','LIFE seasonal STD S12',12,LIFEd,LIFEpop)
add('5','LIFE seasonal OFF S12',12,LIFEd,LIFEpop)
add('5','LIFE warm STD S12 (assumed colony-sized, i.e. T-5-01 passes)',12,LIFEd,LIFEpop)
add('5','LIFE free queen S6 x 2 arms',12,LIFEd,LIFEpop)
for y,p in TYpop.items(): add('5','TY matched on 6 cycles, %d'%y,6,6*y,p)
add('6','ARCH: STD 0.25 S6 P3',6,P3,P3pop,.25)
add('6','COLUMN shared with 3f',0,0,0)
import collections
def tot(k):
    T=collections.OrderedDict()
    for ph,w,n,d,p,res,sc,t in L:
        at=n*d*t*((p*k if sc else p)+EXTRA); lo,hi=AGG[res]
        a=T.setdefault(ph,[0,0,0,0,0,0]); a[0]+=n; a[1]+=n*d; a[2]+=n*d*t; a[3]+=at; a[4]+=at/hi/86400; a[5]+=at/lo/86400
    return T
for name,k in (('V: v1.9.2-like, peak ~544',1),('H: honeydew ceiling, peak 1,320',1320/544),('F: plan, peak 5,000',5000/544)):
    T=tot(k); print('\n###',name); S=[0]*6
    print('phase runs sim-days ticks ant-ticks days16(lo..hi)')
    for ph,a in T.items():
        print('%-3s %5d %9d %.2e %.2e %7.1f .. %7.1f'%(ph,*a)); S=[x+y for x,y in zip(S,a)]
    print('ALL %5d %9d %.2e %.2e %7.1f .. %7.1f days = %.1f..%.1f weeks'%(*S,S[4]/7,S[5]/7))
    for w in ('LIFE','TY','control arms','CV-RES 0.25','SLAB P3','STD P3 S12'):
        d=[n*dd*t*((p*k if sc else p)+EXTRA)/AGG[r][i]/86400 for ph,ww,n,dd,p,r,sc,t in L if ww.startswith(w) or w in ww for i in (1,)]
        d2=[n*dd*t*((p*k if sc else p)+EXTRA)/AGG[r][0]/86400 for ph,ww,n,dd,p,r,sc,t in L if ww.startswith(w) or w in ww]
        print('   %-14s %.1f..%.1f days'%(w,sum(d),sum(d2)))
# wall-clock of a single run on one thread among 16
for nm,d,p in (('P3',P3,P3pop),('LIFE',LIFEd,LIFEpop)):
    for k in (1,1320/544,5000/544):
        at=d*TPD*(p*k+EXTRA); print(nm,'k=%.1f'%k,'one run, one thread alone: %.2f..%.2f days; with 15 others: x1.65'%(at/(5000*218)/86400,at/(5000*134)/86400))
print('\n### LEAN schedule (recommended in D1)')
for name,k in (('V',1),('H',1320/544),('F',5000/544)):
    J=[(48,P3,P3pop,.5),(36,P3,P3pop,.5),(6,P3,P3pop,.25),(6,P3,P3pop,1.0),(46*6,P3,P3pop,.5),(36,LIFEd,LIFEpop,.5)]+[(6,1500,TYpop[y],.5) for y in (200,250,365)]
    lo=sum(n*d*TPD*(p*k+EXTRA)/AGG[r][1]/86400 for n,d,p,r in J); hi=sum(n*d*TPD*(p*k+EXTRA)/AGG[r][0]/86400 for n,d,p,r in J)
    life=36*LIFEd*TPD*(LIFEpop*k+EXTRA)/86400
    print(name,'%.0f..%.0f days; of which LIFE %.0f..%.0f'%(lo,hi,life/AGG[.5][1],life/AGG[.5][0]))
print('arms in ctl:',sum(len(v) for v in ctl.values()))
print('at gate-5 floor 2500 ticks/s x 5000 = 1.25e7 ant-ticks/s, F as written: %.0f days'%(4.69e14/1.25e7/86400))
print('ring area m2',3.14159*(.165**2-.1175**2),'meals/day at rate 1',8.6*3.14159*(.165**2-.1175**2)*17.5*3)
