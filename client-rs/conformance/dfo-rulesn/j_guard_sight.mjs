// The guard who sees the player, against the Rust (crates/dfo-rulesn guard_sight): the real guardSeesPlayer of a
// createCityGuards over random pools - guards and passers-by, near and past the range, facing toward and away, one
// standing on the player - with a collider whose ray and cover answer at random (nothing, short of the player, past
// him). Every ask of the collider is recorded with its eye, direction and reach, so the Rust is asked the same.
await import('../../../test/modsOff.js');
const C = await import('../../../src/scenes/cityGuards.js');
const { rulesnCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesnCases();
const rng = mulberry32(8810);
const pick = (xs) => xs[Math.floor(rng() * xs.length)];
let asks = [];
const answer = (kind, eye, dir, dist) => {
  const v = pick([Infinity, NaN, dist * rng(), dist + 1, dist - 5e-4, 0]);
  asks.push([kind, eye, dir, dist, v]);
  return v;
};
const col = { raycast: (eye, dir, dist) => answer('ray', eye, dir, dist), cover: { on: () => true, hit: (eye, dir, dist) => answer('cover', eye, dir, dist) } };
const g = C.createCityGuards({ renderer: null, collider: col, fetchBytes: null, getTexture: null, uploadRecordFrame: null, playerEntity: {}, audio: null, onPlayerHurt: null, currentMinute: () => 0 });
const r = (a) => Math.round((rng() * 2 - 1) * a * 100) / 100;

for (let k = 0; k < 300; k++) {
  const feet = [r(200), r(3), r(200)];
  const pool = Array.from({ length: Math.floor(rng() * 6) }, () => {
    const near = rng() < 0.7;
    const pos = near ? [feet[0] + r(60), feet[1] + r(2), feet[2] + r(60)] : [r(300), r(3), r(300)];
    if (rng() < 0.05) pos.splice(0, 3, ...feet);
    return { guard: rng() < 0.75, pos, fwdYaw: r(7) };
  });
  asks = [];
  const got = g.guardSeesPlayer({ playerFeet: feet, pool });
  add('sees', [feet, pool, asks], got ? pool.indexOf(got) : null);
}
console.log(`dfo-rulesn j_guard_sight: ${write('j_guard_sight.json')} cases`);
