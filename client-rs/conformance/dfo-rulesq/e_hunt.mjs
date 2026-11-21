// src/scenes/huntHost.js createBodyStamps, bodiesOf, bodiesHere and huntKind's rows and answered against the Rust
// (crates/dfo-rulesq hunt_bodies).
//
// Each case is a script over one stamp book and one huntKind: kills stamped, the clock moved past midnight, the bodies
// of the pool the mode stands read, a body's rows (with and without a door to loot by key), the knife started on a
// body, and harvests answered with and without a trophy.
const src = '../../../src/';
const { createBodyStamps, bodiesHere, huntKind } = await import(`${src}scenes/huntHost.js`);
const { setForagingHost } = await import(`${src}systems/foraging/foragingInstall.js`);
const { HIDES } = await import(`${src}net/professionLaw.js`);
const { rulesqCases, mulberry32 } = await import('./cases.mjs');

setForagingHost({ world: () => ({ inside: false, insideDungeon: false, insideCastle: false, locationType: 0, inLocationRect: false, hour: 12, climate: 230, region: 5, enemiesNear: false, carriedWeight: 0, maxEncumbrance: 100, swimming: false, exteriorWater: 'None' }) });
const { add, write } = rulesqCases();
const hideKeys = HIDES.map((h) => h.key);
for (let seed = 1; seed <= 80; seed++) {
  const rng = mulberry32(seed * 17 + 1);
  const pick = (a) => a[Math.floor(rng() * a.length)];
  let now = 1_763_700_000_000 + Math.floor(rng() * 80_000_000);
  const ids = mulberry32(seed);   // the ids' own die
  const start = now;
  const stamps = createBodyStamps({ nowMs: () => now, rand: (b) => { for (let i = 0; i < b.length; i++) b[i] = Math.floor(ids() * 256); } });
  const entities = Array.from({ length: 6 }, (_, i) => ({ id: i, mobileType: pick([0, 3, 4, 5, 6, 7, 9, 10, 11, 12, 13, 14, 17, 20, 255]) }));
  const pools = { street: null, dungeon: null, interior: null };
  const foesOf = () => entities.map((e) => ({ entity: e, dead: true, corpse: true }));
  const ops = [];
  const out = [];
  let opened = null;
  const kinds = [huntKind({ book: { state: {}, taken: () => false, counting: () => false, held: () => 0, store: () => ({ own: 0 }) }, bodies: () => [] }),
    huntKind({ book: { state: {}, taken: () => false, counting: () => false, held: () => 0, store: () => ({ own: 0 }) }, bodies: () => [], openLoot: (k) => { opened = k; }, trophy: (foe) => foe % 2 === 0 })];
  for (let s = 0; s < 30; s++) {
    const w = rng();
    if (w < 0.3) {
      const i = Math.floor(rng() * entities.length);
      ops.push(['stamp', i, entities[i].mobileType]);
      out.push(stamps.stamp(entities[i]));
    } else if (w < 0.38) {
      now += pick([60_000, 3_600_000, 86_400_000]);
      ops.push(['clock', now]);
      out.push(null);
    } else if (w < 0.65) {
      const mode = pick(['exterior', 'interior', 'dungeon', 'other']);
      const which = pick(['street', 'dungeon', 'interior']);
      const foes = foesOf().map((f) => ({ ...f, dead: rng() < 0.85, corpse: rng() < 0.9, at: rng() < 0.8 ? [rng(), 0, rng()] : null, lk: rng() < 0.7 ? `loot:${Math.floor(rng() * 9)}` : null }));
      for (const k of Object.keys(pools)) pools[k] = null;
      pools[which] = rng() < 0.9 ? { foes, corpseAt: (f) => f.at, corpseKeyOf: (f) => f.lk } : null;
      ops.push(['here', mode, which, pools[which] ? foes.map((f) => [f.dead, f.corpse, f.entity.id, f.at, f.lk]) : null]);
      const bs = bodiesHere(mode, pools, stamps);
      out.push(bs.map((b) => [b.key, b.foe, b.tier, b.hide, b.at(), b.lift, b.reach, b.lootKey()]));
      // the rows of each body, with no door to loot by key and with one
      for (const b of bs) {
        for (const kind of kinds) {
          const rows = kind.rows(b, { rank: () => 40, entity: {} });
          opened = null;
          for (const r of rows) r.open?.();
          out[out.length - 1].push(rows.map((r) => [r.id, r.verb, r.rest, r.ready, r.loot ?? null, !!r.open]), opened);
        }
      }
    } else if (w < 0.8) {
      const key = rng() < 0.7 ? `body:20413:${'ab'.repeat(6)}` : `body:20413:${'cd'.repeat(6)}`;
      const foe = pick([3, 4, 5, 9]);
      ops.push(['start', key, foe]);
      let ok = false;
      try {
        const r = kinds[1].start({ key, foe, tier: 1, hide: 'x' }, { harvest: 'hide' }, { entity: { stats: {} }, rank: () => 40, keyLabel: () => 'E' });
        ok = !r.refused;
      } catch { ok = false; }
      out.push(ok);
    } else {
      const d = { node: pick([null, '', `body:20413:${'ab'.repeat(6)}`, `body:20413:${'cd'.repeat(6)}`, `body:20413:${'ef'.repeat(6)}`]), trophy: rng() < 0.6, material: pick([null, ...hideKeys.slice(0, 4), 'nope']) };
      const k = pick([0, 1, 1]);
      ops.push(['answer', k, d]);
      const toasts = [];
      kinds[k].answered(d, (t) => toasts.push(t), null);
      out.push(toasts);
    }
  }
  add('script', [seed, start, ops], out);
}
console.log(`e_hunt: ${write('e_hunt.json')} cases`);
