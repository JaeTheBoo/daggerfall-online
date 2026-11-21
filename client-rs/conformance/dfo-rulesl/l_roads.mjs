// src/world/tamrielRoadsClient.js roadsWorkerCount and `near`'s order against the Rust (crates/dfo-rulesl roads_client):
// fixtures/dfo-rulesl/l_roads.json. `near` is a closure over the client's queue: its sort is recomposed here over
// made-up regions' cores (the same distance, the same stable sort).
const src = '../../../src/';
const { roadsWorkerCount, LAND_BUDGET_MS, WORKER_DEATHS } = await import(`${src}world/tamrielRoadsClient.js`);
const { ruleslCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = ruleslCases();
const rng = mulberry32(72);

add('consts', [], [LAND_BUDGET_MS, WORKER_DEATHS]);
// No navigator, so the no-cores case reads the JS default (4) on every machine, as the Rust does.
Object.defineProperty(globalThis, 'navigator', { value: undefined, configurable: true });
for (const c of [undefined, 0, 1, 2, 3, 4, 5, 6, 7, 8, 16, 2.5]) add('workers', [c ?? null], roadsWorkerCount(c));
for (let k = 0; k < 60; k++) {
  const regions = Array.from({ length: 1 + Math.floor(rng() * 48) }, (_, id) => {
    const x0 = Math.floor(rng() * 20) * 50, y0 = Math.floor(rng() * 10) * 50;
    return { id, core: { x0, y0, x1: x0 + 50, y1: y0 + 50 } };
  });
  const x = Math.floor(rng() * 1000), y = Math.floor(rng() * 500);
  const queue = [...regions];
  const d = (r) => Math.hypot((r.core.x0 + r.core.x1) / 2 - x, (r.core.y0 + r.core.y1) / 2 - y);
  queue.sort((a, b) => d(a) - d(b));
  add('near', [regions.map((r) => [r.core.x0, r.core.y0, r.core.x1, r.core.y1]), x, y], queue.map((r) => r.id));
}
console.log(`l_roads: ${write('l_roads.json')} cases`);
