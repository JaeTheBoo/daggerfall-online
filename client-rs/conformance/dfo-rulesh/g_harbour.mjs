// src/systems/naval/shipLife.js findHarbour, createWaterGrid and offsetHarbour, and src/systems/naval/harbourBook.js
// createHarbourBook and builtGround, against the Rust (crates/dfo-rulesh water_grid, harbour_find, harbour_book). The
// sea is a made-up law the Rust side rebuilds from each case's world: a coast line with a tilt, round bays of water cut
// into the land, round isles, each kept a hull's margin off, and a box of unbuilt ground (null).
const src = '../../../src/';
const S = await import(`${src}systems/naval/shipLife.js`);
const B = await import(`${src}systems/naval/harbourBook.js`);
const { rulesCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesCases();
const rng = mulberry32(5151);
const uni = (lo, hi) => lo + rng() * (hi - lo);

/** A hull's margin off the land (m), by hull 0..4. */
const MARGIN = [0, 1.2, 2.5, 3.1, 4.4];
/** The made-up sea: `w` { coast, tilt, bays, isles, hole }; `hole` [minX, minZ, maxX, maxZ] reads null. */
function waterOf(w) {
  const fn = (x, z, h) => {
    const hole = w.hole;
    if (hole && x >= hole[0] && x < hole[2] && z >= hole[1] && z < hole[3]) return null;
    const m = MARGIN[h] ?? 0;
    let wet = x > w.coast + m + w.tilt * z;
    for (const [cx, cz, r] of w.bays) if (Math.hypot(x - cx, z - cz) < r - m) wet = true;
    for (const [cx, cz, r] of w.isles) if (Math.hypot(x - cx, z - cz) < r + m) wet = false;
    return wet;
  };
  return fn;
}
/** The ground over the sea's top: a slope up from the coast. */
const groundOf = (w) => (x, z) => (w.coast + w.tilt * z - x) * 0.05;

function world(seed) {
  const r = mulberry32(seed);
  const u = (lo, hi) => lo + r() * (hi - lo);
  const coast = Math.round(u(-200, 200));
  const tilt = r() < 0.5 ? 0 : u(-0.6, 0.6);
  const bays = Array.from({ length: Math.floor(u(0, 4)) }, () => [coast + u(-260, 40), u(-500, 500), u(40, 180)]);
  const isles = Array.from({ length: Math.floor(u(0, 5)) }, () => [coast + u(20, 700), u(-700, 700), u(15, 120)]);
  return { coast, tilt, bays, isles, hole: null };
}
const harbourOut = (h) =>
  h && { berths: h.berths.map((b) => [b.pos, b.yaw, b.normal, b.approach]), mouth: h.mouth, hull: h.hull };
const townRect = (w) => {
  const x1 = w.coast - uni(10, 250),
    wid = uni(60, 260),
    z0 = uni(-300, 200);
  return { minX: x1 - wid, maxX: x1, minZ: z0, maxZ: z0 + uni(60, 260) };
};

// the water grid: ways, clear lines, runs, rooms and cells, with and without the host's lattice, a hole and a small cap
for (let i = 0; i < 40; i++) {
  const w = world(1000 + i);
  if (i % 3 === 1) w.hole = [w.coast + uni(0, 300), uni(-400, 0), w.coast + uni(350, 600), uni(50, 400)];
  const tile = i % 2 ? { size: [12.8, 6.4, 25.6][i % 3], x0: uni(-30, 30), z0: uni(-30, 30) } : null;
  const hull = [0, 1, 2, 3, 4][i % 5];
  const cap = i % 4 === 3 ? 60 : S.PATH_NODES;
  const fn = waterOf(w);
  const isWater = tile ? Object.assign((x, z, h) => fn(x, z, h), { tile: () => tile }) : fn;
  const grid = S.createWaterGrid({ isWater, hull, nodeCap: cap });
  const asks = [];
  for (let q = 0; q < 7; q++) {
    // the last ask runs corner to corner of the lattice's tiles (both tiles beside a corner asked)
    const diag = q === 6 && tile,
      a = diag ? [tile.x0 + (Math.floor((w.coast + 200) / tile.size) + 0.5) * tile.size, tile.z0 + 0.5 * tile.size] : [w.coast + uni(-50, 600), uni(-600, 600)],
      b = diag ? [a[0] + 9 * tile.size, a[1] + 9 * tile.size] : [w.coast + uni(-50, 900), uni(-700, 700)];
    const way = grid.path(a, b);
    const ex = grid.expansions;
    const bearing = uni(-Math.PI, Math.PI),
      far = uni(50, 800);
    const ci = Math.floor(a[0] / grid.cell),
      ck = Math.floor(a[1] / grid.cell);
    asks.push([a, b, bearing, far, [way, ex, grid.clear(a, b), grid.run(a, bearing, far), grid.room(b), grid.open(ci, ck)]]);
  }
  add('grid', [w, tile, hull, cap], asks);
}

// findHarbour: worlds and towns, each hull and option
// the last ones: no sea near (none), a pond (no mouth), a narrow lake past a spit, a sea behind an isle-walled inlet
const SPECIAL = [
  { coast: 5000, tilt: 0, bays: [], isles: [], hole: null },
  { coast: 5000, tilt: 0, bays: [[-100, 0, 90]], isles: [], hole: null },
  { coast: 5000, tilt: 0, bays: [[-60, 0, 300]], isles: [[-60, 0, 200]], hole: null },
  { coast: 0, tilt: 0, bays: [[-150, 0, 120]], isles: [[60, 0, 110], [60, 200, 110], [60, -200, 110]], hole: null },
  { coast: 0, tilt: 0.3, bays: [[-200, 100, 150]], isles: [[0, 100, 60]], hole: null },
];
for (let i = 0; i < 70 + SPECIAL.length; i++) {
  const w = i < 70 ? world(2000 + i) : SPECIAL[i - 70];
  const rect = i < 70 ? townRect(w) : { minX: -400, maxX: -300, minZ: -50, maxZ: 50 };
  const own = waterOf(w);
  const opts = {
    hull: i % 7 === 3 ? 1 : i % 7 === 5 ? 2 : S.BERTH_HULL,
    deep: i % 9 === 4 ? 1 : undefined,
    max: i % 5 === 2 ? 3 : undefined,
    reach: i % 6 === 1 ? 700 : undefined,
    square: i % 4 === 2,
    keepPad: i % 3 === 0 ? uni(0, 30) : null,
    ground: i % 2 === 1,
  };
  const keep =
    opts.keepPad == null
      ? null
      : (x, z) => x >= rect.minX - opts.keepPad && x <= rect.maxX + opts.keepPad && z >= rect.minZ - opts.keepPad && z <= rect.maxZ + opts.keepPad;
  const h = S.findHarbour({
    rect,
    isWater: own,
    hull: opts.hull,
    deep: opts.deep,
    max: opts.max,
    reach: opts.reach,
    square: opts.square,
    keep,
    ground: opts.ground ? groundOf(w) : null,
  });
  const moved = h && { ...h, mouth: [...h.mouth], berths: h.berths.map((b) => ({ ...b, pos: [...b.pos], approach: [...b.approach] })) };
  const o = [uni(-500, 500), uni(-5, 5), uni(-500, 500)];
  S.offsetHarbour(moved, o);
  add('harbour', [w, rect, opts, o], [harbourOut(h), harbourOut(moved)]);
}

// builtGround: a frame, a box, and a made-up built world (pixels by their place; some unbuilt, some with no deep)
{
  const objs = new Map();
  for (let i = 0; i < 30; i++) {
    const state = { compensation: [uni(-2000, 2000), uni(-5, 5), uni(-2000, 2000)], mapOrigin: { x: Math.floor(uni(0, 999)), y: Math.floor(uni(0, 499)) } };
    const b = i % 7 === 6 ? [10, 10, 5, 20] : [uni(-3000, 1000), uni(-3000, 1000), 0, 0];
    b[2] = i % 7 === 6 ? b[2] : b[0] + uni(0, 2500);
    b[3] = i % 7 === 6 ? b[3] : b[1] + uni(0, 2500);
    const seen = [];
    const built = (x, z) => {
      const key = `${Math.floor(x / 819.2)},${Math.floor(z / 819.2)}`;
      const cls = (Math.floor(x / 819.2) * 3 + Math.floor(z / 819.2) * 5) % 4;
      seen.push([x, z]);
      if (cls === 0) return null;
      let o = objs.get(key);
      if (!o) objs.set(key, (o = { tilemapBytes: cls === 1 ? null : cls * 10, samples: cls * 100, _stride: cls === 3 ? undefined : -0, deepWaters: cls === 2 ? 7 : undefined }));
      return o;
    };
    const out = B.builtGround(state, built, b).map((v) => (v === undefined ? '#undef' : v));
    add('built', [state, b], [seen, out]);
  }
}

// createHarbourBook: ports near the player over a clock, their ground built in as the clock runs, offsets and clears
for (let i = 0; i < 14; i++) {
  const w = world(3000 + i);
  w.hole = [w.coast - 900, -900, w.coast + 900, 900];
  const w0 = structuredClone(w);
  const fn = waterOf(w);
  let clock = 0,
    ver = 0;
  const holeOff = uni(5, 40),
    verAt = i % 2 ? holeOff : 1e9;
  const ports = Array.from({ length: 1 + (i % 3) }, (_, n) => {
    const rect = townRect(w);
    const reach = n === 1 && i % 4 === 1 ? 600 : undefined;
    const readyAt = uni(0, 12),
      farAt = uni(0, 60);
    // a keep never met (i % 7 === 6) asks past KEEP_ASKS
    const keepPad = n === 0 && i % 7 === 6 ? -5000 : (i + n) % 3 === 0 ? uni(0, 20) : null;
    return { key: `port:${i}:${n}`, name: n % 2 ? null : `P${n}`, rect, reach, readyAt, farAt, keepPad, hasOver: (i + n) % 5 !== 4, hasReady: n !== 2 };
  });
  const nears = ports.map((p) => ({
    key: p.key,
    name: p.name,
    rect: p.rect,
    reach: p.reach,
    ready: p.hasReady ? (r) => clock >= (r === undefined ? p.readyAt : p.farAt) : undefined,
    keep:
      p.keepPad == null
        ? undefined
        : (x, z) => x >= p.rect.minX - p.keepPad && x <= p.rect.maxX + p.keepPad && z >= p.rect.minZ - p.keepPad && z <= p.rect.maxZ + p.keepPad,
    groundOver: p.hasOver ? (box) => [ver, Math.floor(box[0] / 819.2), Math.floor(box[3] / 819.2), null, -0] : undefined,
  }));
  const withGround = i % 2 === 0;
  const book = B.createHarbourBook({
    harbourNear: () => (i % 5 === 0 ? nears[0] : nears),
    isWater: (x, z, h) => fn(x, z, h),
    ground: withGround ? groundOf(w) : undefined,
  });
  const steps = [];
  for (let s = 0; s < 14; s++) {
    clock = s * 5;
    if (clock >= holeOff) w.hole = null;
    if (clock >= verAt) ver = 1;
    book.step(clock);
    const o = s === 9 ? [uni(-100, 100), 0, uni(-100, 100)] : null;
    if (o) book.offsetAll(o);
    if (s === 12 && i % 3 === 0) book.clear();
    const pages = [...book.values()].map((p) => [
      p.key,
      p.name,
      harbourOut(p.harbour),
      p.at,
      !!p.far,
      p.read
        ? [p.read.box, p.read.reach, p.read.ground, p.read.keep, p.read.asked ? p.read.asked.length / 3 : null, p.read.asked ? p.read.asked.reduce((a, v, j) => a + v * ((j % 3) + 1), 0) : null]
        : null,
    ]);
    // a snapshot: the book moves its berths in place
    steps.push(structuredClone([clock, o, s === 12 && i % 3 === 0, pages, book.list().map((l) => l.key)]));
  }
  add('book', [w0, holeOff, verAt, ports, i % 5 === 0, withGround], steps);
}

// dryPixel and harbourKnown over a made-up height map: byte laws the Rust side's HeightSource rebuilds
{
  const mod = (a, n) => ((a % n) + n) % n;
  const woods = {
    getHeightMapValuesRange1Dim: (x, y, dim) =>
      Array.from({ length: dim * dim }, (_, i) => 3 + mod(x * 31 + y * 17 + i * 7, 2 + mod(x + y, 5))),
    getLargeHeightMapValuesRange: (x, y, dim) =>
      Array.from({ length: dim * 3 * dim * 3 }, (_, i) => mod(x * 5 + y * 3 + i, 6)),
  };
  for (let i = 0; i < 60; i++) {
    const px = i < 6 ? [-1, 1000, 0, 999, 5, 5][i] : Math.floor(uni(0, 999)),
      py = i < 6 ? [3, 3, -1, 500, 0, 499][i] : Math.floor(uni(0, 499));
    add('dry', [px, py], [B.dryPixel(woods, px, py), B.dryPixel(woods, px, py), B.dryPixel(null, px, py)]);
  }
  for (let i = 0; i < 40; i++) {
    const state = { compensation: [uni(-2000, 2000), 0, uni(-2000, 2000)], mapOrigin: { x: Math.floor(uni(0, 999)), y: Math.floor(uni(0, 499)) } };
    const x = uni(-3000, 3000),
      z = uni(-3000, 3000),
      isBuilt = i % 3 === 0;
    add('known', [state, x, z, isBuilt], B.harbourKnown(() => isBuilt, state, woods, x, z));
  }
}

console.log(`g_harbour: ${write('g_harbour.json')} cases`);
