// The keep of a port's town, against the Rust (crates/dfo-rulesn capital_keep): the real CAPITAL_KEEPS' laws over
// random points round each harbour capital (Solitude's rock, docks, stack and arch most), and harbourKeep's choice
// for capital slices laid in random footprints, asked at random scene points.
await import('../../../test/modsOff.js');
const K = await import('../../../src/systems/naval/harbourKeep.js');
const { rulesnCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesnCases();
const rng = mulberry32(8814);
const pick = (xs) => xs[Math.floor(rng() * xs.length)];
const r2 = (a, b) => Math.round((a + rng() * (b - a)) * 100) / 100;

const BOX = {
  solitude: [-260, 620, -330, 540],
  alinor: [-400, 400, -250, 620],
  torval: [-400, 400, -330, 520],
};
for (const key of Object.keys(BOX)) {
  for (let c = 0; c < (key === 'solitude' ? 4 : 2); c++) {
    const [x0, x1, z0, z1] = BOX[key];
    const pts = [];
    for (let i = 0; i < 700; i++) pts.push(rng() < 0.85 ? [r2(x0, x1), r2(z0, z1)] : [pick([x0, 51.2, 409.6, -12, 546, 256, -160]) + r2(-8, 8), pick([z0, -166.4, -134.4, -108.8, -112, 422, 0]) + r2(-8, 8)]);
    add('law', [key, pts], pts.map(([x, z]) => K.CAPITAL_KEEPS[key](x, z)));
  }
}
{
  const pts = [];
  for (let i = 0; i < 1400; i++) {
    const r = rng() < 0.5 ? r2(6800, 7000) : r2(7900, 10200),
      b = rng() < 0.6 ? r2(150, 210) : r2(0, 360);
    pts.push([Math.round(Math.sin((b * Math.PI) / 180) * r * 100) / 100, Math.round(-Math.cos((b * Math.PI) / 180) * r * 100) / 100]);
  }
  add('law', ['imperial-city', pts], pts.map(([x, z]) => K.CAPITAL_KEEPS['imperial-city'](x, z)));
}
const KEYS = [['imperial-city', 0], ['solitude', 1], ['alinor', 3], ['torval', 5], ['mournhold', 2], ['solitude', 9], ['alinor', 0]];
for (let c = 0; c < 120; c++) {
  const [key, k] = pick(KEYS);
  const capital = { key, k };
  if (rng() < 0.5) capital.s = pick([0, 1, 312, 313, 337, 2]);
  const rect = { minX: r2(-5000, 5000), minZ: r2(-5000, 5000) };
  rect.maxX = rect.minX + 819.2;
  rect.maxZ = rect.minZ + pick([819.2, 1638.4]);
  const keep = K.harbourKeep({ capital }, rect);
  const pts = Array.from({ length: 30 }, () => [r2(rect.minX - 600, rect.maxX + 600), r2(rect.minZ - 600, rect.maxZ + 600)]);
  add('keep', [capital, rect, pts], keep ? pts.map(([x, z]) => keep(x, z)) : null);
}
console.log(`dfo-rulesn n_keep: ${write('n_keep.json')} cases`);
