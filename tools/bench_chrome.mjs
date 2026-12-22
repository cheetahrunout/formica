// Gate 3.2: the worlds of crates/formica-core/examples/gates_world.rs in Chrome, in one Web Worker.
//   RUSTFLAGS="-C target-feature=+simd128" cargo build --release --locked -p formica-wasm \
//     --target wasm32-unknown-unknown --target-dir target/wasm-simd
//   node tools/bench_chrome.mjs target/wasm-simd/wasm32-unknown-unknown/release/formica_wasm.wasm
// The state each world ends in is that of `gates_world 0.5`, which prints it too.
// Needs Playwright and its Chromium. Nothing else may run on the machine.
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { execSync } from 'node:child_process';
let playwright;
try { playwright = createRequire(import.meta.url)('playwright'); }
catch { playwright = createRequire(execSync('npm root -g').toString().trim() + '/')('playwright'); }
const module = readFileSync(process.argv[2]).toString('base64');

// Runs inside the worker.
const worker = `onmessage = async ({ data: { module, worlds } }) => {
  const bytes = Uint8Array.from(atob(module), c => c.charCodeAt(0));
  for (const [perMm, ants, half] of worlds) {
    const { exports: engine } = await WebAssembly.instantiate(await WebAssembly.compile(bytes), {});
    engine.start_nest(perMm, ants);
    engine.run_nest(900, half);
    const ticks = Math.floor(100000 / ants), all = [];
    for (let k = 0; k < 9; k++) { const t = performance.now(); engine.run_nest(ticks, half); all.push((performance.now() - t) / ticks / 1000); }
    postMessage({ perMm, ants, half, all, hash: BigInt.asUintN(64, engine.hash()).toString(16), mb: engine.memory.buffer.byteLength / 1e6 });
  }
  postMessage(null);
}`;
const browser = await playwright.chromium.launch();
const page = await browser.newPage();
console.log(`Gate 3.2. Chrome ${browser.version()}, one Web Worker. Million worker-ticks per second: the middle of nine stretches, and the fastest.`);
console.log('Pass on the workstation, at 0.5 mm with everyone awake: 0.6.\n');
const worlds = [[2, 5000, 0], [2, 5000, 1], [2, 1300, 0], [2, 1300, 1]];
const done = await page.evaluate(([worker, module, worlds]) => new Promise((ok, no) => {
  const w = new Worker(URL.createObjectURL(new Blob([worker], { type: 'text/javascript' }))), all = [];
  w.onerror = e => no(new Error(e.message));
  w.onmessage = ({ data }) => data ? all.push(data) : ok(all);
  w.postMessage({ module, worlds });
}), [worker, module, worlds]);
for (const { perMm, ants, half, all, hash, mb } of done) {
  all.sort((a, b) => a - b);
  const speed = t => (ants / t / 1e6).toFixed(3);
  console.log(`  ${ants} ants, ${1 / perMm} mm, ${half ? 'half at rest' : 'awake       '}: ${speed(all[4])} (fastest ${speed(all[0])}); ${(1 / all[4]).toFixed(0)} ticks/s; ${mb.toFixed(0)} MB; state ${hash}`);
}
await browser.close();
