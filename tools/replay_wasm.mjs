// The run of crates/formica-core/examples/replay.rs in WebAssembly, printed the same way.
// node tools/replay_wasm.mjs MODULE VOXELS_PER_MM ANTS SEED TICKS EVERY
import { readFileSync } from 'node:fs';
const [file, ...numbers] = process.argv.slice(2);
const [perMm, ants, seed, ticks, every] = numbers.map(Number);
if (![perMm, ants, seed, ticks, every].every(Number.isInteger)) throw new Error('a module and five whole numbers');
const { exports: engine } = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(file)), {});
const began = performance.now();
const line = tick => `${tick} ${BigInt.asUintN(64, engine.hash()).toString(16).padStart(16, '0')}\n`;
engine.start(perMm, ants, seed);
let out = line(0);
for (let tick = every; tick <= ticks; tick += every) { engine.run(every); out += line(tick); }
process.stdout.write(out);
console.error(`wasm: ${((performance.now() - began) / 1000).toFixed(1)} s`);
