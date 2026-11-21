// Where a port town's places stand, against the Rust (crates/dfo-rulesn port_sites): townSeaOf over built towns (a sea
// along an edge, ponds, a lake against the map's bearing), seaField's three kinds, portSite and portSitesOn on grounds
// with houses and roads, seaBearing and portTownOnSea at the Bay's pixels and far past them (negative and past 1000),
// openSeaOf, boardPortAt and siteToLocation.
const src = '../../../src/';
const P = await import(`${src}world/portSites.js`);
const { rulesnCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesnCases();
const rng = mulberry32(8802);
const pick = (xs) => xs[Math.floor(rng() * xs.length)];
const int = (a, b) => a + Math.floor(rng() * (b - a + 1));

/** A mask's runs: the indices where it changes, its first value. */
const runs = (m) => {
  const out = [m.length ? m[0] : 0];
  for (let i = 1; i < m.length; i++) if (m[i] !== m[i - 1]) out.push(i);
  return out;
};

// A town as the spec the Rust builds it from: blocks with automap rectangles set and ground tiles by rectangle.
const WATER = [0, 5, 6, 20, 21, 30, 31, 4, 12, 13, 7, 8];
const LAND = [1, 2, 3, 46, 47, 55, 9, 10, 11, 64 + 2, 128 + 1];
function townSpec() {
  const w = int(1, 2), h = int(1, 2);
  const side = int(0, 3);
  const blocks = [];
  for (let by = 0; by < h; by++)
    for (let bx = 0; bx < w; bx++) {
      if (rng() < 0.05) continue;
      const land = pick(LAND), water = pick(WATER);
      const tiles = [];
      for (let tx = 0; tx < 16; tx++) {
        const col = [];
        for (let ty = 0; ty < 16; ty++) {
          // the sea along one side of the town (the block's rows flip onto the town's), a pond, noise
          const gx = bx * 16 + tx, gy = by * 16 + (15 - ty);
          const edge = [gx < 3, gx >= w * 16 - 3, gy < 3, gy >= h * 16 - 3][side];
          const pond = Math.abs(tx - 8) + Math.abs(ty - 8) < 2;
          col.push(edge || pond || rng() < 0.04 ? water : rng() < 0.1 ? pick(LAND) : land);
        }
        tiles.push(col);
      }
      const autos = Array.from({ length: int(0, 4) }, () => {
        const x0 = int(0, 60), y0 = int(0, 60);
        return [x0, y0, x0 + int(1, 20), y0 + int(1, 20)];
      });
      blocks.push({ x: bx, y: by, autos, tiles, short: rng() < 0.05 });
    }
  return { width: w, height: h, blocks };
}
function townOf(spec) {
  return {
    width: spec.width,
    height: spec.height,
    blocks: spec.blocks.map((b) => {
      const auto = new Uint8Array(b.short ? 2000 : 4096);
      for (const [x0, y0, x1, y1] of b.autos)
        for (let y = y0; y < Math.min(64, y1); y++) for (let x = x0; x < Math.min(64, x1); x++) if (y * 64 + x < auto.length) auto[y * 64 + x] = 7;
      const groundTiles = b.tiles.map((col) => col.map((textureRecord) => ({ textureRecord })));
      return { x: b.x, y: b.y, dfBlock: { rmbBlock: { fldHeader: { autoMapData: auto, groundData: { groundTiles } } } } };
    }),
  };
}
function groundSpec(W, H) {
  const rects = (n, s) => Array.from({ length: n }, () => {
    const x0 = int(0, W - 1), y0 = int(0, H - 1);
    return [x0, y0, x0 + int(1, s), y0 + int(1, s)];
  });
  return { width: W, height: H, blocked: rects(rng() < 0.25 ? int(150, 400) : int(0, 25), 18), road: rects(int(0, 10), 40).map((r) => (rng() < 0.5 ? [r[0], r[1], r[2], r[1] + 2] : [r[0], r[1], r[0] + 2, r[3]])) };
}
function groundOf(s) {
  const g = { width: s.width, height: s.height, blocked: new Uint8Array(s.width * s.height), road: new Uint8Array(s.width * s.height) };
  for (const [k, list] of [['blocked', s.blocked], ['road', s.road]])
    for (const [x0, y0, x1, y1] of list)
      for (let y = y0; y < Math.min(s.height, y1); y++) for (let x = x0; x < Math.min(s.width, x1); x++) g[k][y * s.width + x] = 1;
  return g;
}
const siteOut = (s) => s && [s.kind, s.turn, s.yaw, s.x, s.z, s.gx, s.gy, s.nx, s.nz, s.score];
const BEARINGS = [null, [0, 0], [3, 0], [-6, 2], [0, -9], [4, 4], [-1, 7]];

// ── townSeaOf, seaField, portSite, portSitesOn, siteToLocation ──
for (let i = 0; i < 70; i++) {
  const spec = townSpec();
  const loc = townOf(spec);
  const bearing = pick(BEARINGS);
  const sea = P.townSeaOf(loc, bearing);
  add('townSeaOf', [spec, bearing], [sea.width, sea.height, sea.cells, runs(sea.sea)]);
  const W = sea.width || spec.width * 64, H = sea.height || spec.height * 64;
  const fb = pick(BEARINGS);
  const town = rng() < 0.6 ? sea : null;
  const field = P.seaField(W, H, town, fb);
  const pts = Array.from({ length: 40 }, () => [pick([int(-3, W + 3), rng() * W, int(0, W - 1) + 0.5]), pick([int(-3, H + 3), rng() * H, int(0, H - 1) + 0.5])]);
  add('seaField', [spec, bearing, W, H, town !== null, fb, pts], [field.kind, pts.map(([x, y]) => field.at(x, y))]);
  const gs = groundSpec(W, H);
  const near = rng() < 0.2 ? { shipyard: [int(0, W), int(0, H)] } : rng() < 0.1 ? { lighthouse: [int(0, W), int(0, H)] } : null;
  const apart = rng() < 0.5 ? [rng() * W, rng() * H] : null;
  const kind = pick(['shipyard', 'lighthouse', 'stable']);
  const one = P.portSite(groundOf(gs), kind, field, apart, near?.[kind] ?? null);
  const sites = P.portSitesOn(groundOf(gs), field, near);
  const lx = int(-8, 8), lz = int(-8, 8);
  add('portSites', [spec, bearing, W, H, town !== null, fb, gs, kind, apart, near, lx, lz],
    [siteOut(one), sites.map(siteOut), sites.map((s) => P.siteToLocation(s, lx, lz))]);
}

// ── seaBearing and portTownOnSea: the sea's pixels as a list, at the Bay and past it ──
const CENTRES = [[200, 100], [0, 0], [-5, 3], [999, 499], [1200, -40], [3000, 2100], [-700, 1500]];
for (let i = 0; i < 300; i++) {
  const [cx, cy] = pick(CENTRES);
  const px = cx + int(-3, 3), py = cy + int(-3, 3);
  const seaPx = Array.from({ length: int(0, 14) }, () => [px + int(-3, 3), py + int(-3, 3)]);
  const set = new Set(seaPx.map(([x, y]) => `${x},${y}`));
  const isSea = (x, y) => set.has(`${x},${y}`);
  add('seaBearing', [px, py, seaPx], P.seaBearing(px, py, isSea));
  const table = rng() < 0.1 ? null : { mapId: int(1, 9), longitude: px * 128 + int(0, 127), latitude: (499 - py) * 128 + int(0, 127) };
  const byte = pick([undefined, 0, 0, 0x10, 0x13]);
  const loc = { mapTableData: table ?? undefined, exterior: byte === undefined ? undefined : { exteriorData: { portTownAndUnknown: byte } } };
  const ports = [int(1, 9), int(1, 9)];
  add('portTownOnSea', [table, byte ?? null, ports, seaPx], P.portTownOnSea(loc, (id) => ports.includes(id), isSea));
}

// ── openSeaOf and boardPortAt ──
for (let i = 0; i < 60; i++) {
  const w = int(0, 24), h = int(0, 18);
  const wet = Array.from({ length: w * h }, () => (rng() < 0.45 ? 1 : 0));
  add('openSeaOf', [w, h, wet], runs(P.openSeaOf((x, y) => wet[y * w + x] === 1, w, h)));
}
for (let i = 0; i < 300; i++) {
  const [cx, cy] = pick(CENTRES);
  const ports = Array.from({ length: int(0, 5) }, () => ({ px: cx + int(-4, 4), py: cy + int(-4, 4) }));
  const x = cx + int(-4, 4), y = cy + int(-4, 4);
  const at = P.boardPortAt(ports, x, y);
  add('boardPortAt', [ports.map((p) => [p.px, p.py]), x, y], at ? ports.indexOf(at) : null);
}

console.log(`dfo-rulesn b_ports: ${write('b_ports.json')} cases`);
