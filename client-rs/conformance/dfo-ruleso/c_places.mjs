// src/world/capitalCarriages.js (capitalGatePoints, capitalCarriageSlices, isCarriageTown) over every capital and made
// ones, and src/scenes/mapPlacesHost.js tvPlaceSummary and carriageTown over a made host - places on the Bay, past it
// (the index's, the build's rows not standing yet, the capitals' slices, the zone halls) - against the Rust
// (crates/dfo-ruleso capital_carriages, map_places).
import '../../../test/modsOff.js';
const src = '../../../src/';
const { capitalGatePoints, capitalCarriageSlices, isCarriageTown } = await import(`${src}world/capitalCarriages.js`);
const { CAPITALS, capitalDims, capitalPlaceId } = await import(`${src}world/tamrielCapitals.js`);
const { BLOCK_M } = await import(`${src}world/blockHash.js`);
const { createMapPlaces } = await import(`${src}scenes/mapPlacesHost.js`);
const { discoverLocation } = await import(`${src}systems/discovery.js`);
const { latchModLoaded } = await import(`${src}systems/modSettings.js`);
const { IMMERSIVE_TRAVEL_VENDOR } = await import(`${src}systems/immersiveTravel.js`);
const { spawnedHallMapId } = await import(`${src}net/wire.js`);
const { rulesoCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesoCases();
const rng = mulberry32(33);
const rint = (a, b) => a + Math.floor(rng() * (b - a + 1));
const pick = (a) => a[rint(0, a.length - 1)];

add('BLOCK_M', [], BLOCK_M);
const capJson = (cap) => ({ gates: cap.gates ?? [], gateAt: cap.gateAt ?? {}, anchor: cap.anchor, dims: capitalDims(cap), rimTiles: cap.rimTiles ?? null });
const made = [];
for (let i = 0; i < 40; i++) {
  const n = pick([1, 3, 5, 7]), c = (n - 1) / 2;
  const gates = ['N', 'E', 'S', 'W', 'X'].filter(() => rng() < 0.5);
  const gateAt = {};
  for (const g of gates) if (rng() < 0.5) gateAt[g] = [rint(-600, 3000) + rng(), rint(-600, 3000) + rng()];
  made.push({ gates, gateAt, anchor: [rint(0, 8 * n), rint(0, 8 * n)], dims: { w: n, h: n, mx: c, my: c }, ...(rng() < 0.5 ? { rimTiles: rint(0, 16) } : {}) });
}
const CAPS = [...CAPITALS, ...made];
CAPS.forEach((cap, k) => {
  const D = capitalDims(cap);
  const inTown = [];
  for (let s = 0; s < D.w * D.h; s++) inTown.push(isCarriageTown({ capital: { k: k < CAPITALS.length ? k : 0, s } }));
  add('capital', [capJson(cap), k < CAPITALS.length], {
    points: capitalGatePoints(cap),
    slices: [...capitalCarriageSlices(cap)],
    // the real capitals' slices through isCarriageTown (its own slice by no `s`)
    town: k < CAPITALS.length ? { slices: inTown, own: isCarriageTown({ capital: { k } }) } : null,
  });
});
const NAMES = ['WALLAA08', 'walla09', 'WALLAA10.RMB', 'WALLAA11', 'TVRNAS01', 'RESIAM02', 'WALLAA12', null, '', 'CUSTAA06', 'MAGEAA01'];
for (let i = 0; i < 60; i++) {
  const blockNames = Array.from({ length: rint(0, 5) }, () => pick(NAMES));
  add('blocks', [blockNames], isCarriageTown({ exterior: { exteriorData: { blockNames } } }));
}

// ── the map's places over a made host ──
const capIds = CAPITALS.map((_, k) => capitalPlaceId(k));
function world(seed) {
  const r = mulberry32(seed), ri = (a, b) => a + Math.floor(r() * (b - a + 1)), pk = (a) => a[ri(0, a.length - 1)];
  const locs = [], rows = [], bay = [], halls = [], places = [];
  const kinds = [0, 1, 2, 3, 5, 6, 8, 9, 11, 14, 4, 7, 10, 12, 13, undefined];
  for (let i = 0; i < 40; i++) {
    const past = r() < 0.6, px = past ? ri(-900, 2400) : ri(0, 999), py = past ? ri(-700, 900) : ri(0, 499);
    if (!past && py < 500 && px < 1000 && px >= 0 && py >= 0) {
      const id = py * 1000 + px;
      locs.push({ px, py, name: pk(['Daggerfall', '', 'Wayrest']), mapId: r() < 0.5 ? id : id + 0x100000 * ri(1, 3), regionIndex: ri(0, 61), locationIndex: ri(0, 30), type: pk(kinds), blocks: [pk(NAMES), pk(NAMES)] });
      if (r() < 0.8) bay.push({ px, py, id: r() < 0.7 ? id : id + 7, mapID: id + 0x100000 * ri(0, 2), regionIndex: ri(0, 61), mapIndex: ri(0, 40), discovered: r() < 0.3 });
    } else if (r() < 0.45) {
      const capital = r() < 0.3;
      const k = ri(0, CAPITALS.length - 1), s = r() < 0.4 ? undefined : ri(0, 8);
      const mapId = capital ? (capitalPlaceId(k, ri(0, 3)) >>> 0) : (((0x300 + ri(0, 63)) << 20) | ri(0, 0xfffff)) >>> 0;
      locs.push({ px, py, name: pk(['Solitude', 'Rimmen', '']), mapId: pk([mapId, mapId, mapId, 0, undefined]), regionIndex: ri(62, 70), locationIndex: -ri(1, 99), type: pk(kinds), blocks: [pk(NAMES)], capital: capital ? { k, ...(s === undefined ? {} : { s }) } : null });
      places.push({ mapId: mapId >>> 0, px: r() < 0.85 ? px : px + 1, py });
    } else if (r() < 0.75) {
      const mapId = (((0x300 + ri(0, 63)) << 20) | ri(0, 0xfffff)) >>> 0;
      rows.push({ px, py, name: pk(['Hollow Rest', 'Cragwatch', '']), mapId: pk([mapId, capIds[ri(0, capIds.length - 1)], (capitalPlaceId(ri(0, 6), ri(1, 3)) >>> 0)]), region: ri(62, 70), location: pk([-ri(1, 99), ri(0, 9), 2.5, undefined]), type: pk(kinds) });
    } else halls.push({ x: px, y: py, name: `Hall ${i}`, regionIndex: ri(0, 70) });
  }
  return { locs, rows, bay, halls, places };
}
const locJson = (l) => ({ ...l });
for (let run = 0; run < 30; run++) {
  const w = world(1000 + run);
  const index = new Map(w.locs.map((l) => [`${l.px},${l.py}`, { name: l.name, mapTableData: l.mapId === undefined ? {} : { mapId: l.mapId, locationType: l.type }, regionIndex: l.regionIndex, locationIndex: l.locationIndex, exterior: { exteriorData: { blockNames: l.blocks } }, ...(l.capital ? { capital: l.capital } : {}) }]));
  const dict = new Map(w.bay.map((b) => [b.py * 1000 + b.px, { id: b.id, mapID: b.mapID, regionIndex: b.regionIndex, mapIndex: b.mapIndex, discovered: b.discovered, locationType: 1 }]));
  const host = {
    captainLedger: { isCharted: () => false, chartedCount: () => 0 }, etherPlaceClone: () => null, etherSea: null,
    locationIndex: index, mapDict: dict, wildActiveNow: () => w.halls, wildHallStand: (px, py) => { const h = w.halls.find((x) => x.x === px && x.y === py); return { name: h.name, regionIndex: h.regionIndex }; },
    provinceQuestPlaces: { rowAt: (px, py) => w.rows.find((x) => x.px === px && x.py === py) ?? null, standAt: () => null },
    worldPlaces: { byMapId: (id) => w.places.find((p) => p.mapId === id) ?? null, generation: () => 0, all: () => [] },
    _locIndexGen: 0,
  };
  const M = createMapPlaces(host);
  // discovered: a share of every id the world names, as a player finds them
  const found = [];
  for (const id of [...w.locs.map((l) => l.mapId), ...w.rows.map((x) => x.mapId), ...w.bay.map((b) => b.id)]) if (id !== undefined && rng() < 0.3 && discoverLocation(id, {})) found.push(id);
  const pixels = [...w.locs.map((l) => [l.px, l.py]), ...w.rows.map((x) => [x.px, x.py]), ...w.halls.map((h) => [h.x, h.y]), ...w.bay.map((b) => [b.px, b.py]), [5, 5], [-3, 900]];
  const asks = [];
  for (const [px, py] of pixels) for (const named of [false, true]) {
    const s = M.tvPlaceSummary(px, py, named);
    asks.push([px, py, named, s && { px: s.pixel.x, py: s.pixel.y, name: s.name, mapId: s.mapId, regionIndex: s.regionIndex, locationIndex: s.locationIndex, locationType: s.locationType ?? null, pending: 'lightRect' in s }]);
  }
  const carts = [];
  const ids = [...w.locs.map((l) => l.mapId ?? 0), ...w.places.map((p) => p.mapId), spawnedHallMapId(3, 4), NaN, 0x7fffffff, 1234];
  for (const id of ids) for (const [loaded, gen] of [[true, 0], [false, 0], [true, 1], [true, 1]]) {
    latchModLoaded(IMMERSIVE_TRAVEL_VENDOR, loaded);
    host._locIndexGen = gen;
    carts.push([id, loaded, gen, M.carriageTown(id)]);
  }
  add('mapPlaces', [{ ...w, locs: w.locs.map(locJson) }, found], { asks, carts });
}
add('hallId', [3, 4], spawnedHallMapId(3, 4));
add('hallId', [-8000, 8000], spawnedHallMapId(-8000, 8000));
console.log(`c_places: ${write('c_places.json')} cases`);
