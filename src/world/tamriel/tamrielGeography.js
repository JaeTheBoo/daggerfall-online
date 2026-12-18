// @ts-check
// The whole of Tamriel on the lore land's grid (tamrielFrame.js: map squares, 12.66 km each): the provinces' rings,
// the mountains, the rivers, the seas and the cities. The rings are baked from the lore land (loreRingsData.js, by
// tools/loreTamriel/bakeLoreRings.mjs), built with the help of Transbot9's All Tamriel Heightmap; they stand in for
// the trace before it loads and draw the intro's continent. A border is the run of NAMED vertices two rings share, so
// an edge in one ring is coast, in two a border, in three a mistake (`classifyEdges`). The Bay's rectangle is
// WOODS.WLD's: the rings run through it so they close, and the ink clips at its edge. x east, y south.

import { LORE_RINGS } from './loreRingsData.js';
import { segmentDistance } from '../segment.js'; // a point's distance to a segment - ONE home, a module that imports nothing (the terrain worker reads this one)

/** @typedef {{ x: number, y: number }} Pt */

/** The vertex table: the corners the rings run through. `c` the mainland's coast in order, an island's its own
 *  name's, `j` where three pieces meet inland, `b` a border's bends. */
export const V = LORE_RINGS.vertices;

/** The mainland's outer coast, closed (the first vertex is not repeated). */
export const COAST = LORE_RINGS.coast;

/** The island coasts, each closed: the lore's by name, the rest numbered by size. */
export const ISLANDS = LORE_RINGS.islands;

/** The borders, each a run of vertices from one end to the other; `between` names the two provinces. A border's
 *  ends are where three pieces meet, the sea among them on a coast. */
export const BORDERS = LORE_RINGS.borders;

/** The run of the outer coast from one vertex to another, inclusive, in the coast's own order (wrapping). */
export function coastRun(from, to) {
  const i = COAST.indexOf(from),
    j = COAST.indexOf(to);
  if (i < 0 || j < 0) throw new Error(`coastRun: ${from} or ${to} is not on the coast`);
  const out = [];
  for (let k = i; ; k = (k + 1) % COAST.length) {
    out.push(COAST[k]);
    if (k === j) break;
  }
  return out;
}

/**
 * THE NINE PROVINCES. `key` is TAMRIEL2's race word where there is one and `Imperial` for the ninth
 * (ui/provinceMap.js INERT_REGION); `name` is the picture's own label, SUMURSET and all (its PROVINCE_NAMES);
 * `climate` is the CLIMATE.PAK value the raster lays on the province's ground (formats/mapsTables.js CLIMATES);
 * `label` where the name sits; `rings` the land.
 */
export const PROVINCES = Object.freeze([
  Object.freeze({
    key: 'HighRock',
    name: 'High Rock',
    race: 'Breton',
    climate: 231,
    label: [105.08, 73.76],
    rings: LORE_RINGS.rings.HighRock,
  }),
  Object.freeze({
    key: 'Hammerfell',
    name: 'Hammerfell',
    race: 'Redguard',
    climate: 224,
    label: [126.69, 118.17],
    rings: LORE_RINGS.rings.Hammerfell,
  }),
  Object.freeze({
    key: 'Skyrim',
    name: 'Skyrim',
    race: 'Nord',
    climate: 226,
    label: [164.68, 78.72],
    rings: LORE_RINGS.rings.Skyrim,
  }),
  Object.freeze({
    key: 'Morrowind',
    name: 'Morrowind',
    race: 'DarkElf',
    climate: 230,
    label: [219.56, 118.34],
    rings: LORE_RINGS.rings.Morrowind,
  }),
  Object.freeze({
    key: 'Imperial',
    name: 'Imperial Province',
    race: null,
    climate: 231,
    label: [155.51, 125.18],
    rings: LORE_RINGS.rings.Imperial,
  }),
  Object.freeze({
    key: 'BlackMarsh',
    name: 'Black Marsh',
    race: 'Argonian',
    climate: 228,
    label: [215.56, 165.54],
    rings: LORE_RINGS.rings.BlackMarsh,
  }),
  Object.freeze({
    key: 'Elsweyr',
    name: 'Elsweyr',
    race: 'Khajiit',
    climate: 225,
    label: [169.66, 166.71],
    rings: LORE_RINGS.rings.Elsweyr,
  }),
  Object.freeze({
    key: 'Valenwood',
    name: 'Valenwood',
    race: 'WoodElf',
    climate: 227,
    label: [132.22, 164.94],
    rings: LORE_RINGS.rings.Valenwood,
  }),
  Object.freeze({
    key: 'Sumurset',
    name: 'Sumurset Isle',
    race: 'HighElf',
    climate: 229,
    label: [75.94, 179.48],
    rings: LORE_RINGS.rings.Sumurset,
  }),
]);

