/* Scratch probe on a COPY of frozen v1.9.2: dormancy onset on the last egg (X2 b) beside the flag. */
import { load, EXPOSE_CURRENT } from "../../../../tools/harness.mjs";
const a=k=>process.argv.find(x=>x.startsWith("--"+k+"=")).split("=")[1];
const YEAR=+a("year"),SEED=+a("seed"),DAYS=+a("days");
const m=load(new URL("../../../../controls/formica.html",import.meta.url).pathname,EXPOSE_CURRENT); m.reset(SEED); m.CFG.SEASON.YEAR=YEAR; m.marathon=false;
let laid=0,last=null,lastT=0,wasD=false,flag=null,react=null,anyWorker=false; const out=[]; let warmSince=null;
let halt=null; const flags=[],reacts=[];
while(m.simDay<DAYS&&m.queen.alive){
  m.step(1/60); const d=m.simDay, L=m.logC.laid;
  if(m.antCount>0) anyWorker=true;
  if(L>laid){ if(last!==null&&d-last>=5) out.push({last,lastT,resume:d,flag:halt&&halt.flag,react});
    laid=L; last=d; lastT=m.ambient; halt={flag:null}; }
  if(m.queen.dormant&&!wasD){ flag=d; if(halt&&halt.flag===null) halt.flag=d; }
  if(!m.queen.dormant&&wasD) react=d, reacts.push(d);
  wasD=m.queen.dormant;
  if(m.queen.dormant&&flag===d) flags.push(d);
}
if(last!==null&&m.simDay-last>=5) out.push({last,lastT,resume:null,flag:halt&&halt.flag});
console.log(`# year ${YEAR} seed ${SEED} worker=${anyWorker} flags=${flags.map(x=>x.toFixed(1))} reacts=${reacts.map(x=>x.toFixed(1))}`);
for(const o of out){ const pr=reacts.filter(x=>x<o.last).pop();
  console.log([YEAR,SEED,"lastEgg",o.last.toFixed(2),"T",o.lastT.toFixed(2),"resume",o.resume?o.resume.toFixed(1):"-","flagInSpell",o.flag?o.flag.toFixed(1):"none","flag-last",o.flag?(o.flag-o.last).toFixed(2):"-","react->last",pr?(o.last-pr).toFixed(1):"-"].join("\t")); }
