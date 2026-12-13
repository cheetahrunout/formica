/* Reference ensemble, lifetime arm — one colony of frozen v1.9.2 from founding
   to extinction (or a day cap), driven headless through harness.mjs.

   Run from the repo root:
     node experiments/reference-v192/run-lifetime.mjs --arm=seasonal --seed=1 --out=DIR

   Writes three files per run into --out:
     <tag>.tsv          the build's own 28-column log (what summarise-runs.py reads)
     <tag>.states.tsv   time-averaged share of workers in each state, per window
     <tag>.brood.tsv    mean distance from the brood centroid by stage, per window

   The last two exist because v1.9.2 never logged them. Everything here is
   time-averaged over a window, never a snapshot (CLAUDE.md non-negotiable 2).
   formica.html is read, never edited; one run per process, because reset()
   does not clear the build's logger state. */
import { load, EXPOSE_CURRENT } from "../../harness.mjs";
import { writeFileSync } from "node:fs";

const arg=(k,d)=>{ const a=process.argv.find(x=>x.startsWith("--"+k+"="));
                   return a===undefined?d:a.split("=").slice(1).join("="); };
const ARM=arg("arm","seasonal"), SEED=+arg("seed",20260828), CAP=+arg("days",9000),
      OUT=arg("out","."), WINDOW=+arg("window",100), WARM_T=+arg("warm",22);
if(ARM!=="seasonal" && ARM!=="warm") throw new Error("unknown arm "+ARM);

// ants.st and brood.stage are not in the stock expose list; add getters for the
// position and state arrays this probe needs. Getters, never values.
const EXPOSE = EXPOSE_CURRENT + `
  get deepestRow(){return deepestRow;}, get mound(){return mound;},
`;
const m=load("./formica.html", EXPOSE);
m.reset(SEED);                       // forces the PRNG before buildWorld()
m.marathon=false;
if(ARM==="warm"){ m.seasons=false; m.setAmbient(WARM_T); }
if(typeof m.ants.st==="undefined" || typeof m.brood.stage==="undefined")
  throw new Error("expected ants.st and brood.stage on the build");

const NS=10, t0=Date.now();
let win={n:0, st:new Float64Array(NS), pop:0, off:0,
         bn:[0,0,0], br:[0,0,0], bs:0};
const stateRows=[], broodRows=[];
let nextState=0.25, nextBrood=5, winEnd=WINDOW, ticks=0, peak=0;

function sampleStates(){
  const A=m.ants, MAX=m.CFG.MAX_ANTS;
  let n=0;
  for(let i=0;i<MAX;i++) if(A.alive[i]){
    n++; win.st[A.st[i]]++;
  }
  win.pop+=n; win.n++; if(n>peak) peak=n;
}
function sampleBrood(){
  const B=m.brood, MAX=m.CFG.MAX_BROOD;
  let cx=0, cy=0, n=0;
  for(let k=0;k<MAX;k++) if(B.alive[k]){ cx+=B.x[k]; cy+=B.y[k]; n++; }
  if(n<12) return;                   // a centroid of a handful means nothing
  cx/=n; cy/=n;
  for(let k=0;k<MAX;k++) if(B.alive[k]){
    const s=B.stage[k]; if(s<0||s>2) continue;
    win.bn[s]++; win.br[s]+=Math.hypot(B.x[k]-cx, B.y[k]-cy);
  }
  win.bs++;
}
function closeWindow(){
  const tot=win.st.reduce((a,b)=>a+b,0);
  stateRows.push([winEnd-WINDOW, winEnd, (win.n?win.pop/win.n:0).toFixed(1),
    ...Array.from(win.st, v=>tot?(v/tot).toFixed(4):"")].join("\t"));
  broodRows.push([winEnd-WINDOW, winEnd, win.bs,
    ...[0,1,2].map(s=>win.bn[s]), ...[0,1,2].map(s=>win.bn[s]?(win.br[s]/win.bn[s]).toFixed(2):"")
  ].join("\t"));
  win={n:0, st:new Float64Array(NS), pop:0, off:0, bn:[0,0,0], br:[0,0,0], bs:0};
  winEnd+=WINDOW;
}

let ended="day cap";
while(m.simDay<CAP){
  m.step(1/60); ticks++;
  if(m.simDay>=nextState){ sampleStates(); nextState+=0.25; }
  if(m.simDay>=nextBrood){ sampleBrood(); nextBrood+=5; }
  if(m.simDay>=winEnd) closeWindow();
  if(!m.queen.alive && m.antCount===0 && m.countBrood()===0){ ended="colony extinct"; break; }
}
if(win.n) closeWindow();

const tag="formica-ref-"+ARM+"-seed"+SEED;
const hdr="# formica v1.9.2 reference ensemble  arm="+ARM+" seed="+SEED
  +(ARM==="warm"?" warm="+WARM_T:"")+" ended="+ended.replace(/ /g,"_")
  +" endDay="+m.simDay.toFixed(1)+" peakPop="+peak+" window="+WINDOW+"\n";
writeFileSync(OUT+"/"+tag+".tsv", m.logText(ended));
writeFileSync(OUT+"/"+tag+".states.tsv", hdr
  +"# share of live workers in each state, sampled every 0.25 sim-day, averaged over the window\n"
  +["from","to","meanPop",...Array.from({length:NS},(_,i)=>"st"+i)].join("\t")+"\n"
  +stateRows.join("\n")+"\n");
writeFileSync(OUT+"/"+tag+".brood.tsv", hdr
  +"# mean distance (px) from the brood centroid by stage, sampled every 5 sim-days when >=12 brood\n"
  +["from","to","samples","nEgg","nLarva","nPupa","rEgg","rLarva","rPupa"].join("\t")+"\n"
  +broodRows.join("\n")+"\n");
const secs=(Date.now()-t0)/1000;
console.log([ARM,SEED,ended.replace(/ /g,"_"),m.simDay.toFixed(1),peak,ticks,
  secs.toFixed(0),(ticks/secs).toFixed(0)].join("\t"));
