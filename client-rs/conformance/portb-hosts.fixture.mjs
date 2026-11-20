// port-b's scene wiring files (crates/dfo-hosts): a toy room run through src/scenes/livingWorld/livingIndoors.js,
// written to fixtures/portb-hosts/indoors.json. The room's collider is plain sums the Rust test repeats exactly.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'portb-hosts');
mkdirSync(out, { recursive: true });

const L = await import('../../src/scenes/livingWorld/livingIndoors.js');

// The toy room: 10 x 8 m, a wall at x 4.9..5.1 for z < 5, a table at 2..3 x 2..3 (0.8 m high), a bed at 7.5..9 x
// 6.5..8 (0.5 m high, walked over). A body is 0.3 m round.
const R = 0.3;
const BOXES = [{ x0: 4.9, x1: 5.1, z0: -1, z1: 5, top: 9 }, { x0: 2, x1: 3, z0: 2, z1: 3, top: 0.8 }];
const blocked = (x, z) => BOXES.some((b) => x > b.x0 - R && x < b.x1 + R && z > b.z0 - R && z < b.z1 + R);
const collider = {
  move(q, dx, _dy, dz) {
    let nx = Math.min(10 - R, Math.max(R, q[0] + dx));
    if (blocked(nx, q[2])) nx = q[0];
    let nz = Math.min(8 - R, Math.max(R, q[2] + dz));
    if (blocked(nx, nz)) nz = q[2];
    q[0] = nx;
    q[2] = nz;
  },
  raycast(o, d, max) {
    let best = null;
    for (const b of BOXES) {
      if (o[1] >= b.top) continue;
      let t0 = -Infinity, t1 = Infinity, miss = false;
      for (const [p, v, lo, hi] of [[o[0], d[0], b.x0, b.x1], [o[2], d[2], b.z0, b.z1]]) {
        if (Math.abs(v) < 1e-12) { if (p < lo || p > hi) miss = true; continue; }
        const a = (lo - p) / v, c = (hi - p) / v;
        t0 = Math.max(t0, Math.min(a, c));
        t1 = Math.min(t1, Math.max(a, c));
      }
      if (miss || t0 > t1 || t1 < 0 || t0 > max) continue;
      const t = Math.max(0, t0);
      if (best == null || t < best) best = t;
    }
    return best;
  },
};
const floorAt = (x, _y, z) => {
  if (x < 0 || x > 10 || z < 0 || z > 8) return null;
  if (x >= 2 && x <= 3 && z >= 2 && z <= 3) return 0.8;
  if (x >= 7.5 && x <= 9 && z >= 6.5 && z <= 8) return 0.5;
  return 0;
};

const origin = [1, 0, 1];
const keep = [[3.6, 0, 6.4]];
const ways = [[9.5, 0, 0.5]];
const spots = L.soundRoom(origin, collider, floorAt, keep, ways);
const bed = L.bedStand([8.2, 0.5, 7.3], collider, floorAt);
const bedsOf = [...L.bedsOf(['ann', 'bob', 'cid', 'dee'], 3, 1234567, 1)];
const order = spots.map((_, i) => i).reverse();
const tables = L.tablesOf(spots, order, (i, j) => L.inSight(collider, spots[i], spots[j]));
const spread = L.spreadTables(spots, tables);
const tableOf = new Array(spots.length).fill(-1);
spread.forEach((tb, ti) => { for (const i of tb) tableOf[i] = ti; });
const faces = spots.map((_, i) => L.faceOf(spots, spread[tableOf[i]], i, collider));
const views = spots.map((p) => L.inView(collider, [1, 1.6, 1], p));
const walkable = (a, b) => { const q = [a[0], a[1] + 0.05, a[2]]; collider.move(q, b[0] - a[0], 0, b[2] - a[2], 1.8); return Math.hypot(q[0] - b[0], q[2] - b[2]) < 0.25; };
const standing = [{ id: 'ann', spot: 0, walking: false }, { id: 'bob', spot: 3, walking: false }, { id: 'cid', spot: 7, walking: true }, { id: 'dee', spot: -1, walking: false }];
const stirs = [];
for (let s = 0; s < Math.min(spots.length, 12); s++) for (let n = 1; n <= 3; n++) stirs.push([s, n, L.stirPlace({ spots, tableOf }, standing, 'ann', s, n, walkable)]);

// The whole room run: a tavern of six, talking, stirring, one a lodger up by their bed.
const people = ['ann', 'bob', 'cid', 'dee', 'eve', 'fay', 'gus'].map((id, k) => ({ id, name: `${id[0].toUpperCase()}${id.slice(1)} Smith`, job: k === 4 ? 'minstrel' : 'drinker', sex: k % 2 ? 'female' : 'male', faction: 0 }));
const town = {
  insideAt: () => people.map((res, k) => ({ res, e: { kind: k === 5 ? 'home' : 'tavern' } })),
  lodgersAt: () => [people[5]],
  dayOf: (t) => Math.floor(t / 1440),
  talkBeat: () => ({ roundMin: 4, lineMin: 0.05 }),
  typeOf: () => 15,
  greetingFor: (res, t, stopped) => (stopped ? `well met, ${res.id}` : null),
  lineCtx: () => ({ town: 'Toyton', region: 'Toy Bay' }),
};
let clock = 600;
let shut = 0;
const indoors = L.createLivingIndoors({
  sprites: { clear() {}, sync() {}, persons: () => [], batches: () => [] },
  building: () => ({ key: 4242, town }),
  collider: () => collider,
  floorAt,
  origin: () => origin,
  staticFeet: () => keep,
  waysIn: () => ways,
  clock: () => clock,
  beds: () => [[8.2, 0.5, 7.3]],
  rented: () => -1,
  doorsShut: (fn) => { shut++; return fn(); },
  questFeet: () => [],
});
const frames = [];
const feet = [1.5, 0, 1.5];
for (let k = 0; k < 40; k++) {
  indoors.frame(7, feet, 0.7, [feet[0], 1.6, feet[2]]);
  clock += 1;
  frames.push(indoors.stood().map((s) => [s.id, s.at, s.table, s.walking, s.bed]));
}

writeFileSync(join(out, 'indoors.json'), JSON.stringify({ spots, bed, bedsOf, order, tables, spread, faces, views, stirs, room: { spots: indoors.spots(), tableOf: indoors.tableOf(), beds: indoors.beds() }, frames, shut }));
console.log(`portb-hosts: ${spots.length} spots, ${frames.length} frames`);
