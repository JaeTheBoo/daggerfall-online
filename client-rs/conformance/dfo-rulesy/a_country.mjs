// tamrielCountry.js (the countryside roll past the Bay) against the Rust (crates/dfo-rulesy country): the ids and the
// grid, the Bay's count and land, the rates, the roll, the pick, what a pixel stands, and every kind's name.
//
// No ARENA2: the climates, heights, plateau and template lists are made here off hash32, so the case is the law's own.
// The pixels are past the Bay: the west and east of the continent's frame, the north and south, and a block round the
// Ghostfence (no place stands inside it). insideGhostfence's answer rides each case, from the JS's own frame on the
// default fit (dfo-rulesj proves that frame).
const src = '../../../src/';
const C = await import(`${src}world/tamrielCountry.js`);
const { insideGhostfence } = await import(`${src}world/tamriel/ghostfence.js`);
const { hash32 } = await import(`${src}world/spawnedDungeons.js`);
const { tavernsA, tavernsB } = await import(`${src}world/buildingNames.js`);
const { withBaseText } = await import(`${src}systems/textManager.js`);
const { WATER_BYTE } = await import(`${src}world/roadsProducer.js`);
const { inBay } = await import(`${src}world/tamriel/tamrielFrame.js`);
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const cases = [];
const add = (name, args, answer) => cases.push([name, args, answer === undefined ? null : answer]);
const mapObj = (m) => [...m].map(([k, v]) => [k, v instanceof Map ? [...v] : v]);

add('consts', [], {
  COUNTRY_SALT: C.COUNTRY_SALT,
  COUNTRY_TYPES: C.COUNTRY_TYPES,
  COUNTRY_LANE: C.COUNTRY_LANE,
  COUNTRY_LANES: C.COUNTRY_LANES,
  COUNTRY_INDEX_BASE: C.COUNTRY_INDEX_BASE,
  COUNTRY_GRID: C.COUNTRY_GRID,
  LAIR_LANE: C.LAIR_LANE,
  WATER_BYTE,
  TEMPLE_EPITHETS: C.TEMPLE_EPITHETS,
  TEMPLE_NOUNS: C.TEMPLE_NOUNS,
  TEMPLE_GODS: C.TEMPLE_GODS,
  TAVERN_KINDS: C.TAVERN_KINDS,
  COUNTRY_NAME_FRAMES: C.COUNTRY_NAME_FRAMES,
  tavernsA: withBaseText(() => tavernsA()),
  tavernsB: withBaseText(() => tavernsB()),
});

// The ids: pixels on and off the grid, past the Bay and on it, and odd ids.
const PIX = [[0, 0], [-862, -975], [5138, 2775], [-1024, -1024], [-1025, 0], [7167, 3071], [7168, 0], [0, 3072], [3881, -243], [-500, 400], [2500, 1800], [999, 499], [1.5, 2], [NaN, 3]];
for (const [x, y] of PIX) {
  const n = C.countryOrdinal(x, y);
  add('ids', [x, y], { n, id: n < 0 ? null : C.countryPlaceId(n), index: n < 0 ? null : C.countryLocationIndex(n), seed: C.countryNameSeed(x, y), roll: C.countryRoll(x, y) });
  if (n >= 0) add('countryPixelOfId', [C.countryPlaceId(n)], C.countryPixelOfId(C.countryPlaceId(n)));
}
for (const id of [0, 0x30080000, 0x33f80000 | 0x7ffff, 0x34080000, 0x34180001, 0x340fffff, 0x2ff80000, 0x30000005, 0xa7080000, 0xffffffff, -1, 12.5]) {
  add('countryPixelOfId', [id], C.countryPixelOfId(id));
  add('isCountryPlaceId', [id], C.isCountryPlaceId(id));
}

