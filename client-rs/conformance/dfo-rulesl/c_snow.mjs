// src/scenes/snowCoverHost.js createSnowCover `readNow` against the Rust (crates/dfo-rulesl snow_read):
// fixtures/dfo-rulesl/c_snow.json. `readNow` is a closure of the host; this part runs its two lines over the same
// exports it calls (SnowpackLattice packNow, snowlineOf, mergeCapLine, bareLine) on made-up points.
const src = '../../../src/';
const { SnowpackLattice, snowlineOf, SNOWPACK } = await import(`${src}systems/weather/snowpack.js`);
const { mergeCapLine, bareLine, CAP_NONE } = await import(`${src}world/peaks/snowcap.js`);
const { ruleslCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = ruleslCases();
const rng = mulberry32(63);
const lattice = new SnowpackLattice({ climateAt: () => 231, spacing: 2 });
const N = SNOWPACK.levels.count;
const BARE = SNOWPACK.levels.from + SNOWPACK.levels.step * SNOWPACK.levels.count;
const _pack = new Float32Array(N), _line = [0, 0, 0];

// readNow's two lines, as the host has them
function readNow(pt, t, cap, ash) {
  bareLine(mergeCapLine(snowlineOf(lattice.packNow(pt, t, _pack), _line, pt.n), cap), ash, BARE);
  const target = Float32Array.from(_line);
  bareLine(mergeCapLine(snowlineOf(t >= pt.step ? pt.swe : pt.prev, _line, pt.n), cap), ash, BARE);
  return { target: [...target], build: [...Float32Array.from(_line)] };
}
const packOf = (n) => {
  const a = new Float32Array(N);
  let v = rng() < 0.3 ? 0 : rng() * 400;
  for (let k = 0; k < n; k++) a[k] = v = Math.max(0, v + (rng() - 0.3) * 60);
  return a;
};
for (let k = 0; k < 400; k++) {
  const n = [N, N, 20, 1, 2, 1 + Math.floor(rng() * (N - 1))][k % 6]; // a point holds n = top + 1 >= 1 levels (snowpack.js point)
  const pt = { swe: packOf(n), prev: packOf(n), step: 180 * Math.floor(rng() * 5000), n };
  const t = pt.step + [-180, -90.5, -1, 0, 0.25, 30, 200][Math.floor(rng() * 7)];
  const cap = [CAP_NONE, 9001, 450, 1200, 2600, -50][Math.floor(rng() * 6)];
  const ash = [0, 0, 0.25, 0.5, 1][Math.floor(rng() * 5)];
  add('readNow', [[...pt.swe], [...pt.prev], pt.step, n, t, cap, ash], readNow(pt, t, cap, ash));
}
console.log(`c_snow: ${write('c_snow.json')} cases`);
