/* Scratch probe on a COPY of frozen v1.9.2 (D16): protein trips with queen begging off. */
import { load, EXPOSE_CURRENT } from "../../../../tools/harness.mjs";
const a=k=>process.argv.find(x=>x.startsWith("--"+k+"=")).split("=")[1];
const G=a("gain"),SEED=+a("seed"),DAYS=+a("days");
const tf=s=>{const o="QSOLICIT_GAIN:0.12,"; if(s.split(o).length!==2) throw new Error("anchor"); s=s.replace(o,"QSOLICIT_GAIN:"+G+",");
 const t="S.want[i]=1; S.pd[i]=0; S.trip[i]=0;"; if(s.split(t).length!==2) throw new Error("anchor2"); return s.replace(t,"globalThis.PT=(globalThis.PT||0)+1; "+t);};
globalThis.PT=0;
const m=load(new URL("../../../../controls/formica.html",import.meta.url).pathname,EXPOSE_CURRENT,tf); m.reset(SEED); m.marathon=false;
let maxpd=0,n=0,w=0,next=1,hung=0,larv=0;
while(m.simDay<DAYS&&m.queen.alive){ m.step(1/60);
  if(m.simDay>=next){next+=1; const A=m.ants; let c=0; for(let i=0;i<m.CFG.MAX_ANTS;i++) if(A.alive[i]){c++; if(A.pd[i]>maxpd)maxpd=A.pd[i];} w+=c;n++;
   const B=m.brood; for(let k=0;k<m.CFG.MAX_BROOD;k++) if(B.alive[k]&&B.stage[k]===1){larv++; if(B.hunger[k]>1)hung++;}}}
console.log([ "gain",G,"seed",SEED,"days",m.simDay.toFixed(0),"proteinTrips",globalThis.PT,"max pd sampled",maxpd.toFixed(3),"trigger",m.CFG.PDRIVE_TRIGGER,"meanWorkers",(w/n).toFixed(1),"stalledShare",(hung/Math.max(1,larv)).toFixed(3),"meals",m.logC.meals,"emerged",m.logC.emerged].join("\t"));