/** The mountains: a spine (map squares) and a half-width `w`; `gain` how high the raster lifts the ridge
 *  (1 = the snowline). The Wrothgarians and the Dragontails begin inside the Bay's rectangle, where WOODS.WLD
 *  already stands them; only their reach past its edge is drawn. */
export const MOUNTAIN_RANGES = Object.freeze([
  Object.freeze({
    name: 'Wrothgarian Mountains',
    w: 4,
    gain: 1,
    pts: [
      [92.67, 75.23],
      [105.74, 75.68],
      [115.02, 79.04],
    ],
  }),
  Object.freeze({
    name: 'Dragontail Mountains',
    w: 4,
    gain: 0.95,
    pts: [
      [124, 100],
      [134.94, 109.27],
      [136.39, 116.11],
    ],
  }),
  Object.freeze({
    name: 'Druadach Mountains',
    w: 3,
    gain: 0.9,
    pts: [
      [133.05, 62.99],
      [131.66, 69.46],
      [129.1, 76.61],
    ],
  }),
  Object.freeze({
    name: 'The Reach',
    w: 3,
    gain: 0.7,
    pts: [
      [137.65, 72.51],
      [141.74, 79.96],
      [143.6, 82],
    ],
  }),
  Object.freeze({
    name: 'Throat of the World',
    w: 4,
    gain: 1,
    pts: [
      [164.95, 89.95],
      [168.54, 92.77],
    ],
  }),
  Object.freeze({
    name: 'Jerall Mountains',
    w: 3.5,
    gain: 1,
    pts: [
      [150.8, 97.6],
      [159.27, 102.94],
      [168.68, 100.96],
      [176.33, 106.5],
      [184.62, 100.49],
      [191.47, 97.12],
    ],
  }),
  Object.freeze({
    name: 'Velothi Mountains',
    w: 3,
    gain: 0.9,
    pts: [
      [184.65, 69.31],
      [189.32, 77.91],
      [192.05, 88.64],
      [192.57, 98.86],
    ],
  }),
  Object.freeze({
    name: 'Valus Mountains',
    w: 3,
    gain: 0.9,
    pts: [
      [194.4, 103.45],
      [196.39, 117.6],
      [196.25, 129.5],
      [198.81, 141.33],
    ],
  }),
  Object.freeze({
    name: 'Colovian Highlands',
    w: 3,
    gain: 0.6,
    pts: [
      [142.21, 108.22],
      [151.84, 113.46],
      [148.64, 122.21],
    ],
  }),
  Object.freeze({
    name: 'Red Mountain',
    w: 4,
    gain: 1,
    pts: [
      [217.74, 88.95],
      [221.68, 91.75],
    ],
  }),
  Object.freeze({
    name: 'Eton Nir',
    w: 3,
    gain: 0.8,
    pts: [
      [69.32, 181.64],
      [73.82, 195.08],
    ],
  }),
  Object.freeze({
    name: 'Tenmar Hills',
    w: 2.5,
    gain: 0.4,
    pts: [
      [162.21, 175.38],
      [169.48, 172.18],
    ],
  }),
]);

