// src/world/arenaPlaces.js standArenaPixels and pastBayLakeAt, and src/world/arenaLocations.js isArenaPlaceId and
// arenaTemplateOf's pick, against the Rust (crates/dfo-ruleso arena_places). Each case's land is a made trace (discs of
// provinces' land with lakes cut in them) under a made fit, every place past the Bay.
const src = '../../../src/';
const { standArenaPixels, pastBayLakeAt } = await import(`${src}world/arenaPlaces.js`);
const { setTamrielFit, pictureToBay } = await import(`${src}world/tamriel/tamrielFrame.js`);
const { setTamrielTrace } = await import(`${src}world/tamriel/tamrielLand.js`);
const { isArenaPlaceId, arenaTemplateOf, arenaPlaceId, arenaRoadTowns } = await import(`${src}world/arenaLocations.js`);
const { rulesoCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesoCases();
const rng = mulberry32(55);
const rint = (a, b) => a + Math.floor(rng() * (b - a + 1));
const pick = (a) => a[rint(0, a.length - 1)];
const KEYS = ['HighRock', 'Hammerfell', 'Skyrim', 'Morrowind', 'Sumurset', 'Valenwood', 'Elsweyr', 'BlackMarsh', 'Imperial'];

/** The trace the discs make: land inside any land disc and no lake disc, its province the first land disc's. */
export function traceOf(discs) {
  const w = 320, h = 200, land = new Uint8Array(w * h), province = new Uint8Array(w * h);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const i = y * w + x;
    const inside = (d) => (x - d[0]) ** 2 + (y - d[1]) ** 2 <= d[2] * d[2];
    const lake = discs.some((d) => d[3] === -1 && inside(d));
    const own = discs.find((d) => d[3] !== -1 && inside(d));
    if (own && !lake) { land[i] = 1; province[i] = own[3]; }
  }
  return { w, h, land, province };
}

for (let run = 0; run < 14; run++) {
  const fit = pick([{ ox: 862, oy: 975, ppu: 18.75 }, { ox: 790.5, oy: 940.25, ppu: 15.5 }, { ox: 900, oy: 1010, ppu: 20 }]);
  setTamrielFit(fit);
  const discs = [];
  for (let i = rint(6, 12); i > 0; i--) discs.push([rint(0, 320), rint(0, 200), rint(6, 45), pick([1, 2, 3, 4, 5, 6, 7, 8, 9, 9, 10, 0])]);
  for (let i = rint(1, 4); i > 0; i--) { const d = pick(discs); discs.push([d[0] + rint(-5, 5), d[1] + rint(-5, 5), rint(2, 6), -1]); }
  const trace = traceOf(discs);
  setTamrielTrace(trace);
  const places = [];
  for (let i = 0; i < 45; i++) {
    const d = pick(discs.filter((x) => x[3] !== -1));
    const a = rng() * 6.283, r = rng() * d[2] * 1.2;
    places.push({ ix: i, name: rng() < 0.93 ? `Place ${i}` : '', province: rng() < 0.85 ? (KEYS[d[3] - 1] ?? 'Skyrim') : pick(KEYS), px: d[0] + Math.cos(a) * r, py: d[1] + Math.sin(a) * r, port: rng() < 0.3, id: i, provinceIndex: run % 9 });
  }
  const pins = places.filter((p) => p.ix % 7 === 0 && rng() < 0.7).map((p) => { const [x, y] = pictureToBay(p.px, p.py); return [p.ix, Math.floor(x) + rint(-1, 1), Math.floor(y) + rint(-1, 1)]; });
  const pinned = rng() < 0.8 ? (p) => { const q = pins.find((x) => x[0] === p.ix); return q ? { px: q[1], py: q[2] } : null; } : null;
  const reserved = rng() < 0.7 ? (bx, by) => (bx * 31 + by * 17) % 11 === 0 : null;
  const dry = rng() < 0.7 ? (bx, by) => ((bx * 13) ^ (by * 7)) % 4 !== 0 : null;
  const out = standArenaPixels({ places }, trace, pinned, reserved, dry);
  add('standArenaPixels', [fit, discs, places.map(({ name, province, px, py, port }) => ({ name, province, px, py, port })), pinned ? pins : null, !!reserved, !!dry], {
    stood: out.stood.map((p) => [p.ix, p.bx, p.by, !!p.pinned, !!p.port]),
    unstood: out.unstood.map((p) => p.ix),
  });
  const asks = [];
  for (let i = 0; i < 60; i++) { const d = pick(discs); const [x, y] = pictureToBay(d[0] + rint(-3, 3), d[1] + rint(-3, 3)); asks.push([Math.floor(x), Math.floor(y)]); }
  add('pastBayLakeAt', [fit, discs, asks], asks.map(([x, y]) => pastBayLakeAt(x, y)));
}
for (let i = 0; i < 200; i++) {
  const place = { provinceIndex: rint(0, 9), id: rint(0, 47) };
  const id = pick([arenaPlaceId(place), rint(0, 2 ** 32 - 1), ((0xa7 << 20) | rint(0, 0xfffff)) >>> 0, 1234, -5, 2 ** 33 + 7]);
  const n = rint(0, 30);
  const list = Array.from({ length: n }, (_, k) => k);
  add('arenaIds', [id, place, n], { isArena: isArenaPlaceId(id), template: arenaTemplateOf({ town: list }, { ...place, kind: 'town' }) });
}
for (let i = 0; i < 40; i++) {
  const stood = Array.from({ length: rint(0, 6) }, () => ({ kind: pick(['city-state', 'town', 'village', 'hamlet', 'toString', '']), bx: rint(-900, 3000), by: rint(-800, 900) }));
  add('arenaRoadTowns', [i % 9 === 0 ? [] : stood], arenaRoadTowns(i % 9 === 0 ? null : { stood }));
}
console.log(`e_arena: ${write('e_arena.json')} cases`);
