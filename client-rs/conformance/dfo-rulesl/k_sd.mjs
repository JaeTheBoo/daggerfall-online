// src/scenes/superDungeon/sdRemnantBlows.js sdTelegraphShapes, sdPoolShapes and src/scenes/superDungeon/sdArenaRead.js
// sdGroundModel against the Rust (crates/dfo-rulesl sd_shapes): fixtures/dfo-rulesl/k_sd.json. Made-up blows in flight
// (each blow, body and phase; a Hollow's shaped frame or none; read across its wind-up, landing and flash), made-up
// pools, and the ground view over the brass and a peril.
const src = '../../../src/';
const { sdTelegraphShapes, sdPoolShapes } = await import(`${src}scenes/superDungeon/sdRemnantBlows.js`);
const { sdGroundModel } = await import(`${src}scenes/superDungeon/sdArenaRead.js`);
const { ruleslCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = ruleslCases();
const rng = mulberry32(71);
const pick = (a) => a[Math.floor(rng() * a.length)];
const r2 = (v) => Math.round(v * 100) / 100;
const els = [undefined, 'fire', 'frost', 'shock', 'poison', 'magic', 'odd'];

for (let k = 0; k < 300; k++) {
  const atk = {
    b: pick([0, 1, 2]),
    i: k,
    a: pick([0, 1, 2, 3, 4, 5, 0, 1, 2, 9]),
    at: 100000,
    x: r2(rng() * 30 - 15),
    z: r2(rng() * 30 - 15),
    yw: r2(rng() * 6.28 - 3.14),
  };
  if (rng() < 0.5) atk.sw = pick([1, -1]);
  if (rng() < 0.6) atk.tg = Array.from({ length: Math.floor(rng() * 13) }, () => [r2(rng() * 30 - 15), r2(rng() * 30 - 15)]);
  if (rng() < 0.4) {
    atk.sh = {};
    if (rng() < 0.5) atk.sh.r = pick([4, 6.5, 9]);
    if (rng() < 0.5) atk.sh.arc = pick([1.5, 3.14]);
    if (rng() < 0.5) atk.sh.active = pick([600, 1200, 2500]);
    if (rng() < 0.5) atk.sh.w = pick([0, 800, 2000]);
    const el = pick(els);
    if (el) atk.sh.el = el;
  }
  const phase = pick([0, 1, 2, 3]);
  const now = atk.at + pick([-4000, -2500, -1500, -900, -1, 0, 1, 200, 349, 600, 1499, 1700, 2600, 3000]) + r2(rng() * 50);
  add('telegraph', [atk, atk.b, phase, now], sdTelegraphShapes(atk, atk.b, phase, now));
}
add('telegraph', [null, 0, 0, 0], sdTelegraphShapes(null, 0, 0, 0));

for (let k = 0; k < 80; k++) {
  const el = pick(els);
  const pools = Array.from({ length: Math.floor(rng() * 25) }, () => {
    const from = 1000 + Math.floor(rng() * 4000);
    const p = { x: r2(rng() * 30), z: r2(rng() * 30), r: pick([1.5, 2]), from, until: from + pick([500, 3000, 6000]), pct: 0.1, base: 2 };
    if (el) p.el = rng() < 0.8 ? el : pick(els) ?? 'fire';
    return p;
  });
  const now = pick([999, 1000, 1100, 2500, 4000, 6000, 9000, 12000]);
  add('pools', [pools, now], sdPoolShapes(pools, now));
}

for (let k = 0; k < 120; k++) {
  const burning = rng() < 0.5;
  const el = pick([null, 'fire', 'frost', 'magic', 'odd']);
  const now = Math.floor(rng() * 100000);
  const peril =
    rng() < 0.5
      ? {
          name: pick(['Brass Stomp', 'Hour-Hand', 'Gear Volley']),
          t: r2(rng() * 1.4 - 0.2),
          now: rng() < 0.3,
          color: [r2(rng()), r2(rng()), r2(rng())],
          arrow: rng() < 0.6 ? r2(rng() * 360 - 180) : null,
          way: null,
          jump: rng() < 0.3,
        }
      : null;
  add('ground', [burning, el, now, peril], sdGroundModel({ burning, el, now, peril }));
}
console.log(`k_sd: ${write('k_sd.json')} cases`);
