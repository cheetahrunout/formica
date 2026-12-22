// JS port of the same hot loop, same dumped world and start state. V8 against rustc on one machine.
import {readFileSync} from "node:fs"; import {performance} from "node:perf_hooks";
const file=process.argv[2],res=+process.argv[3],ticks=+process.argv[4],GEOM=!!process.env.GEOM;
const buf=readFileSync(file).buffer; const h=new Uint32Array(buf,0,7);const [nx,ny,nz,nt,nn,np,na]=h;let o=28;
const top=new Uint32Array(buf,o,nt);o+=nt*4;const node=new Uint32Array(buf,o,nn);o+=nn*4;while(o%8)o++;
const A=new Float64Array(buf.slice(o,o+na*48));o+=na*48;const pool=new Int8Array(buf,o,np);
const NONE=0xffffffff,inv=1/res;
const pos=new Float64Array(na*3),hd=new Float64Array(na*3);for(let i=0;i<na;i++)for(let k=0;k<3;k++){pos[i*3+k]=A[i*6+k];hd[i*3+k]=A[i*6+3+k];}
let sd_=0,sx=0,sy=0,sz=0;
function brick(x,y,z){const n=top[(x>>6)+nx*((y>>6)+ny*(z>>6))];if(n===NONE)return NONE;return node[n*512+((x>>3)&7)+8*((y>>3)&7)+64*((z>>3)&7)];}
function at(x,y,z){const b=brick(x,y,z);return b===NONE?-16:pool[b*512+(x&7)+8*(y&7)+64*(z&7)]*0.125;}
function sample(px,py,pz){const fx=px*inv-.5,fy=py*inv-.5,fz=pz*inv-.5;const ix=fx|0,iy=fy|0,iz=fz|0,u=fx-ix,v=fy-iy,w=fz-iz;
 let c0,c1,c2,c3,c4,c5,c6,c7;if((ix&7)<7&&(iy&7)<7&&(iz&7)<7){const b=brick(ix,iy,iz);if(b===NONE){sd_=-4;sx=0;sy=0;sz=1;return;}
  const q=b*512+(ix&7)+8*(iy&7)+64*(iz&7);c0=pool[q]*.125;c1=pool[q+1]*.125;c2=pool[q+8]*.125;c3=pool[q+9]*.125;c4=pool[q+64]*.125;c5=pool[q+65]*.125;c6=pool[q+72]*.125;c7=pool[q+73]*.125;}
 else{c0=at(ix,iy,iz);c1=at(ix+1,iy,iz);c2=at(ix,iy+1,iz);c3=at(ix+1,iy+1,iz);c4=at(ix,iy,iz+1);c5=at(ix+1,iy,iz+1);c6=at(ix,iy+1,iz+1);c7=at(ix+1,iy+1,iz+1);}
 const x00=c0+(c1-c0)*u,x10=c2+(c3-c2)*u,x01=c4+(c5-c4)*u,x11=c6+(c7-c6)*u,y0=x00+(x10-x00)*v,y1=x01+(x11-x01)*v;
 sz=y1-y0;sy=(x10-x00)*(1-w)+(x11-x01)*w;sx=((c1-c0)*(1-v)+(c3-c2)*v)*(1-w)+((c5-c4)*(1-v)+(c7-c6)*v)*w;sd_=(y0+(y1-y0)*w)*res;}