/** The great rivers, source to mouth. The Bjoulsae is the Bay's own and stands in WOODS.WLD. */
export const RIVERS = Object.freeze([
  Object.freeze({
    name: 'Niben',
    pts: [
      [169.77, 133.75],
      [170.94, 140.01],
      [172.44, 144.4],
      [174.35, 148.27],
      [176.14, 151.08],
      [176.98, 155.78],
      [176.88, 160.51],
      [176.94, 163.73],
      [176.49, 166.65],
      [176.14, 169.4],
      [177.03, 171.52],
      [177.6, 173.96],
      [177.46, 176.6],
    ],
  }),
  Object.freeze({
    name: 'White River',
    pts: [
      [156.3, 93.8],
      [156.6, 89.5],
      [158.2, 86.3],
      [163, 85.4],
      [169, 84.6],
      [173.65, 82],
      [176.72, 78.5],
      [178.59, 73.96],
    ],
  }),
  Object.freeze({
    name: 'Karth',
    pts: [
      [142.77, 74.15],
      [143.79, 70.16],
      [145.88, 66.29],
      [147.92, 63.72],
    ],
  }),
  Object.freeze({
    name: 'Strid',
    pts: [
      [152.5, 146.7],
      [147.5, 145.8],
      [142.82, 144.99],
      [142.33, 148.06],
      [140.37, 149.55],
      [138.3, 150.75],
      [136.23, 151.57],
      [134.16, 151.89],
      [132.1, 152.1],
      [130.07, 152.31],
      [128.68, 152.41],
    ],
  }),
  Object.freeze({
    name: 'Xylo',
    pts: [
      [139.5, 155],
      [143.5, 160.5],
      [142.2, 166.5],
      [141.6, 172.5],
      [142.8, 179],
      [145.6, 183.4],
      [148.6, 186.6],
      [150, 190.5],
      [150.3, 195.8],
    ],
  }),
  Object.freeze({
    name: 'Thir',
    pts: [
      [223.2, 130.2],
      [228.25, 128.52],
      [234.83, 123.16],
      [243.41, 118.79],
      [253.45, 116.64],
    ],
  }),
]);

/** The seas, where their names sit. */
export const SEAS = Object.freeze([
  Object.freeze({ name: 'Eltheric Ocean', at: [43.01, 106.25] }),
  Object.freeze({ name: 'Sea of Ghosts', at: [163.92, 54.11] }),
  Object.freeze({ name: 'Padomaic Ocean', at: [263.38, 151.19] }),
  Object.freeze({ name: 'Abecean Sea', at: [103.57, 150.46] }),
  Object.freeze({ name: 'Topal Bay', at: [176.81, 183.81] }),
  Object.freeze({ name: 'Inner Sea', at: [239.81, 78.69] }),
]);

/** The cities beyond the Bay: each province's capital and great towns, at most sixteen a province, in map squares on
 *  the lore land. Each stands about where Lady Nerevar's map of Tamriel's nations, fitted to these coasts, or ESO's
 *  zone maps set it. Near the Bay her map's west misses Daggerfall's land, so western Skyrim's and Hammerfell's stand
 *  where Oblivion's codex map does, carried with the land (Morthal, which it lacks, where Skyrim does). None stands on
 *  another province's land or in the Bay's rectangle, whose cities are MAPS.BSA's. A province's order is its cities'
 *  place ids, so a new city goes last. `capital` marks the seat the continent shows at any zoom; `port` a city the
 *  lore sets on the sea, which stands on its shore. */
