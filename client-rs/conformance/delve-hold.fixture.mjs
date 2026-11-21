// A Delve site's foes (src/scenes/delve/delveHold.js createHoldFoes) driven through a mock pool: each step's word, its
// counts and every spawn it asked, for dfo-app's hosts/dungeon/delve_hold.rs test. Each step settles the awaited
// spawns before the pool is read, so nothing is in flight (the Rust pool stands a foe at once).
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { createHoldFoes } from '../../src/scenes/delve/delveHold.js';

const out = join(dirname(fileURLToPath(import.meta.url)), 'fixtures', 'delve-hold');
mkdirSync(out, { recursive: true });

const site = { i: 2, kind: 'hold', x: 10, y: 0, z: -4, r: 5, tier: 'regular', vault: null };
const picks = [5, 1, 7, 13, 2];
let k = 0,
  now = 0;
const pool = [];
const spawns = [];
const stood = [];
const host = {
  pick: () => picks[k++ % picks.length],
  spawn: async (type, at, opts) => {
    const f = { dead: false, entity: { health: 10 }, type, _at: at, _yaw: opts.yawRad };
    pool.push(f);
    stood.push(f);
    return f;
  },
  remove: (f) => {
    const j = pool.indexOf(f);
    if (j >= 0) pool[j] = { gone: true, dead: true, entity: { health: 0 } };
  },
  elites: () => false,
  alive: () => true,
  foes: () => pool.filter((f) => !f.gone),
  now: () => now,
  rolls: () => 0.5,
};
const h = createHoldFoes(site, host);
const settle = () => new Promise((r) => setTimeout(r, 0));
const steps = [];
const down = (n) => {
  pool[n].dead = true;
  pool[n].entity.health = 0;
};
const gone = (n) => {
  pool[n] = { gone: true, dead: true, entity: { health: 0 } };
};
async function step(op, arg) {
  if (op === 'on') h.on(arg);
  else if (op === 'down') down(arg);
  else if (op === 'gone') gone(arg);
  else if (op === 'now') now = arg;
  else if (op === 'pour') h.pour(arg[0], [arg[1][0], 0, 0]);
  else if (op === 'drift') h.drift([arg[0], 0, arg[1]]);
  else if (op === 'crumble') h.crumble();
  await settle();
  h.frame();
  await settle();
  const w = h.word({});
  steps.push([op, arg ?? null, [[w.o, w.kw, w.kn, w.wc, w.cf], h.sourceLive(0), h.driftLive(), pool.length]]);
}
await step('on', { k: 'wave', w: 1, wz: 3 });
await step('down', 0);
await step('gone', 1);
await step('down', 2);
await step('on', { k: 'wave', w: 2, wz: 2 });
await step('down', 3);
await step('on', { k: 'captain', traits: 1 });
await step('gone', 5);
await step('now', 1_000);
await step('now', 2_500);
await step('down', 6);
await step('pour', [0, [3, 0, 0]]);
await step('pour', [0, [3, 0, 0]]);
await step('drift', [4, 2]);
await step('down', 7);
await step('on', { k: 'failed' });
await step('on', { k: 'wave', w: 1, wz: 1 });
await step('crumble');
for (const f of stood) spawns.push([f.type, f._at, f._yaw, f._delve.w, f._delve.cap, f._delve.src ?? null, !!f._delve.drift]);
writeFileSync(join(out, 'hold.json'), JSON.stringify({ site, picks, steps, spawns }));