function gn(){const l=Math.sqrt(sx*sx+sy*sy+sz*sz);if(l<1e-9){sx=0;sy=0;sz=1;}else{const k=1/l;sx*=k;sy*=k;sz*=k;}}
const gx=128,gy=128,gz=192,ftop=new Uint32Array(gx*gy*gz).fill(NONE),fp=new Uint16Array(64*200000);let fn=0;
const HB=16384,head=new Int32Array(HB),next=new Int32Array(na);const hc=(x,y,z)=>(Math.imul(x,73856093)^Math.imul(y,19349663)^Math.imul(z,83492791))&(HB-1);
let sr=1234567;const rnd=()=>{sr=sr+0x6D2B79F5|0;let t=Math.imul(sr^sr>>>15,1|sr);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296;};
const h0=.5,step=22/60,warm=100;let t0=0,seen=0,blocked=0;
for(let t=0;t<warm+ticks;t++){if(t===warm){t0=performance.now();seen=0;blocked=0;}
 if(!GEOM){head.fill(-1);for(let i=0;i<na;i++){const c=hc(pos[i*3]*.25|0,pos[i*3+1]*.25|0,pos[i*3+2]*.25|0);next[i]=head[c];head[c]=i;}}
 for(let i=0;i<na;i++){const I=i*3,px=pos[I],py=pos[I+1],pz=pos[I+2];let hx=hd[I],hy=hd[I+1],hz=hd[I+2];
  sample(px,py,pz);const d=sd_;gn();const n0x=sx,n0y=sy,n0z=sz;
  let ax=n0y*hz-n0z*hy,ay=n0z*hx-n0x*hz,az=n0x*hy-n0y*hx,l=Math.sqrt(ax*ax+ay*ay+az*az);if(l<1e-9){ax=0;ay=0;az=1;}else{ax/=l;ay/=l;az/=l;}
  const bx=ay*n0z-az*n0y,by=az*n0x-ax*n0z,bz=ax*n0y-ay*n0x;let nxx=n0x,nyy=n0y,nzz=n0z;
  sample(px+.3*ax,py+.3*ay,pz+.3*az);gn();nxx+=sx;nyy+=sy;nzz+=sz;sample(px-.3*ax,py-.3*ay,pz-.3*az);gn();nxx+=sx;nyy+=sy;nzz+=sz;
  sample(px+.3*bx,py+.3*by,pz+.3*bz);gn();nxx+=sx;nyy+=sy;nzz+=sz;sample(px-.3*bx,py-.3*by,pz-.3*bz);gn();nxx+=sx;nyy+=sy;nzz+=sz;
  l=1/Math.sqrt(nxx*nxx+nyy*nyy+nzz*nzz||1);nxx*=l;nyy*=l;nzz*=l;
  const ang=(rnd()-.5)*.35;let k=hx*nxx+hy*nyy+hz*nzz;hx-=k*nxx;hy-=k*nyy;hz-=k*nzz;l=1/Math.sqrt(hx*hx+hy*hy+hz*hz||1);hx*=l;hy*=l;hz*=l;
  const ux=nyy*hz-nzz*hy,uy=nzz*hx-nxx*hz,uz=nxx*hy-nyy*hx;hx+=ux*ang;hy+=uy*ang;hz+=uz*ang;l=1/Math.sqrt(hx*hx+hy*hy+hz*hz||1);hx*=l;hy*=l;hz*=l;
  let qx=px+hx*step,qy=py+hy*step,qz=pz+hz*step;sample(qx,qy,qz);const d2=sd_;gn();k=h0-d2;qx+=sx*k;qy+=sy*k;qz+=sz*k;
  let ok=true;for(let s=1.5;s>-2;s-=3){let ex=qx+hx*s,ey=qy+hy*s,ez=qz+hz*s;sample(ex,ey,ez);k=h0-sd_;gn();sample(ex+sx*k,ey+sy*k,ez+sz*k);if(sd_<.2)ok=false;}
  if(!GEOM){let best=0,turn=0;for(let m=-1;m<=1;m++){const cs=m===0?1:Math.cos(.62),sn=m===0?0:m*Math.sin(.62);let ex=qx+(hx*cs+ux*sn)*4.5,ey=qy+(hy*cs+uy*sn)*4.5,ez=qz+(hz*cs+uz*sn)*4.5;
    sample(ex,ey,ez);k=h0-sd_;gn();ex+=sx*k;ey+=sy*k;ez+=sz*k;if(ex<1||ey<1||ez<1||ex>510||ey>510||ez>766)continue;const X=ex|0,Y=ey|0,Z=ez|0;const b=ftop[(X>>2)+gx*((Y>>2)+gy*(Z>>2))];const v=b===NONE?0:fp[b*64+(X&3)+4*(Y&3)+16*(Z&3)];if(v>best){best=v;turn=m;}}
   hx+=ux*turn*.02;hy+=uy*turn*.02;hz+=uz*turn*.02;l=1/Math.sqrt(hx*hx+hy*hy+hz*hz||1);hx*=l;hy*=l;hz*=l;
   const cx=qx*.25|0,cy=qy*.25|0,cz=qz*.25|0;for(let z=cz-1;z<=cz+1;z++)for(let y=cy-1;y<=cy+1;y++)for(let x=cx-1;x<=cx+1;x++){let j=head[hc(x,y,z)];while(j>=0){const wx=pos[j*3]-qx,wy=pos[j*3+1]-qy,wz=pos[j*3+2]-qz;if(j!==i&&wx*wx+wy*wy+wz*wz<16)seen++;j=next[j];}}}
  if(ok&&d>0&&d2>-.5){pos[I]=qx;pos[I+1]=qy;pos[I+2]=qz;hd[I]=hx;hd[I+1]=hy;hd[I+2]=hz;}else{blocked++;let a=rnd()*2-1,b=rnd()*2-1,c=rnd()*2-1;l=1/Math.sqrt(a*a+b*b+c*c||1);hd[I]=a*l;hd[I+1]=b*l;hd[I+2]=c*l;if(d<=.05){pos[I]=px+n0x*.3;pos[I+1]=py+n0y*.3;pos[I+2]=pz+n0z*.3;}}
  if(!GEOM){const X=pos[I]|0,Y=pos[I+1]|0,Z=pos[I+2]|0,T=(X>>2)+gx*((Y>>2)+gy*(Z>>2));if(ftop[T]===NONE)ftop[T]=fn++;const q=ftop[T]*64+(X&3)+4*(Y&3)+16*(Z&3);fp[q]=Math.min(65535,fp[q]+30);}
 }}
const s=(performance.now()-t0)/1000;console.log(`node res ${res} ants ${na} ns/ant-tick ${(s*1e9/(ticks*na)).toFixed(0)} ticks/s ${(ticks/s).toFixed(0)} neighbours ${(seen/(ticks*na)).toFixed(1)} blocked ${(blocked/(ticks*na)).toFixed(2)}`);
