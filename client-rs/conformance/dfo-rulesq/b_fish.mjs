// src/scenes/fishHost.js fishKind - the cast that stands ahead of the look (looseNodesOf: HELM-NET's busy hands,
// SHORE-CAST's waterAt, HIGH-CAST's waterY, the cast's key minted anew) and a haul answered (the act heard, the
// species logged once, a trophy once) - against the Rust (crates/dfo-rulesq fish_cast).
//
// Each case is a script over one fishKind: casts asked under a host's answers, hauls answered. The act the net is in
// (looseNodesOf's `acting`) is never live here: no act is started.
const src = '../../../src/';
const { fishKind } = await import(`${src}scenes/fishHost.js`);
const { setForagingHost } = await import(`${src}systems/foraging/foragingInstall.js`);
const { setActSink } = await import(`${src}systems/questlines/qlActs.js`);
const { gatheredOf, _resetGatheredForTests } = await import(`${src}systems/hunt/gatheredLog.js`);
const { FT } = await import(`${src}systems/foraging/foragingLaw.js`);
const { rulesqCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesqCases();
// a haul key that names no day logs on today's: the clock held still
Date.now = () => 1_763_700_000_000;
let world = { swimming: false };
setForagingHost({ world: () => world });
const acts = [];
setActSink((kind, n) => {
  acts.push([kind, n]);
  return 1;
});

for (let seed = 1; seed <= 140; seed++) {
  const rng = mulberry32(seed * 7 + 3);
  const pick = (a) => a[Math.floor(rng() * a.length)];
  _resetGatheredForTests(null);
  const draws = mulberry32(seed);
  const taken = new Set();
  const counting = new Set();
  const h = {
    pixel: null, day: 20400, busy: null, waterAt: undefined, waterY: undefined,
    eye: { pos: [0, 0, 0], dir: [0, 0, 1] }, climates: {}, trophy: false,
  };
  const host = {
    rand: draws,
    pixel: () => h.pixel,
    day: () => h.day,
    eye: () => h.eye,
    climateAt: (x, y) => h.climates[`${x},${y}`] ?? null,
    trophy: () => h.trophy,
  };
  const book = { taken: (k) => taken.has(k), counting: (k) => counting.has(k), state: {} };
  const ops = [];
  const out = [];
  let kind = null;
  const keys = [];
  for (let s = 0; s < 30; s++) {
    const w = rng();
    if (w < 0.55) {
      const ask = {
        pixel: rng() < 0.1 ? null : pick([{ x: 100, y: 200 }, { x: 100, y: 200 }, { x: 101, y: 200 }, { x: -5, y: 1300 }]),
        day: pick([20400, 20400, 20401]),
        busy: pick([null, false, true]),
        waterAt: pick([undefined, null, true, false, true]),
        waterY: pick([undefined, null, 0, -2, 'nan', 5]),
        eye: { pos: [rng() * 20 - 10, pick([1.7, 4, 9, 30]), rng() * 20 - 10], dir: [rng() * 2 - 1, rng() * 2 - 1.2, rng() * 2 - 1] },
        dungeon: rng() < 0.1,
        net: rng() < 0.85 ? pick(['net', 'net', 'broken', 'other']) : 'none',
        water: rng() < 0.85,
        take: rng() < 0.2,
        count: rng() < 0.1,
      };
      ops.push(['loose', ask]);
      kind ??= fishKind({ book, host });
      Object.assign(h, { pixel: ask.pixel, day: ask.day, eye: ask.eye });
      host.busy = ask.busy == null ? undefined : () => ask.busy;
      host.waterAt = ask.waterAt === undefined ? undefined : () => ask.waterAt;
      host.waterY = ask.waterY === undefined ? undefined : () => (ask.waterY === 'nan' ? NaN : ask.waterY);
      world = { swimming: ask.water };
      // the last cast's haul taken or being counted: a new key is minted
      if (ask.take && keys.length) taken.add(keys[keys.length - 1]);
      if (ask.count && keys.length) counting.add(keys[keys.length - 1]);
      const items = { net: [{ templateIndex: FT.FishingNet }], broken: [{ templateIndex: FT.FishingNet, currentCondition: 0 }], other: [{ templateIndex: 1 }], none: [] }[ask.net];
      const nodes = kind.looseNodesOf({ entity: { items }, dungeon: ask.dungeon });
      if (nodes[0] && !keys.includes(nodes[0].key)) keys.push(nodes[0].key);
      out.push(nodes.map((n) => [n.key, n.at(), n.lift, n.reach, n.yields]));
    } else {
      kind ??= fishKind({ book, host });
      const node = rng() < 0.15 ? pick([null, 'haul:1:2:3:zz', `haul:7:9:20399:${'0a'.repeat(6)}`]) : keys.length ? pick(keys) : `haul:7:9:20399:${'0a'.repeat(6)}`;
      const d = { node, trophy: rng() < 0.4 };
      const climate = pick([null, 223, 226, 230, 231]);
      h.climates = climate == null ? {} : { '7,9': climate, '100,200': climate, '101,200': climate, '-5,1300': climate };
      h.trophy = rng() < 0.7;
      ops.push(['answer', d, climate, h.trophy]);
      acts.length = 0;
      const toasts = [];
      kind.answered(d, (t) => toasts.push(t));
      out.push([toasts, [...acts], gatheredOf('fish')]);
    }
  }
  add('script', [seed, ops], out);
}
console.log(`b_fish: ${write('b_fish.json')} cases`);