/** @type {ReadonlyArray<Readonly<{ name: string, province: string, at: number[], capital?: boolean, port?: boolean }>>} */
export const CITIES = Object.freeze(
  [
    // High Rock, north of the Bay
    { name: 'Northpoint', province: 'HighRock', at: [104.63, 64.72], port: true },
    { name: 'Farrun', province: 'HighRock', at: [123.81, 67.44] },
    { name: 'Jehanna', province: 'HighRock', at: [128.71, 66.2], port: true },
    { name: 'Shornhelm', province: 'HighRock', at: [97.81, 73.23] },
    { name: 'Evermore', province: 'HighRock', at: [119.61, 78.43] },
    // Hammerfell, south and east of the Bay
    { name: 'Hegathe', province: 'Hammerfell', at: [85.15, 124.2], capital: true, port: true },
    { name: 'Elinhir', province: 'Hammerfell', at: [149, 93.98] },
    { name: 'Dragonstar', province: 'Hammerfell', at: [133.12, 88.07] },
    { name: 'Skaven', province: 'Hammerfell', at: [119.62, 114.29] },
    { name: 'Taneth', province: 'Hammerfell', at: [105.5, 125.01], port: true },
    { name: 'Gilane', province: 'Hammerfell', at: [97.28, 120.68], port: true },
    { name: 'Rihad', province: 'Hammerfell', at: [118.14, 129.83], port: true },
    { name: "Stros M'Kai", province: 'Hammerfell', at: [78.29, 142.91], port: true },
    // Skyrim
    { name: 'Solitude', province: 'Skyrim', at: [149.69, 63.94], capital: true, port: true },
    { name: 'Windhelm', province: 'Skyrim', at: [180.94, 77.19], port: true },
    { name: 'Whiterun', province: 'Skyrim', at: [155.2, 87] },
    { name: 'Riften', province: 'Skyrim', at: [187, 95.76] },
    { name: 'Winterhold', province: 'Skyrim', at: [169.81, 68.44], port: true },
    { name: 'Markarth', province: 'Skyrim', at: [143.37, 75.15] },
    { name: 'Falkreath', province: 'Skyrim', at: [152.72, 93.9] },
    { name: 'Dawnstar', province: 'Skyrim', at: [160.56, 68.69], port: true },
    { name: 'Morthal', province: 'Skyrim', at: [154.96, 69.93] },
    { name: 'Raven Rock', province: 'Skyrim', at: [197.21, 72.17], port: true },
    // Morrowind
    { name: 'Mournhold', province: 'Morrowind', at: [222.5, 130.7], capital: true },
    { name: 'Blacklight', province: 'Morrowind', at: [189.06, 78.06] },
    { name: 'Necrom', province: 'Morrowind', at: [257.2, 108.4], port: true },
    { name: 'Ebonheart', province: 'Morrowind', at: [217.5, 107.4], port: true },
    { name: 'Tear', province: 'Morrowind', at: [241.76, 144.67] },
    { name: "Ald'ruhn", province: 'Morrowind', at: [214.45, 88.73] },
    { name: 'Vivec', province: 'Morrowind', at: [220.45, 106.74], port: true },
    { name: 'Balmora', province: 'Morrowind', at: [214.39, 97.01] },
    { name: 'Sadrith Mora', province: 'Morrowind', at: [234.57, 91.16], port: true },
    { name: 'Narsis', province: 'Morrowind', at: [214.9, 136.7] },
    // the Imperial Province
    { name: 'Imperial City', province: 'Imperial', at: [167.58, 130.66], capital: true },
    { name: 'Anvil', province: 'Imperial', at: [116.5, 151.4], port: true },
    { name: 'Kvatch', province: 'Imperial', at: [131.2, 144.1] },
    { name: 'Skingrad', province: 'Imperial', at: [143.9, 141.6] },
    { name: 'Chorrol', province: 'Imperial', at: [147.4, 122.6] },
    { name: 'Bruma', province: 'Imperial', at: [168.1, 110.4] },
    { name: 'Cheydinhal', province: 'Imperial', at: [184, 122] },
    { name: 'Bravil', province: 'Imperial', at: [174.5, 150.9] },
    { name: 'Leyawiin', province: 'Imperial', at: [179.24, 174.4], port: true },
    // Black Marsh
    { name: 'Helstrom', province: 'BlackMarsh', at: [215.27, 170.81], capital: true },
    { name: 'Stormhold', province: 'BlackMarsh', at: [212.5, 146.8] },
    { name: 'Gideon', province: 'BlackMarsh', at: [188.7, 174.2] },
    { name: 'Blackrose', province: 'BlackMarsh', at: [211.98, 193.68] },
    { name: 'Lilmoth', province: 'BlackMarsh', at: [219.79, 200.69], port: true },
    { name: 'Soulrest', province: 'BlackMarsh', at: [190.5, 196.7], port: true },
    { name: 'Archon', province: 'BlackMarsh', at: [230.18, 186.88], port: true },
    { name: 'Thorn', province: 'BlackMarsh', at: [233.37, 149.53] },
    // Elsweyr
    { name: 'Torval', province: 'Elsweyr', at: [153.6, 191.8], capital: true, port: true },
    { name: 'Senchal', province: 'Elsweyr', at: [171.01, 194.44], port: true },
    { name: 'Riverhold', province: 'Elsweyr', at: [158.9, 157.3] },
    { name: 'Dune', province: 'Elsweyr', at: [150.1, 155] },
    { name: 'Rimmen', province: 'Elsweyr', at: [170.4, 159.7] },
    { name: 'Orcrest', province: 'Elsweyr', at: [159.1, 165.8] },
    { name: 'Corinthe', province: 'Elsweyr', at: [162.2, 180] },
    // Valenwood
    { name: 'Falinesti', province: 'Valenwood', at: [127.7, 156.07], capital: true },
    { name: 'Elden Root', province: 'Valenwood', at: [140.5, 187.6] },
    { name: 'Silvenar', province: 'Valenwood', at: [130.1, 160.9] },
    { name: 'Haven', province: 'Valenwood', at: [146.5, 196], port: true },
    { name: 'Woodhearth', province: 'Valenwood', at: [106.5, 182.8], port: true },
    { name: 'Southpoint', province: 'Valenwood', at: [134, 195], port: true },
    { name: 'Arenthia', province: 'Valenwood', at: [145.1, 147.66] },
    { name: 'Greenheart', province: 'Valenwood', at: [120.7, 190.1] },
    // Sumurset Isle
    { name: 'Alinor', province: 'Sumurset', at: [57.26, 195.06], capital: true, port: true },
    { name: 'Cloudrest', province: 'Sumurset', at: [67.41, 176.88] },
    { name: 'Dusk', province: 'Sumurset', at: [81.25, 203.26], port: true },
    { name: 'Lillandril', province: 'Sumurset', at: [53.44, 185.43], port: true },
    { name: 'Shimmerene', province: 'Sumurset', at: [77.2, 186.21], port: true },
    { name: 'Sunhold', province: 'Sumurset', at: [67.22, 202.82], port: true },
    { name: 'Firsthold', province: 'Sumurset', at: [83.97, 161.25], port: true },
    { name: 'Skywatch', province: 'Sumurset', at: [96.21, 174.69], port: true },
  ].map((c) => Object.freeze(c)),
);

