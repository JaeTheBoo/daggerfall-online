// src/scenes/saddleHost.js createSaddleHost `read` and `motion` against the Rust (crates/dfo-rulesl saddle_read):
// fixtures/dfo-rulesl/j_saddle.json. The real host over a made-up upkeep (its base saddle a plain record), runtime,
// pack and wagon; a run of motions, then the read of each mode.
const src = '../../../src/';
const { createSaddleHost } = await import(`${src}scenes/saddleHost.js`);
const { ruleslCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = ruleslCases();
const rng = mulberry32(70);
const pick = (a) => a[Math.floor(rng() * a.length)];

for (let k = 0; k < 120; k++) {
  const base = {
    horse: rng() < 0.2 ? null : { tier: pick([1, 2, 3]), hunger: 'Fed', feed: Math.floor(rng() * 3) },
    wagon: rng() < 0.3 ? null : { cond: Math.floor(rng() * 100) },
    oats: Math.floor(rng() * 9),
    apples: Math.floor(rng() * 3),
    kits: Math.floor(rng() * 2),
  };
  const rtOn = rng() < 0.8;
  const named = rng() < 0.6;
  const persistent = rng() < 0.5, wagonAccess = rng() < 0.5, cargoAllowed = rng() < 0.5;
  const rt = rtOn
    ? {
        hasHorseName: named,
        horseName: 'Shadowmere',
        stableView: () => ({ persistence: persistent, horseName: 'Shadowmere' }),
        canMountHorseFromTransportWindow: () => true,
        canAccessWagonInventory: () => ({ allowed: cargoAllowed && wagonAccess }),
      }
    : null;
  // the pack: a sword, and up to two wagons (the Small Cart's template, a kind's mark or none or an unknown one)
  const items = [{ templateIndex: 1 }];
  for (let n = Math.floor(rng() * 3); n > 0; n--) items.push({ templateIndex: 93, wagonKind: pick([undefined, 'cart', 'openWagon', 'caravan', 'odd']) });
  const kg = Math.round(rng() * 4000) / 4, limit = pick([0, 500, 1200]);
  const view = rng() < 0.5;
  const host = createSaddleHost({
    upkeep: { saddle: () => base, act: () => null },
    runtime: () => rt,
    items: () => items,
    wagonKg: () => kg,
    wagonLimit: () => limit,
    say: () => {},
    pass: () => {},
    openStable: () => {},
    canView: () => view,
    toggleView: () => {},
    foot: () => {},
  });
  const motions = [];
  for (let n = Math.floor(rng() * 8); n > 0; n--) {
    const m = [pick([0, 0.016, 0.033, 0.5, -1, NaN]), pick([0, 0.2, 1.7, 12, NaN, Infinity]), rng() < 0.3, rng() < 0.3];
    motions.push(m);
    host.motion(...m);
  }
  const reads = {};
  for (const mode of ['Horse', 'Cart', 'Foot']) reads[mode] = host.read(mode);
  add('saddle', [base, { rt: rtOn, named, persistent, wagonAccess, cargoAllowed, items, kg, limit, view }, motions], reads);
}
console.log(`j_saddle: ${write('j_saddle.json')} cases`);
