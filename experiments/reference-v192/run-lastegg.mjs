/* Laying pauses in frozen v1.9.2, and which of them the dormancy clock caused
 * (OPEN-DECISIONS X2). One row per pause of at least 5 days without an egg.
 *   node experiments/reference-v192/run-lastegg.mjs --year=300 --seed=101 --days=1500
 * A pause is the clock's when the `dormant` flag is set inside it; `flagMinusLast`
 * says how long after the last egg. The model is not changed: this only watches. */
import { load, EXPOSE_CURRENT } from "../../harness.mjs";
const arg = k => { const v = process.argv.find(x => x.startsWith("--" + k + "=")); if (!v) throw new Error("need --" + k); return v.split("=")[1]; };
const YEAR = +arg("year"), SEED = +arg("seed"), DAYS = +arg("days"), MIN = 5;
const m = load(new URL("../../formica.html", import.meta.url).pathname, EXPOSE_CURRENT);
m.reset(SEED); m.CFG.SEASON.YEAR = YEAR; m.marathon = false;
let laid = 0, last = null, lastT = 0, was = false, flag = null, workers = false;
const pauses = [], flags = [], reacts = [];
const close = resume => { if (last !== null && m.simDay - last >= MIN) pauses.push({ last, lastT, resume, flag }); };
while (m.simDay < DAYS && m.queen.alive) {
  m.step(1 / 60);
  const d = m.simDay, L = m.logC.laid;
  if (m.antCount > 0) workers = true;
  if (L > laid) { close(d); laid = L; last = d; lastT = m.ambient; flag = null; }
  if (m.queen.dormant && !was) { flags.push(d); if (last !== null) flag = d; }
  if (!m.queen.dormant && was) reacts.push(d);
  was = m.queen.dormant;
}
close(null);
const f = (x, n) => x === null ? "" : x.toFixed(n);
console.log(`# build=current year=${YEAR} seed=${SEED} days=${DAYS} minPause=${MIN} everHadWorkers=${workers} queenAlive=${m.queen.alive} endDay=${m.simDay.toFixed(1)}`);
console.log(`# flags=${flags.map(x => x.toFixed(2)).join(",")} reactivations=${reacts.map(x => x.toFixed(2)).join(",")}`);
console.log("year\tlastEgg\tlastT\tresume\tflag\tflagMinusLast\treactToLast");
for (const p of pauses) {
  const r = reacts.filter(x => x < p.last).pop();
  console.log([YEAR, f(p.last, 2), f(p.lastT, 2), f(p.resume, 2), f(p.flag, 2), p.flag === null ? "" : f(p.flag - p.last, 2), r === undefined ? "" : f(p.last - r, 2)].join("\t"));
}