// The Bay's count and land, off made climates: the templates' pixels and a climate a block of sixteen.
const climateAt = (x, y) => 223 + (hash32(5, x >> 4, y >> 4) % 6);
const TYPES = C.COUNTRY_TYPES;
const fakeTemplates = new Map();
const tplPixels = [];
TYPES.forEach((type, t) => {
  const list = [];
  const n = t === 4 ? 0 : 3 + (hash32(11, t) % 9);
  for (let i = 0; i < n; i++) {
    const px = hash32(12, t, i) % 1000, py = hash32(13, t, i) % 500;
    // longitudeLatitudeToMapPixel's inverse is not this law's: the row carries its pixel as the longitude and latitude
    list.push({ mapTableData: { longitude: px * 128, latitude: (499 - py) * 128 + 64, mapId: 1000 + t * 100 + i } });
  }
  fakeTemplates.set(type, list);
});
const { longitudeLatitudeToMapPixel } = await import(`${src}formats/mapsFile.js`);
for (const [type, list] of fakeTemplates) for (const l of list) { const p = longitudeLatitudeToMapPixel(l.mapTableData.longitude, l.mapTableData.latitude); tplPixels.push([type, p.x, p.y]); }
const counts = C.countryCounts(fakeTemplates, climateAt);
add('countryCounts', [tplPixels], mapObj(counts));
const isWater = (x, y, c) => c === 223 || hash32(6, x, y) % 7 === 0;
const land = C.bayLand(climateAt, isWater);
add('bayLand', [], [...land]);
const rates = C.countryRates(counts, land);
add('countryRates', [mapObj(counts), [...land]], [...rates]);
// a climate with no land on the Bay, a type list of its own, a climate whose kinds all count none
const counts2 = new Map([[230, new Map([[TYPES[0], 4], [TYPES[3], 2]])], [231, new Map([[TYPES[1], 0]])], [999, new Map([[TYPES[2], 5]])]]);
const land2 = new Map([[230, 400], [231, 50]]);
add('countryRates', [mapObj(counts2), [...land2]], [...C.countryRates(counts2, land2)]);
add('countryRates.types', [mapObj(counts2), [...land2], [TYPES[3], TYPES[0]]], [...C.countryRates(counts2, land2, [TYPES[3], TYPES[0]])]);
// dense rates, so the pick is often a place
const counts3 = new Map([[226, new Map(TYPES.map((t, i) => [t, 40 + i * 13]))], [227, new Map([[TYPES[2], 300]])]]);
const land3 = new Map([[226, 1000], [227, 1000]]);
const rates3 = C.countryRates(counts3, land3);
add('countryRates', [mapObj(counts3), [...land3]], [...rates3]);

// The pick and what a pixel stands: the pixels past the Bay, the Ghostfence's block whole.
const lens = new Map(TYPES.map((t, i) => [t, i === 6 ? 0 : 1 + (hash32(14, i) % 7)]));
const tplOf = new Map([...lens].map(([t, n]) => [t, Array.from({ length: n }, (_, i) => ({ i }))]));
const pixels = [];
for (let y = -975; y < 2775; y += 97) for (let x = -862; x < 5138; x += 113) if (!inBay(x, y)) pixels.push([x, y]);
for (let y = -260; y < -220; y += 2) for (let x = 3850; x < 3915; x += 3) pixels.push([x, y]);
for (let y = 600; y < 640; y++) for (let x = -300; x < -260; x++) pixels.push([x, y]);
const heightAt = (x, y) => hash32(15, x, y) % 12;
const ground = (x, y) => (hash32(16, x, y) & 3) !== 0;
const roll = { rates: rates3, templates: tplOf, climateAt: (x, y) => (hash32(17, x, y) & 1 ? 226 : 227), heightAt, ground };
const rows = pixels.map(([x, y]) => {
  const pick = C.countryPick(rates3, tplOf, roll.climateAt(x, y), x, y);
  const stands = C.countryStandsAt(roll, x, y);
  return [x, y, roll.climateAt(x, y), heightAt(x, y), ground(x, y), insideGhostfence(x, y), pick && [pick.type, pick.template.i], stands && [stands.type, stands.template.i], C.countryMayStandAt(roll, x, y)];
});
add('pick', [[...rates3], [...lens]], rows);
add('pick.none', [], [C.countryPick(null, tplOf, 226, 0, -100), C.countryPick(rates3, null, 226, -300, 600), C.countryPick(rates3, tplOf, 225, -300, 600)]);

// Every kind's name, on every bank.
const KINDS = [...TYPES, 0, 4, 12];
for (const type of KINDS) {
  for (let bank = 0; bank < 8; bank++) {
    const seeds = [];
    for (let i = 0; i < 24; i++) seeds.push((i * 2654435761 + bank * 977 + type * 31) >>> 0);
    seeds.push(0, 1, 0xffffffff);
    add('countryName', [type, bank, seeds], seeds.map((s) => C.countryName(type, bank, s)));
  }
}

const out = join(dirname(fileURLToPath(import.meta.url)), '..', 'fixtures', 'dfo-rulesy');
mkdirSync(out, { recursive: true });
const text = JSON.stringify(cases);
if (text.length >= 1_000_000) throw new Error(`a_country.json: ${text.length} bytes, over 1 MB`);
writeFileSync(join(out, 'a_country.json'), text);
console.log(`a_country: ${cases.length} cases, ${text.length} bytes`);
