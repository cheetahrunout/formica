import importlib.util
s=importlib.util.spec_from_file_location("f",__import__("os").path.join(__import__("os").path.dirname(__import__("os").path.abspath(__file__)),"C-founding.py")); f=importlib.util.module_from_spec(s); s.loader.exec_module(f)
C=f.C
print("== validation: v1.9.2-like (hunger accrues in stall, eff egg=0.030, basal from fat, no founding halt). Real v1.9.2 (harness): 20C amb 11,12,11 by d60; 24C 18,13,16; seasonal 15,15,16")
for lab,T in (("20 amb",C(21.7)),("24 amb",C(25.8)),("season",f.loc25)):
    f.show(lab,T,v1cannib=.03,basal='fat',hunger='fix',glass=False,days=60)
print("== hunger repaired: what eff / meal cost restores a cohort (20 and 24 local)")
for e in (0.5,1.):
  for m in (.0207,.015,.010):
    for t in (20,24): f.show(f"fixed hunger eff {e} meal {m} {t}C",C(t),hunger='fix',eff=e,meal=m)
print("== donorless queen: day her stores are empty")
for t in (20,24):
    for h in ('asis','fix'):
        r=f.run(C(t),1,hunger=h,days=260); print(t,h,"first",r['first'],"n",r['n'],"stores empty day",r['starve_t'],"laid",r['laid'])
