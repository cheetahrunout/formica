import math
area=math.pi*(.165**2-.1175**2)
# trail persistence after one return, at distances from source, strip 2.5
for d in (20,60,117.5,165):
    boost=1+21*math.exp(-d/17); q=1.4
    rho=min(1.44,.2*boost*q/2.5)
    print('d',d,'boost %.2f rho %.3f'%(boost,rho),{tau:round(tau*math.log(rho/.0032)) for tau in(16.7,98,2820)})
# colony size at which returns sustain a trail (interval < persistence at 117.5mm)
for tau in (16.7,98,2820):
    p=tau*math.log(.2*(1+21*math.exp(-117.5/17))*1.4/2.5/.0032)
    # need = N*.018 crop loads per sim-day (load ~0.7-1) one source gets all
    ret=3000/p
    print('tau',tau,'persist %.0f motion-s = %.4f sim-day'%(p,p/3000),'returns/sim-day needed for continuous trail %.1f'%ret,'=> workers at activity 1, 0.8 crop per load: %.0f'%(ret*.8/.018))
# home mark equilibrium in nest: wall area/worker
wall=.22e6/5000
print('wall mm2/worker',wall)
for tau in(37,2820,28200):
    print('tau',tau,'mean density if all walk %.2f units/mm2'%(22*.082*tau/wall),'walking fraction that saturates .48: %.4f'%(.48/(22*.082*tau/wall)), 'u16 LSB if range covers all-walk eq: %.5f'%(22*.082*tau/wall/65535))
print('one pass home',.082/2.5,'decay of one pass to 1/10: s',37*math.log(10))
# winter local T
def T(z,d,wave=True):
    D=2240.
    a=16+9*(math.exp(-z/D)*math.cos(2*math.pi*(d+25)/365-z/D) if wave else math.cos(2*math.pi*(d+25)/365))
    return a+6*math.exp(-z/35)-(.8 if z>0 else 0)
for z in(0,10,16,20,35,70,100,200,300,500,700,1000):
    print(z,'min T %.1f days<10: %d | off: %.1f %d'%(min(T(z,d) for d in range(365)),sum(T(z,d)<10 for d in range(365)),min(T(z,d,False) for d in range(365)),sum(T(z,d,False)<10 for d in range(365))))
# founding: day 0 phase, sugar gap
print('phase day0',25/365,'season end day',.29*365-25,'next estab start',(1-.17)*365-25)
def act(t): return min(1.25,max(.25,.25+.75*(t-10)/15))
h=0
for d in range(60,278): h+=.02*act(T(25,d))
print('P(survive) newborn at empty crop+fat, day 60->278, at founding depth',math.exp(-h)); 
print('turning radius',22/3.4)
