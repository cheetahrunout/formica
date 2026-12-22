// frozen v1.9.2 founding at constant ambient 20/22/24 and seasonal; read-only use of the harness
import {load} from "../../../../tools/harness.mjs";
const f=new URL("../../../../controls/formica.html",import.meta.url).pathname;
for(const amb of [20,24,"season"]) for(const seed of [20260828,20260829,20260830]){
  const S=load(f); S.reset(seed); S.seasons = amb==="season"; if(amb!=="season") S.setAmbient(amb);
  let first=null, st=null, firstPupa=null, lastL=null; const dt=1/60;
  while(S.simDay<60){ S.step(dt);
    if(first===null && S.antCount>0){first=S.simDay; st={fat:S.queen.fat.toFixed(3),mus:S.queen.muscle.toFixed(3),crop:S.queen.crop.toFixed(3),laid:S.logC.laid,eaten:S.logC.bEaten,T:S.tempAt(S.queen.x,S.queen.y).toFixed(2)};}
  }
  console.log(amb,seed,"first eclosion",first&&first.toFixed(1),JSON.stringify(st),"emerged by 60:",S.logC.emerged,"laid",S.logC.laid,"eaten",S.logC.bEaten,"died",S.logC.bDied);
}
