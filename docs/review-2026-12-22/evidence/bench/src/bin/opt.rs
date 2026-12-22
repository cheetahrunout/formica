// Throwaway: per-ant "full kit" of docs/VOXEL-ENGINE-STUDY.md 2.3 on a synthetic nest.
// 13 trilinear distance+gradient samples, 3 field reads, 1 contact query, 1 deposit.
use std::time::Instant; use std::io::Write;
struct Rng(u64);
impl Rng{ fn u(&mut self)->f64{ self.0^=self.0<<13; self.0^=self.0>>7; self.0^=self.0<<17; (self.0>>11) as f64/((1u64<<53) as f64)} fn r(&mut self,a:f64,b:f64)->f64{a+(b-a)*self.u()} }
type V=[f64;3];
fn add(a:V,b:V)->V{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]} fn sub(a:V,b:V)->V{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn mul(a:V,s:f64)->V{[a[0]*s,a[1]*s,a[2]*s]} fn dot(a:V,b:V)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn cross(a:V,b:V)->V{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn norm(a:V)->V{let l=dot(a,a).sqrt(); if l<1e-9{[0.,0.,1.]}else{mul(a,1./l)}}
const WX:f64=512.; const WY:f64=512.; const WZ:f64=768.;
enum P{Cap(V,V,f64),Ell(V,V,f64)} // capsule; ellipsoid centre, semi-axes, yaw
impl P{ fn air(&self,p:V)->f64{ match self{
  P::Cap(a,b,r)=>{let pa=sub(p,*a);let ba=sub(*b,*a);let h=(dot(pa,ba)/dot(ba,ba)).clamp(0.,1.);let d=sub(pa,mul(ba,h));r-dot(d,d).sqrt()}
  P::Ell(c,s,y)=>{let q=sub(p,*c);let (sn,cs)=y.sin_cos();let q=[q[0]*cs+q[1]*sn,-q[0]*sn+q[1]*cs,q[2]];
    let k0=(q[0]*q[0]/(s[0]*s[0])+q[1]*q[1]/(s[1]*s[1])+q[2]*q[2]/(s[2]*s[2])).sqrt();
    let k1=((q[0]/(s[0]*s[0])).powi(2)+(q[1]/(s[1]*s[1])).powi(2)+(q[2]/(s[2]*s[2])).powi(2)).sqrt();
    if k1<1e-9{s[2]}else{-(k0*(k0-1.)/k1)}}}}
 fn bb(&self)->(V,V){match self{P::Cap(a,b,r)=>([a[0].min(b[0])-r,a[1].min(b[1])-r,a[2].min(b[2])-r],[a[0].max(b[0])+r,a[1].max(b[1])+r,a[2].max(b[2])+r]),
  P::Ell(c,s,_)=>{let m=s[0].max(s[1]);([c[0]-m,c[1]-m,c[2]-s[2]],[c[0]+m,c[1]+m,c[2]+s[2]])}}}}
const NONE:u32=u32::MAX;
struct F{inv:f64,res:f64,nx:usize,ny:usize,nz:usize,top:Vec<u32>,node:Vec<u32>,pool:Vec<i8>}
impl F{
 #[inline(always)] fn brick(&self,x:usize,y:usize,z:usize)->u32{ // voxel coords
  unsafe{let n=*self.top.get_unchecked((x>>6)+self.nx*((y>>6)+self.ny*(z>>6))); if n==NONE{return NONE}
  *self.node.get_unchecked((n as usize)*512+((x>>3)&7)+8*((y>>3)&7)+64*((z>>3)&7))} }
 #[inline(always)] fn at(&self,x:usize,y:usize,z:usize)->f64{let b=self.brick(x,y,z);if b==NONE{-16.}else{unsafe{*self.pool.get_unchecked((b as usize)*512+(x&7)+8*(y&7)+64*(z&7)) as f64*0.125}}}
 #[inline(always)] fn sample(&self,p:V)->(f64,V){
  let fx=p[0]*self.inv-0.5;let fy=p[1]*self.inv-0.5;let fz=p[2]*self.inv-0.5;
  let (ix,iy,iz)=(fx as usize,fy as usize,fz as usize);let (u,v,w)=(fx-ix as f64,fy-iy as f64,fz-iz as f64);
  let c:[f64;8]; if (ix&7)<7&&(iy&7)<7&&(iz&7)<7{let b=self.brick(ix,iy,iz);if b==NONE{return(-4.,[0.,0.,1.])}
    let o=(b as usize)*512+(ix&7)+8*(iy&7)+64*(iz&7);let q=unsafe{self.pool.get_unchecked(o..o+74)};
    c=[q[0] as f64,q[1] as f64,q[8] as f64,q[9] as f64,q[64] as f64,q[65] as f64,q[72] as f64,q[73] as f64].map(|a|a*0.125);
  }else{c=[self.at(ix,iy,iz),self.at(ix+1,iy,iz),self.at(ix,iy+1,iz),self.at(ix+1,iy+1,iz),self.at(ix,iy,iz+1),self.at(ix+1,iy,iz+1),self.at(ix,iy+1,iz+1),self.at(ix+1,iy+1,iz+1)];}
  let x00=c[0]+(c[1]-c[0])*u;let x10=c[2]+(c[3]-c[2])*u;let x01=c[4]+(c[5]-c[4])*u;let x11=c[6]+(c[7]-c[6])*u;
  let y0=x00+(x10-x00)*v;let y1=x01+(x11-x01)*v;
  let gz=y1-y0;let gy=(x10-x00)*(1.-w)+(x11-x01)*w;
  let gx=((c[1]-c[0])*(1.-v)+(c[3]-c[2])*v)*(1.-w)+((c[5]-c[4])*(1.-v)+(c[7]-c[6])*v)*w;
  ((y0+(y1-y0)*w)*self.res,[gx,gy,gz]) }
}
fn main(){
 let a:Vec<String>=std::env::args().collect(); let res:f64=a[1].parse().unwrap(); let na:usize=a[2].parse().unwrap(); let ticks:usize=a[3].parse().unwrap(); let dump=a.get(4);
 let mut g=Rng(0x9E3779B97F4A7C15); let mut ps:Vec<P>=vec![]; let mut ch:Vec<(V,V)>=vec![];
 let top0=20.; let cx=256.;let cy=256.;
 for _ in 0..99{let d=loop{let d=-90.*(1.-g.u()).ln();if d<300.{break d}};let r=120.*g.u().sqrt();let t=g.r(0.,6.2831853);
  let c=[cx+r*t.cos(),cy+r*t.sin(),top0+d+4.];let s=[g.r(15.,25.),g.r(5.,10.),g.r(2.2,3.8)];ps.push(P::Ell(c,s,g.r(0.,3.14)));ch.push((c,s));}
 ch.sort_by(|a,b|a.0[2].partial_cmp(&b.0[2]).unwrap());
 let mut pts:Vec<V>=vec![[cx,cy,top0]]; let mut len=0.;
 let run=|a:V,b:V,ps:&mut Vec<P>,pts:&mut Vec<V>,g:&mut Rng|->f64{let d=sub(b,a);let l=dot(d,d).sqrt();let n=(l/3.).ceil().max(1.) as usize;let mut p=a;for i in 1..=n{let mut q=add(a,mul(d,i as f64/n as f64));if i<n{q=add(q,[g.r(-1.,1.),g.r(-1.,1.),g.r(-1.,1.)]);}ps.push(P::Cap(p,q,g.r(0.95,1.85)));pts.push(q);p=q;}l};
 for k in 0..3{let e=[cx+20.*(k as f64-1.),cy+10.*k as f64,top0+550.+70.*k as f64];len+=run([cx,cy,top0],e,&mut ps,&mut pts,&mut g);}
 for (c,_) in ch.iter(){let b=*pts.iter().min_by(|p,q|{let a=sub(**p,*c);let b=sub(**q,*c);dot(a,a).partial_cmp(&dot(b,b)).unwrap()}).unwrap();len+=run(b,*c,&mut ps,&mut pts,&mut g);}
 while len<20000.{let b=pts[(g.u()*pts.len() as f64) as usize];let t=g.r(0.,6.28);let l=g.r(20.,60.);let e=[(b[0]+l*t.cos()).clamp(40.,470.),(b[1]+l*t.sin()).clamp(40.,470.),(b[2]+g.r(-20.,30.)).clamp(top0,680.)];len+=run(b,e,&mut ps,&mut pts,&mut g);}
 let inv=1./res;let (vx,vy,vz)=((WX*inv) as usize,(WY*inv) as usize,(WZ*inv) as usize);
 let mut f=F{inv,res,nx:vx/64,ny:vy/64,nz:vz/64,top:vec![NONE;(vx/64)*(vy/64)*(vz/64)],node:vec![],pool:vec![]};
 let band=1.5_f64.max(2.*res);let bs=8.*res;let mut air=0u64;
 for p in &ps{let(lo,hi)=p.bb();let l=[0,1,2].map(|i|(((lo[i]-band)/bs).floor().max(0.)) as usize);let h=[0,1,2].map(|i|((hi[i]+band)/bs).floor() as usize);
  for bz in l[2]..=h[2]{for by in l[1]..=h[1]{for bx in l[0]..=h[0]{
   let c=[(bx as f64+0.5)*bs,(by as f64+0.5)*bs,(bz as f64+0.5)*bs]; if p.air(c)< -(band+bs*0.87){continue}
   let ti=(bx>>3)+f.nx*((by>>3)+f.ny*(bz>>3)); if f.top[ti]==NONE{f.top[ti]=(f.node.len()/512) as u32;f.node.resize(f.node.len()+512,NONE);}
   let ni=f.top[ti] as usize*512+(bx&7)+8*(by&7)+64*(bz&7); if f.node[ni]==NONE{f.node[ni]=(f.pool.len()/512) as u32;f.pool.resize(f.pool.len()+512,-127);}
   let o=f.node[ni] as usize*512; for z in 0..8{for y in 0..8{for x in 0..8{let q=[((bx*8+x) as f64+0.5)*res,((by*8+y) as f64+0.5)*res,((bz*8+z) as f64+0.5)*res];
    let d=(p.air(q)*inv*8.).round().clamp(-127.,127.) as i8;let i=o+x+8*y+64*z;if d>f.pool[i]{f.pool[i]=d;}}}}
  }}}}
 for v in &f.pool{if *v>0{air+=1}}
 eprintln!("res {} prims {} tunnel {:.1} m air {:.0} cm3 bricks {} field {:.1} MB",res,ps.len(),len/1000.,air as f64*res*res*res/1000.,f.pool.len()/512,f.pool.len() as f64/1e6);
 // surface field 1 mm, 4^3 bricks, direct top table
 let (gx,gy,gz)=(128usize,128usize,192usize);let mut ftop=vec![NONE;gx*gy*gz];let mut fp:Vec<u16>=vec![];
 let fi=|p:V|->(usize,usize){let(x,y,z)=(p[0] as usize,p[1] as usize,p[2] as usize);((x>>2)+gx*((y>>2)+gy*(z>>2)),(x&3)+4*(y&3)+16*(z&3))};
 // ants: 60% in ten shallowest chambers, 40% anywhere
 let mut pos:Vec<V>=vec![];let mut hd:Vec<V>=vec![];
 while pos.len()<na{let p=if (pos.len()*10)<na*6{let(c,s)=ch[(g.u()*10.) as usize];add(c,[g.r(-0.5,0.5)*s[1],g.r(-0.5,0.5)*s[1],0.])}else{pts[(g.u()*pts.len() as f64) as usize]};
  let (d,_)=f.sample(p);if d>0.3{pos.push(p);hd.push(norm([g.r(-1.,1.),g.r(-1.,1.),g.r(-0.3,0.3)]));}}
 if let Some(d)=dump{let mut o=std::fs::File::create(d).unwrap();let h=[f.nx,f.ny,f.nz,f.top.len(),f.node.len(),f.pool.len(),na];for v in h{o.write_all(&(v as u32).to_le_bytes()).unwrap();}
  for v in &f.top{o.write_all(&v.to_le_bytes()).unwrap();}for v in &f.node{o.write_all(&v.to_le_bytes()).unwrap();}
  while o.metadata().unwrap().len()%8!=0{o.write_all(&[0]).unwrap();}
  for i in 0..na{for k in 0..3{o.write_all(&pos[i][k].to_le_bytes()).unwrap();}for k in 0..3{o.write_all(&hd[i][k].to_le_bytes()).unwrap();}}
  let b:&[u8]=unsafe{std::slice::from_raw_parts(f.pool.as_ptr() as *const u8,f.pool.len())};o.write_all(b).unwrap();}
 const HB:usize=16384;let mut cs=vec![0u32;HB+1];let mut sp:Vec<[f64;4]>=vec![[0.;4];na];let mut ci=vec![0u32;na];let hc=|x:i32,y:i32,z:i32|->usize{((x.wrapping_mul(73856093)^y.wrapping_mul(19349663)^z.wrapping_mul(83492791)) as u32 as usize)&(HB-1)};
 let h0=0.5;let step=22./60.;let mut seen=0u64;let mut blocked=0u64;let mut acc=0u64;let warm=100;let mut t0=Instant::now();let mut rs:Vec<Rng>=(0..na).map(|i|Rng(0x1234567+(i as u64+1)*0x9E3779B97F4A7C15)).collect();
 let mode=std::env::var("GEOM").is_ok();
 for t in 0..warm+ticks{ if t==warm{t0=Instant::now();seen=0;blocked=0;}
  if !mode{cs.fill(0);for i in 0..na{let p=pos[i];let c=hc((p[0]*0.25) as i32,(p[1]*0.25) as i32,(p[2]*0.25) as i32);ci[i]=c as u32;cs[c+1]+=1;}for c in 0..HB{cs[c+1]+=cs[c];}for i in (0..na).rev(){let c=ci[i] as usize;cs[c+1]-=1;let k=cs[c+1] as usize;sp[k]=[pos[i][0],pos[i][1],pos[i][2],i as f64];}}
  for i in 0..na{let p=pos[i];
   let (d,g0)=f.sample(p);let n0=norm(g0);let t1=norm(cross(n0,hd[i]));let t2=cross(t1,n0);
   let mut n=n0;for (a,b) in [(0.3,0.),(-0.3,0.),(0.,0.3),(0.,-0.3)]{let(_,q)=f.sample(add(p,add(mul(t1,a),mul(t2,b))));n=add(n,norm(q));}n=norm(n);
   let ang=(rs[i].u()-0.5)*0.35;let mut h=norm(sub(hd[i],mul(n,dot(hd[i],n))));let sd=cross(n,h);h=norm(add(h,mul(sd,ang)));
   let q=add(p,mul(h,step));let(d2,g2)=f.sample(q);let q=add(q,mul(norm(g2),h0-d2));
   let mut ok=true;for s in [1.5,-1.5]{let e=add(q,mul(h,s));let(d3,g3)=f.sample(e);let e2=add(e,mul(norm(g3),h0-d3));let(d4,_)=f.sample(e2);if d4<0.2{ok=false;}}
   if !mode{let mut best=0u32;let mut turn=0.;for (k,s) in [(-1.,0.62f64),(0.,0.),(1.,0.62)]{let dir=add(mul(h,s.cos()),mul(sd,k*s.sin()));let e=add(q,mul(dir,4.5));let(d5,g5)=f.sample(e);let e=add(e,mul(norm(g5),h0-d5));
     if e[0]<1.||e[1]<1.||e[2]<1.||e[0]>510.||e[1]>510.||e[2]>766.{continue}
     let(b,o)=fi(e);let v=if ftop[b]==NONE{0}else{fp[ftop[b] as usize*64+o] as u32};if v>best{best=v;turn=k;}}
    h=norm(add(h,mul(sd,turn*0.02)));
    let(cx,cy,cz)=((q[0]*0.25) as i32,(q[1]*0.25) as i32,(q[2]*0.25) as i32);let mut nn=0;
    for z in cz-1..=cz+1{for y in cy-1..=cy+1{for x in cx-1..=cx+1{let c=hc(x,y,z);let (a,b)=(cs[c+1] as usize,if c+2<=HB{cs[c+2] as usize}else{na});for e in &sp[a..b]{let w=[e[0]-q[0],e[1]-q[1],e[2]-q[2]];nn+=(dot(w,w)<16.&&e[3]!=i as f64) as u64;}}}}seen+=nn;}
   if ok&&d>0.&&d2> -0.5{pos[i]=q;hd[i]=h;}else{blocked+=1;let r=&mut rs[i];hd[i]=norm([r.r(-1.,1.),r.r(-1.,1.),r.r(-1.,1.)]);if d<=0.05{pos[i]=add(p,mul(n0,0.3));}}
   if !mode{let(b,o)=fi(pos[i]);if ftop[b]==NONE{ftop[b]=(fp.len()/64) as u32;fp.resize(fp.len()+64,0);}let v=&mut fp[ftop[b] as usize*64+o];*v=v.saturating_add(30);acc+=*v as u64;}
  }}
 let s=t0.elapsed().as_secs_f64();println!("opt  res {} ants {} ns/ant-tick {:.0} ticks/s {:.0} neighbours {:.1} blocked {:.2} chk {}",res,na,s*1e9/(ticks*na) as f64,ticks as f64/s,seen as f64/(ticks*na) as f64,blocked as f64/(ticks*na) as f64,acc%997);
}
