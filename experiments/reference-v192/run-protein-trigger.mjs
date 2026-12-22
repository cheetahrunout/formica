/* Does larval contact send out protein foragers in frozen v1.9.2 (OPEN-DECISIONS
 * D16)? Counts protein trips with the queen's begging on (gain 0.12) or off (0).
 *   node experiments/reference-v192/run-protein-trigger.mjs --gain=0 --seed=101 --days=700
 * The file on disk is not touched: gain and counter go in as a load-time transform. */
import { load, EXPOSE_CURRENT } from "../../harness.mjs";
const arg = k => { const v = process.argv.find(x => x.startsWith("--" + k + "=")); if (!v) throw new Error("need --" + k); return v.split("=")[1]; };
const GAIN = arg("gain"), SEED = +arg("seed"), DAYS = +arg("days");
const once = (s, a, b) => { if (s.split(a).length !== 2) throw new Error("anchor not found once: " + a); return s.replace(a, b); };
globalThis.PT = 0;
const m = load(new URL("../../formica.html", import.meta.url).pathname, EXPOSE_CURRENT, s =>
  once(once(s, "QSOLICIT_GAIN:0.12,", "QSOLICIT_GAIN:" + GAIN + ","), "S.want[i]=1; S.pd[i]=0; S.trip[i]=0;", "globalThis.PT+=1; S.want[i]=1; S.pd[i]=0; S.trip[i]=0;"));
m.reset(SEED); m.marathon = false;
let maxDrive = 0, days = 0, workers = 0, next = 1, begging = 0, larvae = 0;
while (m.simDay < DAYS && m.queen.alive) {
  m.step(1 / 60);
  if (m.simDay < next) continue;
  next += 1; days++;
  const A = m.ants, B = m.brood;
  for (let i = 0; i < m.CFG.MAX_ANTS; i++) if (A.alive[i]) { workers++; if (A.pd[i] > maxDrive) maxDrive = A.pd[i]; }
  for (let k = 0; k < m.CFG.MAX_BROOD; k++) if (B.alive[k] && B.stage[k] === 1) { larvae++; if (B.hunger[k] > 1) begging++; }
}
console.log("gain\tseed\tdays\tproteinTrips\tmaxDriveSampled\ttrigger\tmeanWorkers\tstalledLarvaShare\tmeals\temerged");
console.log([GAIN, SEED, m.simDay.toFixed(0), globalThis.PT, maxDrive.toFixed(3), m.CFG.PDRIVE_TRIGGER, (workers / days).toFixed(1), (begging / Math.max(1, larvae)).toFixed(3), m.logC.meals, m.logC.emerged].join("\t"));
