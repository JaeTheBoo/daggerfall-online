// tamrielPlaces.js (makeTamrielPlaces, its CITIES, provinceLand, snapToProvince, provinceCells, madePoint, madeName) and
// the town and village names it draws (tamrielCountry.js countryName over tamrielPeople.js provinceNameBank) against the
// Rust (crates/dfo-rulest places).
//
// The traces are DFO's own data, no ARENA2: each picture pixel's centre's province off the authored rings
// (tamrielGeography.js provinceAt), then the same with every pixel from a column on erased to sea (cities lost, provinces
// with no cells). The Bay's rectangle is the default fit's, a wide one that swallows most of the west, and one over the
// whole picture. Every place in these answers stands past the Bay.
const src = '../../../src/';
const T = await import(`${src}world/tamrielPlaces.js`);
const { countryName } = await import(`${src}world/tamrielCountry.js`);
const { provinceNameBank } = await import(`${src}world/tamrielPeople.js`);
const { CITIES, provinceAt } = await import(`${src}world/tamriel/tamrielGeography.js`);
const { PROVINCE_OF_ID } = await import(`${src}world/tamriel/tamrielLand.js`);
const { bayPictureRect } = await import(`${src}world/tamriel/tamrielFrame.js`);
const { LOCATION_TYPES } = await import(`${src}formats/mapsFile.js`);
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const cases = [];
const add = (name, args, answer) => cases.push([name, args, answer === undefined ? null : answer]);

/** The authored trace, every pixel at or past column `eraseFrom` (when given) the sea. */
function trace(eraseFrom) {
  const w = 320,
    h = 200;
  const land = new Uint8Array(w * h),
    province = new Uint8Array(w * h);
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const p = provinceAt(x + 0.5, y + 0.5);
      if (!p || (eraseFrom != null && x >= eraseFrom)) continue;
      land[y * w + x] = 1;
      province[y * w + x] = Number(Object.keys(PROVINCE_OF_ID).find((k) => PROVINCE_OF_ID[k] === p.key));
    }
  }
  return { w, h, land, province };
}
const sumOf = (t) => {
  let n = 0,
    s = 0;
  for (let i = 0; i < t.land.length; i++) if (t.land[i]) (n++, (s = (s * 31 + t.province[i] * 7 + i) >>> 0));
  return [n, s];
};

add('consts', [], {
  PLACES_PER_PROVINCE: T.PLACES_PER_PROVINCE,
  PLACE_PROVINCES: T.PLACE_PROVINCES,
  PLACE_COUNTS: T.PLACE_COUNTS,
  TOWN_SLOT: T.TOWN_SLOT,
  VILLAGE_SLOT: T.VILLAGE_SLOT,
  PLACE_TRIES: T.PLACE_TRIES,
  SNAP_REACH: T.SNAP_REACH,
  SNAP_INSET: T.SNAP_INSET,
  BAY_MARGIN: T.BAY_MARGIN,
});
add('cities', [], CITIES);

const BAYS = [bayPictureRect(), { x0: 30, y0: 10, x1: 170, y1: 130 }, { x0: -5, y0: -5, x1: 330, y1: 210 }];
const ERASE = [null, 200];
for (const e of ERASE) {
  const t = trace(e);
  add('trace', [e], sumOf(t));
  for (const bay of BAYS) add('makeTamrielPlaces', [e, bay], T.makeTamrielPlaces(t, bay));
}
add('makeTamrielPlaces.null', [], T.makeTamrielPlaces(null));

// The parts: snaps on a grid round every city and odd points, a province's cells, made points and names.
const t = trace(null);
for (const key of T.PLACE_PROVINCES) {
  const own = T.provinceLand(t, key);
  const pts = [];
  for (const c of CITIES) for (const [dx, dy] of [[0, 0], [7.3, -4.1], [-19.5, 11], [30, 0]]) pts.push([c.at[0] + dx, c.at[1] + dy]);
  pts.push([NaN, 5], [5, NaN], [-40, -40], [400, 300], [0, 0], [319.9, 199.9]);
  add('snapToProvince', [key, pts], pts.map(([x, y]) => T.snapToProvince(x, y, own)));
  add('snapToProvince.reach', [key, pts.slice(0, 40), 6], pts.slice(0, 40).map(([x, y]) => T.snapToProvince(x, y, own, 6)));
  const cells = T.provinceCells(own, BAYS[0]);
  add('provinceCells', [key, BAYS[0]], cells);
  const taken = [];
  const points = [];
  for (let slot = 16; slot < 40; slot++) {
    const at = T.madePoint(cells, taken, 3, slot);
    points.push(at);
    taken.push({ px: at.x, py: at.y });
  }
  add('madePoint', [key, BAYS[0], 3], points);
}
add('madePoint.none', [], T.madePoint([], [], 0, 16));

const TYPES = [LOCATION_TYPES.TownHamlet, LOCATION_TYPES.TownVillage];
for (let bank = 0; bank < 8; bank++) {
  for (const type of TYPES) {
    const seeds = [];
    for (let i = 0; i < 60; i++) seeds.push((i * 2654435761 + bank * 977 + type) >>> 0);
    seeds.push(0, 1, 0x7fffffff, 0xffffffff);
    add('countryName', [type, bank, seeds], seeds.map((s) => countryName(type, bank, s)));
  }
}
for (const key of T.PLACE_PROVINCES) add('provinceNameBank', [key], provinceNameBank(key));
for (const type of TYPES) {
  const used = new Set();
  const got = [];
  for (let slot = 16; slot < 60; slot++) {
    const n = T.madeName(type, 2, 5, slot, used);
    got.push(n);
    if (n) used.add(n);
  }
  add('madeName', [type, 2, 5], got);
}

const out = join(dirname(fileURLToPath(import.meta.url)), '..', 'fixtures', 'dfo-rulest');
mkdirSync(out, { recursive: true });
const text = JSON.stringify(cases);
if (text.length >= 2_000_000) throw new Error(`places.json: ${text.length} bytes, over 2 MB`);
writeFileSync(join(out, 'places.json'), text);
console.log(`places: ${cases.length} cases, ${text.length} bytes`);
