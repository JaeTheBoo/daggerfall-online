// src/scenes/naval/worldLanes.js's lane rules, seaLanes.js holdsLine/straighten and src/world/worldWide/worldLanes.js
// against the Rust (crates/dfo-rulesh world_lanes). A made-up trace and fit stand for the picture; the world's lane
// water and the kernel's sea are made-up whole-number laws the Rust side rebuilds; rumareSeaPixel's answers ride on
// each case that reads them.
const src = '../../../src/';
const L = await import(`${src}scenes/naval/worldLanes.js`);
const { holdsLine, straighten } = await import(`${src}systems/naval/seaLanes.js`);
const { setTamrielTrace, tamrielTrace } = await import(`${src}world/tamriel/tamrielLand.js`);
const { setTamrielFit, inBay } = await import(`${src}world/tamriel/tamrielFrame.js`);
const { rumareSeaPixel } = await import(`${src}world/rumareWaters.js`);
const { CLIMATES } = await import(`${src}formats/mapsFile.js`);
const { worldLaneMapId, isWorldLaneMapId } = await import(`${src}world/worldWide/worldLanes.js`);
const { NATIVE_PIXEL } = await import(`${src}systems/seaRaiders.js`);
const { rulesCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesCases();
const rng = mulberry32(4242);
const int = (lo, hi) => lo + Math.floor(rng() * (hi - lo + 1));

// the picture: 48 x 36 cells of sea with round islands, the Bay at cells 18.2..38.2 x 12.1..22.1
const W = 48, H = 36, FIT = { ox: 910, oy: 605, ppu: 50 };
const land = new Uint8Array(W * H), province = new Uint8Array(W * H);
const isles = Array.from({ length: 14 }, () => [rng() * W, rng() * H, 1.5 + rng() * 4]);
for (let y = 0; y < H; y++)
  for (let x = 0; x < W; x++)
    for (const [cx, cy, r] of isles)
      if (Math.hypot(x + 0.5 - cx, y + 0.5 - cy) < r) { land[y * W + x] = 1; province[y * W + x] = 1 + ((x + y) % 3); }
setTamrielTrace({ w: W, h: H, land, province });
setTamrielFit(FIT);
add('trace', [W, H, [...land], [...province], FIT], null);

// the made-up lane water: a pixel open where its picture cell is sea, but for a sprinkle of rocks
const mod = (a, n) => ((a % n) + n) % n;
const open = (x, y) => {
  const cx = Math.floor((x + FIT.ox) / FIT.ppu), cy = Math.floor((y + FIT.oy) / FIT.ppu);
  return cx >= 0 && cy >= 0 && cx < W && cy < H && !land[cy * W + cx] && mod(x * 7 + y * 13, 53) !== 0;
};
const bayOpen = (x, y) => inBay(x, y) && open(x, y);
const openNative = (x, z) => open(Math.floor(x / NATIVE_PIXEL), 499 - Math.floor(z / NATIVE_PIXEL));
const kernel = (x, z) => mod(Math.floor(x / 4096) * 3 + Math.floor(z / 4096) * 5, 41) !== 0;
const P = (p) => [p.x, p.z];
const wayOut = (w) => (w ? [w.pts.map(P), w.len] : null);

// the picture's open sea, every cell and a ring past it
const sea = L.pictureSeaMask(tamrielTrace());
let bits = '';
for (let y = -1; y <= H; y++) for (let x = -1; x <= W; x++) bits += sea(x, y) ? '1' : '0';
add('sea', [], bits);

// worldLaneWater's open, its native twin, bayLaneWater, onWorldSea; the made-up byte law with a climate
const water = (x, y) => mod(x * 5 + y * 3, 7) !== 0;
const climateAt = (x, y) => (mod(x + 2 * y, 5) ? CLIMATES.Ocean : CLIMATES.Ocean + 1);
for (let i = 0; i < 300; i++) {
  const x = i < 20 ? [0, 999, -1, 1000, 8191, -8192, 8192][i % 7] : int(-1200, 2200);
  const y = i < 20 ? [0, 499, -1, 500, 3, -8191][i % 6] : int(-800, 1400);
  const beyond = i % 4 !== 0;
  const w = L.worldLaneWater({ bayOpen, water, climateAt, beyond: () => beyond });
  const rum = [[x - 1, y - 1], [x, y - 1], [x - 1, y], [x, y]].map(([a, b]) => rumareSeaPixel(a, b));
  const nx = (x + rng()) * NATIVE_PIXEL, nz = (499 - y + rng()) * NATIVE_PIXEL;
  add('water', [x, y, beyond, rum, nx, nz], [w.open(x, y), w.openNative(nx, nz), L.bayLaneWater(water, (a, b) => climateAt(a, b) === CLIMATES.Ocean)(x, y), L.onWorldSea(x, y, beyond)]);
}
for (let i = 0; i < 20; i++) {
  const r = [rng() < 0.5 ? undefined : int(0, 600), rng() < 0.5 ? undefined : int(0, 600), rng() < 0.6 ? undefined : int(0, 2000)];
  add('pathPx', r.map((v) => v ?? null), L.beyondPathPx({ a: { reach: r[0] }, b: { reach: r[1] }, path: r[2] }));
}

// holdsLine and straighten at the Bay's scale
for (let i = 0; i < 300; i++) {
  const ax = int(-200, 1200) + rng(), ay = int(-100, 600) + rng();
  const s = i % 3 === 0 ? 0 : 40;
  const bx = i % 7 === 0 ? ax : ax + int(-s, s) + rng(), by = i % 11 === 0 ? ay : ay + int(-s, s) + rng();
  const a = { x: ax * NATIVE_PIXEL, z: (500 - ay) * NATIVE_PIXEL }, b = { x: bx * NATIVE_PIXEL, z: (500 - by) * NATIVE_PIXEL };
  add('holds', [P(a), P(b)], holdsLine(a, b, openNative));
}
for (let i = 0; i < 80; i++) {
  let x = int(0, 999), y = int(0, 499);
  const cells = [{ x, y }];
  for (let n = int(0, 30); n > 0; n--) { x += int(-1, 1); y += int(-1, 1); cells.push({ x, y }); }
  const k = i % 2 ? kernel : null;
  add('straighten', [cells.map((c) => [c.x, c.y]), !!k], straighten(cells, openNative, k).map(P));
}

// moorCell over the picture's sea, nearWay
const nativeOf = (p) => ({ x: (p[0] * FIT.ppu - FIT.ox) * NATIVE_PIXEL, z: (500 - (p[1] * FIT.ppu - FIT.oy)) * NATIVE_PIXEL });
for (let i = 0; i < 150; i++) {
  const px = rng() * (W + 4) - 2, py = rng() * (H + 4) - 2;
  const holds = (a, b) => holdsLine(a, b, openNative) && kernel(a.x, a.z);
  add('moor', [px, py], L.moorCell(px, py, sea, nativeOf, holds));
}
for (let i = 0; i < 100; i++) {
  const pts = Array.from({ length: int(0, 6) }, () => ({ x: int(-300, 1300) * NATIVE_PIXEL + rng() * 9999, z: int(-200, 700) * NATIVE_PIXEL }));
  if (i % 9 === 0 && pts.length) pts.push({ ...pts[pts.length - 1] });
  const here = { x: int(-300, 1300) + rng(), y: int(-200, 700) + rng() }, pad = [0, 4, 30, 200][i % 4];
  add('nearWay', [pts.map(P), [here.x, here.y], pad], L.nearWay(pts, here, pad));
}

// the ways past the Bay: roadsteads on the picture's sea outside the Bay
const roadOut = () => {
  for (;;) {
    const x = int(-850, 1450), y = int(-550, 1150);
    if (!inBay(x, y) && (open(x, y) || rng() < 0.1)) return { x, y };
  }
};
for (let i = 0; i < 40; i++) {
  const a = roadOut(), b = i % 5 === 0 ? { x: a.x + int(-60, 60), y: a.y + int(-60, 60) } : roadOut();
  const reach = i % 6 === 0 ? 700 : undefined, k = i % 3 === 0 ? kernel : null;
  const lane = { a: { road: a, reach }, b: { road: b } };
  add('beyond', [[a.x, a.y], [b.x, b.y], reach ?? null, !!k],
    [wayOut(L.beyondLaneWay(lane, openNative, k)), L.beyondFarPath(lane, openNative, k), L.beyondReaches(lane, openNative, k)]);
}

// the Bay's mouths and its seaward water, the crossing lanes and their ways
const mouths = L.bayMouths(bayOpen, open, sea);
add('mouths', [], mouths.map((m) => [m.at, m.out, m.run.map((r) => [r.x, r.y])]));
const seaward = L.baySeaward(bayOpen, mouths);
const rows = [];
for (let y = 0; y < 500; y++) { let n = 0; for (let x = 0; x < 1000; x++) n += seaward[y * 1000 + x] ? x + 1 : 0; rows.push(n); }
add('seaward', [], rows);
const port = (id, x, y) => ({ id, name: `p${id}`, px: x, py: y });
const bayPorts = Array.from({ length: 40 }, (_, i) => port(100 + ((i * 37) % 41), int(0, 999), int(0, 499)));
const farPorts = Array.from({ length: 16 }, (_, i) => { const r = roadOut(); return port(900 + ((i * 7) % 17), r.x, r.y); });
for (const maxPx of [400, 150]) {
  const lanes = L.crossLanes(farPorts, bayPorts, open, bayOpen, seaward, maxPx);
  add('cross', [farPorts.map((p) => [p.id, p.px, p.py]), bayPorts.map((p) => [p.id, p.px, p.py]), maxPx],
    lanes.map((l) => [l.key, l.a.id, [l.a.road.x, l.a.road.y], l.b.id, [l.b.road.x, l.b.road.y]]));
  if (maxPx !== 400) continue;
  lanes.slice(0, 12).forEach((l, i) => {
    const k = i % 2 ? kernel : null;
    add('crossWay', [[l.a.road.x, l.a.road.y], [l.b.road.x, l.b.road.y], !!k],
      wayOut(L.crossLaneWay(l, { bayOpen, openNative, mouths, kernel: k })));
  });
}
add('crossWayNone', [], [L.crossLaneWay({ a: { road: { x: -1, y: 3 } }, b: { road: { x: 5, y: 5 } } }, { bayOpen, openNative, mouths }), L.crossLaneWay({ a: { road: { x: 5, y: 5 } }, b: { road: { x: 5, y: 5 } } }, { bayOpen, openNative, mouths: [] })]);

// the map ids of the world's lanes
for (let i = 0; i < 120; i++) {
  const lane = [0x380, 0x600, 0x37f, 0][i % 4 === 3 ? int(2, 3) : i % 2];
  const px = i % 13 === 0 ? 8192 : i % 17 === 0 ? 2.5 : int(-8191, 8191), py = int(-8191, 8191);
  let id;
  try { id = worldLaneMapId(lane, px, py); } catch { id = null; }
  add('mapId', [lane, px, py], [id, id == null ? null : isWorldLaneMapId(id)]);
}
for (const id of [0, 0x80000, 0x38080000, 0xffffffff, 2 ** 32, -1, 1.5, 0x60080001, 0x7ff80000]) add('isLane', [id], isWorldLaneMapId(id));

console.log(`e_world_lanes: ${write('e_world_lanes.json')} cases`);