/** THE WATERFRONT CANAL: the Imperial City's harbour on its south edge below the Waterfront, cut through to the lake,
 *  so ships sail up the Niben to the city. `city` the city it serves (CITIES' entry, the province's capital),
 *  `span` its pixels a side (world/imperialCity.js IMPERIAL_SPAN - IC-GRAND's twenty-five, pinned equal; this module reads
 *  no city's plan), `half` the canal's pixels either side of the city's middle column, `reach` the most pixels it runs
 *  south of the city's edge to the water. */
export const WATERFRONT_CANAL = Object.freeze({
  city: CITIES.find((c) => c.capital && c.province === 'Imperial'),
  span: 25,
  half: 1,
  reach: 24,
});

// ── THE TOPOLOGY ─────────────────────────────────────────────────

/** A vertex's point. Throws on a name the table lacks - a misspelt ring is a hole in the continent. */
export function pt(name) {
  const p = V[name];
  if (!p) throw new Error(`tamrielGeography: no vertex ${name}`);
  return { x: p[0], y: p[1] };
}
/** A run of names as points. */
export const pts = (names) => names.map(pt);
/** A ring as points, CLOSED (the first point repeated last) - the shape a chain painter and a scanline fill want. */
export const closedRing = (names) => {
  const r = pts(names);
  r.push({ ...r[0] });
  return r;
};

/** A province by its key, or null. */
export const provinceByKey = (key) => PROVINCES.find((p) => p.key === key) ?? null;

/**
 * Every edge of every ring, classified: the undirected edge `a|b` with the keys of the provinces whose rings carry
 * it. An edge of ONE ring is coast, of TWO a border; anything else is an authoring error, and the pins say so.
 * @returns {{ coast: Map<string, string>, border: Map<string, string[]>, bad: string[] }}
 */
export function classifyEdges(provinces = PROVINCES) {
  /** @type {Map<string, string[]>} */
  const owners = new Map();
  for (const p of provinces) {
    for (const r of p.rings) {
      for (let i = 0; i < r.length; i++) {
        const a = r[i],
          b = r[(i + 1) % r.length];
        const k = a < b ? `${a}|${b}` : `${b}|${a}`;
        if (!owners.has(k)) owners.set(k, []);
        owners.get(k).push(p.key);
      }
    }
  }
  const coast = new Map(),
    border = new Map(),
    bad = [];
  for (const [k, o] of owners) {
    if (o.length === 1) coast.set(k, o[0]);
    else if (o.length === 2 && o[0] !== o[1]) border.set(k, o);
    else bad.push(`${k}: ${o.join(',')}`);
  }
  return { coast, border, bad };
}

/** Point in a closed ring (even-odd), picture units. */
export function inRing(ring, x, y) {
  let inside = false;
  for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
    const a = ring[i],
      b = ring[j];
    if (a.y > y !== b.y > y && x < ((b.x - a.x) * (y - a.y)) / (b.y - a.y) + a.x) inside = !inside;
  }
  return inside;
}

