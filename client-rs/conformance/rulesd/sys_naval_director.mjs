// navalDirector.js against crates/dfo-rulesd systems::naval::director: the class draws, the encounters' pairs, the
// weights, the clocks, the waters, the seed base, the host's ships made whole, and scripted runs of the director.
import {
  encounterClasses, weightedPick, factionWeights, trafficSeconds, watersOf, seedBaseOf, encounterRng, directorShips,
  createNavalDirector, SEED_SALT, ENCOUNTERS,
} from '../../../src/systems/naval/navalDirector.js';
import { classFor } from '../../../src/systems/naval/navalShips.js';
import { rulesdCases, mulberry32 } from './cases.mjs';

const c = rulesdCases();
const r0 = mulberry32(5);
for (const faction of ['pirate', 'merchant', 'navy', 'nobody'])
  for (const level of [-3, 0, 1, 2.9, 3, 4, 6, 7, 9, 30, NaN])
    for (const r of [0, 0.2, 0.5, 0.999, 1, -1, NaN, r0()]) c.add('classFor', [faction, level, r], classFor(faction, level, r)?.id ?? null);
for (const kind of ['plunder', 'patrol', 'other'])
  for (const level of [0, 1, 3, 4, 5, 7, 9, 12])
    for (let seed = 1; seed <= 4; seed++) {
      const p = encounterClasses(kind, level, mulberry32(seed));
      c.add('encounterClasses', [kind, level, seed], p ? [p.hunter.id, p.quarry.id] : null);
    }
for (const w of [{ a: 1, b: 2, c: 0 }, { a: 0 }, {}, ENCOUNTERS, { x: -1, y: 3 }])
  for (const r of [0, 0.1, 0.33, 0.5, 0.99, 1, 2, -1, NaN]) c.add('weightedPick', [Object.entries(w), r], weightedPick(w, r));
for (const nearPort of [false, true]) for (const deep of [false, true]) for (const notoriety of [0, 49, 50, 100])
  c.add('factionWeights', [nearPort, notoriety, deep], Object.entries(factionWeights({ nearPort, notoriety, deep })));
for (const [dt, real, last] of [[1, undefined, null], [NaN, undefined, null], [-2, undefined, 5], [0.5, 10, null], [0.5, 10, 7], [0.5, 10, 12], [3, Infinity, 1], [-0, NaN, NaN]])
  c.add('trafficSeconds', [dt, real ?? '#undef', last], trafficSeconds(dt, real, last));
for (const [nearPort, portPx] of [[true, 20], [false, 12], [false, 11.9], [false, null], [false, Infinity], [false, 40]])
  c.add('watersOf', [nearPort, portPx], watersOf({ nearPort, portPx }));
// TAMRIEL-WIDE: pixels past the Bay too (Morrowind's coast, the Abecean far west)
for (const [px, py, day] of [[0, 0, 0], [210, 140, 12], [3990, 1200, 400], [-12, 5000, 1], [2.7, -3.2, 9.9]])
  for (const salt of [SEED_SALT, SEED_SALT ^ 0xbeef]) c.add('seedBaseOf', [px, py, day, salt], seedBaseOf(px, py, day, salt));
for (const seed of [0, 1, 0xffffffff, 123456789]) { const r = encounterRng(seed); c.add('encounterRng', [seed], [r(), r(), r()]); }

{
  const entries = { a: { ship: { cls: { fisher: true }, target: null }, fisher: true }, b: { ship: { cls: {}, target: 'c' } }, c: { ship: { cls: {}, target: 'a' } }, d: { ship: { cls: { fisher: true }, target: 'b' }, fisher: false }, e: { ship: { cls: {}, target: 'f' } } };
  const ships = [
    { id: 'a', engaged: false, theirs: false }, { id: 'b', engaged: true, theirs: false }, { id: 'c', engaged: false, theirs: false },
    { id: 'd', engaged: true, theirs: false }, { id: 'e', engaged: true, theirs: true }, { id: 'f', engaged: false, theirs: false }, { id: 'g', engaged: false, theirs: true },
  ];
  const before = structuredClone(ships);
  const entryJson = Object.fromEntries(Object.entries(entries).map(([k, v]) => [k, { fisherClass: !!v.ship.cls.fisher, fisher: !!v.fisher, target: v.ship.target ?? null }]));
  c.add('directorShips', [before, entryJson], directorShips(ships, (id) => entries[id]).map((x) => ({ id: x.id, engaged: !!x.engaged, theirs: !!x.theirs, berthed: !!x.berthed })));
}

// scripted runs
const openWater = (x, z, hull) => Math.abs(Math.floor(x / 97) + Math.floor(z / 89) + hull) % 3 !== 0;
const SCRIPTS = [];
const rs = mulberry32(99);
for (let s = 0; s < 40; s++) {
  const steps = [];
  const kind = s % 8;
  let real = kind === 3 ? 1000 : undefined;
  for (let t = 0; t < 36; t++) {
    if (real !== undefined) real += rs() * 40;
    const player = [rs() * 4000 - 2000, 1, rs() * 4000 - 2000];
    const ships = [];
    for (let n = 0; n < Math.floor(rs() * 4); n++)
      ships.push({ id: `s${n}`, pos: [player[0] + rs() * 4000 - 2000, 0, player[2] + rs() * 4000 - 2000], classId: ['pirateFlagship', 'navyCutter', 'merchantCoaster', 'legendWake'][n], engaged: rs() < 0.2, afloat: rs() < 0.1 ? false : undefined, theirs: rs() < 0.15, berthed: rs() < 0.1 });
    const ctx = {
      density: [1, 2, 4, 0, 4, 2, 4, 4][kind], player, players: rs() < 0.3 ? [player, [player[0] + 500, 0, player[2] - 300]] : [],
      level: kind === 5 ? undefined : 1 + Math.floor(rs() * 12), ships, nearPort: rs() < 0.25, deep: kind === 6 || rs() < 0.2,
      notoriety: rs() < 0.3 ? 60 : 0, seedBase: Math.floor(rs() * 2 ** 32), seaY: rs() < 0.5 ? undefined : -0.5,
      distress: kind === 2 && rs() < 0.6 ? [player[0] + 30, 0, player[2]] : null, relieving: rs() < 0.1, reliefSure: rs() < 0.3,
      ether: kind === 7 ? { band: { id: 'veil', level: 2, pirate: 1.5 }, legend: rs() < 0.7 ? { id: 'wake', classId: 'legendWake' } : null } : null,
      legends: rs() < 0.2 ? ['other'] : [], real,
    };
    if (t === 18 && kind === 4) ctx.reset = true;
    steps.push({ dt: rs() * 40, ctx });
  }
  SCRIPTS.push({ seed: s + 1, steps });
}
for (const { seed, steps } of SCRIPTS) {
  const d = createNavalDirector({ random: mulberry32(seed) });
  const outs = [];
  for (const { dt, ctx } of steps) {
    if (ctx.reset) d.reset();
    outs.push(d.step(dt, { ...ctx, isOpenWater: openWater }));
  }
  d.count = d.count + 0.7;
  c.add('run', [seed, JSON.parse(JSON.stringify(steps))], { outs: JSON.parse(JSON.stringify(outs)), count: d.count });
}
console.log(`sys_naval_director: ${c.write('sys_naval_director.json')} cases`);