/** Each province's rings as points, built once. */
let _provinceRings = null;
export function provinceRings() {
  if (!_provinceRings)
    _provinceRings = PROVINCES.map((p) => ({ key: p.key, name: p.name, rings: p.rings.map((r) => pts(r)) }));
  return _provinceRings;
}
/** How far past a ring's box, picture units, a point is still tested: far beyond the rounding of inRing's crossings. */
const RING_BOX_SLACK = 1e-6;
/** Each province's rings with their boxes, in provinceRings' order, built once. */
let _provinceRingBoxes = null;
function provinceRingBoxes() {
  if (!_provinceRingBoxes) {
    _provinceRingBoxes = [];
    for (const province of provinceRings())
      for (const ring of province.rings) {
        const xs = ring.map((point) => point.x),
          ys = ring.map((point) => point.y);
        _provinceRingBoxes.push({
          province,
          ring,
          minX: Math.min(...xs) - RING_BOX_SLACK,
          maxX: Math.max(...xs) + RING_BOX_SLACK,
          minY: Math.min(...ys),
          maxY: Math.max(...ys),
        });
      }
  }
  return _provinceRingBoxes;
}
/** The province under a picture-grid point, or null at sea. A ring is tested only where its box holds the point: above
 *  or below the box no edge crosses the point's row, and left or right of it every crossing falls on one side, an even
 *  count - inRing's false either way. */
export function provinceAt(x, y) {
  for (const box of provinceRingBoxes()) {
    if (y < box.minY || y >= box.maxY || x < box.minX || x > box.maxX) continue;
    if (inRing(box.ring, x, y)) return box.province;
  }
  return null;
}
/** The sea nearest a picture-grid point - the open water is named by its nearest name. */
export function seaAt(x, y) {
  let best = null,
    bd = Infinity;
  for (const s of SEAS) {
    const d = Math.hypot(s.at[0] - x, s.at[1] - y);
    if (d < bd) {
      bd = d;
      best = s;
    }
  }
  return best;
}
/** The coast's edges as point pairs, built once: every edge of one ring (classifyEdges' coast), the islands' too. */
let _coastEdges = null;
export function coastEdges() {
  if (!_coastEdges) {
    _coastEdges = [];
    for (const k of classifyEdges().coast.keys()) {
      const [a, b] = k.split('|');
      _coastEdges.push([pt(a), pt(b)]);
    }
  }
  return _coastEdges;
}
/** How far a picture-grid point stands from the nearest coast, picture units (15.36 km each). */
export function coastDistance(x, y) {
  let best = Infinity;
  for (const [a, b] of coastEdges()) {
    const d = segmentDistance(x, y, a.x, a.y, b.x, b.y);
    if (d < best) best = d;
  }
  return best;
}
/** The mountains' lift at a picture-grid point: the strongest range whose band holds it, 0..1 (its gain at the
 *  spine, nothing at the band's edge); 0 off every band. */
export function rangeLift(x, y) {
  return rangeLiftBy(x, y);
}
/** TESA-BIOME (AUDIT TESA-BIOME Z6): rangeLift over the ranges `keep` answers true of (by name) - every range without it. */
export function rangeLiftBy(x, y, keep = null) {
  let lift = 0;
  for (const rg of MOUNTAIN_RANGES) {
    if (keep && !keep(rg.name)) continue;
    const d = spineDistance(rg, x, y);
    if (d < rg.w) lift = Math.max(lift, rg.gain * (1 - d / rg.w));
  }
  return lift;
}

/** A picture point's distance (units) to a range's authored spine - its nearest segment. Pure. @param {{ pts: ReadonlyArray<ReadonlyArray<number>> }} rg */
export function spineDistance(rg, x, y) {
  let d = Infinity;
  for (let i = 0; i + 1 < rg.pts.length; i++) {
    const dd = segmentDistance(x, y, rg.pts[i][0], rg.pts[i][1], rg.pts[i + 1][0], rg.pts[i + 1][1]);
    if (dd < d) d = dd;
  }
  return d;
}

/** The bounds of the authored land on the picture grid - the probe and the pins read them. */
export function landBounds() {
  let x0 = Infinity,
    y0 = Infinity,
    x1 = -Infinity,
    y1 = -Infinity;
  for (const p of PROVINCES)
    for (const r of p.rings)
      for (const n of r) {
        const q = pt(n);
        x0 = Math.min(x0, q.x);
        y0 = Math.min(y0, q.y);
        x1 = Math.max(x1, q.x);
        y1 = Math.max(y1, q.y);
      }
  return { x0, y0, x1, y1 };
}
